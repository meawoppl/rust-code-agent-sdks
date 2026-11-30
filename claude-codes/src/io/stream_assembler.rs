//! Fold `stream_event` frames into in-progress messages for live display.
//!
//! [`StreamAssembler`] holds the part of each API response that is still
//! streaming. Feed it every [`ClaudeOutput`] with
//! [`ingest`](StreamAssembler::ingest) and render
//! [`live_messages`](StreamAssembler::live_messages); the complete `assistant`
//! frames remain the durable record and take over from the live view.
//!
//! How the CLI's frames line up (verified against CLI 2.1.332):
//!
//! - Block indices are per API response and restart at 0 on every
//!   `message_start`, so blocks are keyed by `(api_message_id, index)`. A turn
//!   can hold several responses.
//! - The CLI emits one `assistant` frame per content block, all sharing the
//!   response's `message.id`. Each arrives after its block's last delta and
//!   before its `content_block_stop`; the assembler then *finalizes* the
//!   block, removing it from the live view. With `text_runs_joined`, one
//!   `assistant` frame carries a whole run of adjacent text blocks.
//! - An interrupted or failed stream ends with a CLI-made `message_stop`
//!   carrying `abandoned_blocks`; blocks from that index up never get an
//!   `assistant` frame and are dropped.
//! - Subagent output does not stream: it arrives as complete frames with
//!   `parent_tool_use_id`, so live messages belong to the main loop.

use super::claude_output::{ClaudeOutput, StreamEventMessage};
use super::content_blocks::ContentBlock;
use super::stream_event::{ContentDelta, StreamEvent};
use serde_json::Value;
use std::collections::BTreeMap;

/// The most responses kept at once; older ones are dropped first.
const MAX_MESSAGES: usize = 32;

/// Live state of the responses that are still streaming. See the module docs.
#[derive(Debug, Clone, Default)]
pub struct StreamAssembler {
    messages: Vec<LiveMessage>,
}

/// One API response being streamed.
#[derive(Debug, Clone)]
pub struct LiveMessage {
    /// The API's `msg_…` id; equals `message.id` on its `assistant` frames.
    pub api_message_id: String,
    /// Always `None` today (subagents don't stream); kept for the key.
    pub parent_tool_use_id: Option<String>,
    pub model: Option<String>,
    /// Blocks by stream index.
    pub blocks: BTreeMap<usize, LiveBlock>,
    /// From `message_delta`; `assistant` frames carry a stale `null`.
    pub stop_reason: Option<String>,
    /// Cumulative usage from the latest `message_delta`.
    pub usage: Option<Value>,
    /// The response's `message_start` set `text_runs_joined`.
    pub text_runs_joined: bool,
    /// `message_stop` was seen.
    pub stopped: bool,
}

/// One content block of a [`LiveMessage`].
#[derive(Debug, Clone)]
pub struct LiveBlock {
    pub content: LiveContent,
    /// `content_block_stop` was seen.
    pub stopped: bool,
    /// Its `assistant` frame arrived, so the durable record shows it now.
    pub finalized: bool,
}

/// What a live block holds so far.
#[derive(Debug, Clone)]
pub enum LiveContent {
    Text {
        text: String,
        citations: Vec<Value>,
    },
    Thinking {
        /// Empty in `thinking.display: "updates"` mode, the CLI default.
        thinking: String,
        signature: String,
        /// Sum of the deltas' `estimated_tokens` (the progress signal in
        /// `updates` mode).
        estimated_tokens: u64,
    },
    ToolUse {
        id: String,
        name: String,
        /// Concatenated `input_json_delta` fragments; valid JSON only once
        /// the block stops. See [`LiveBlock::tool_input`].
        partial_json: String,
    },
    /// A block type that doesn't stream (or isn't modeled), as it started.
    Other(ContentBlock),
}

impl LiveBlock {
    fn new(block: &ContentBlock) -> Self {
        let content = match block {
            ContentBlock::Text(t) => LiveContent::Text {
                text: t.text.clone(),
                citations: Vec::new(),
            },
            ContentBlock::Thinking(t) => LiveContent::Thinking {
                thinking: t.thinking.clone(),
                signature: t.signature.clone(),
                estimated_tokens: 0,
            },
            ContentBlock::ToolUse(t) => LiveContent::ToolUse {
                id: t.id.clone(),
                name: t.name.clone(),
                partial_json: String::new(),
            },
            other => LiveContent::Other(other.clone()),
        };
        Self {
            content,
            stopped: false,
            finalized: false,
        }
    }

    fn apply(&mut self, delta: &ContentDelta) {
        match (&mut self.content, delta) {
            (LiveContent::Text { text, .. }, ContentDelta::Text(d)) => text.push_str(&d.text),
            (LiveContent::Text { citations, .. }, ContentDelta::Citations(d)) => {
                citations.push(d.citation.clone())
            }
            (
                LiveContent::Thinking {
                    thinking,
                    estimated_tokens,
                    ..
                },
                ContentDelta::Thinking(d),
            ) => {
                thinking.push_str(&d.thinking);
                *estimated_tokens += d.estimated_tokens.unwrap_or(0);
            }
            (LiveContent::Thinking { signature, .. }, ContentDelta::Signature(d)) => {
                signature.push_str(&d.signature)
            }
            (LiveContent::ToolUse { partial_json, .. }, ContentDelta::InputJson(d)) => {
                partial_json.push_str(&d.partial_json)
            }
            _ => {}
        }
    }

    /// A tool call's input parsed from its fragments, once they form valid
    /// JSON (normally at `content_block_stop`). `None` for other blocks.
    pub fn tool_input(&self) -> Option<Value> {
        match &self.content {
            LiveContent::ToolUse { partial_json, .. } if partial_json.trim().is_empty() => {
                Some(Value::Object(Default::default()))
            }
            LiveContent::ToolUse { partial_json, .. } => serde_json::from_str(partial_json).ok(),
            _ => None,
        }
    }

    fn is_text(&self) -> bool {
        matches!(self.content, LiveContent::Text { .. })
    }
}

impl LiveMessage {
    fn new(api_message_id: String, parent_tool_use_id: Option<String>) -> Self {
        Self {
            api_message_id,
            parent_tool_use_id,
            model: None,
            blocks: BTreeMap::new(),
            stop_reason: None,
            usage: None,
            text_runs_joined: false,
            stopped: false,
        }
    }

    /// Blocks not yet covered by an `assistant` frame, in index order.
    pub fn live_blocks(&self) -> impl Iterator<Item = (usize, &LiveBlock)> {
        self.blocks
            .iter()
            .filter(|(_, b)| !b.finalized)
            .map(|(i, b)| (*i, b))
    }

    fn has_live_blocks(&self) -> bool {
        self.blocks.values().any(|b| !b.finalized)
    }

    /// Finalize the block (or, with `text_runs_joined`, the run of text
    /// blocks) one `assistant` frame covers: the lowest unfinalized index.
    fn finalize_next(&mut self) {
        let Some(first) = self.live_blocks().map(|(i, _)| i).next() else {
            return;
        };
        let joined_text = self.text_runs_joined && self.blocks[&first].is_text();
        for (_, block) in self.blocks.range_mut(first..) {
            if block.finalized {
                continue;
            }
            if joined_text && !block.is_text() {
                break;
            }
            block.finalized = true;
            if !joined_text {
                break;
            }
        }
    }
}

impl StreamAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Responses with at least one block still to show live, oldest first.
    pub fn live_messages(&self) -> impl Iterator<Item = &LiveMessage> {
        self.messages.iter().filter(|m| m.has_live_blocks())
    }

    /// True when nothing is streaming.
    pub fn is_empty(&self) -> bool {
        self.live_messages().next().is_none()
    }

    /// Forget everything (e.g. after a reconnect replays history).
    pub fn clear(&mut self) {
        self.messages.clear();
    }

    /// Apply one output frame. Returns true when the live view changed.
    ///
    /// `stream_event` frames update live blocks; `assistant` frames finalize
    /// the block they carry; `result` ends the turn and clears everything.
    /// Other frames are ignored.
    pub fn ingest(&mut self, output: &ClaudeOutput) -> bool {
        match output {
            ClaudeOutput::StreamEvent(frame) => self.ingest_event(frame),
            ClaudeOutput::Assistant(msg) => {
                let key = (msg.message.id.as_str(), msg.parent_tool_use_id.as_deref());
                let Some(live) = self.find_mut(key.0, key.1) else {
                    return false;
                };
                live.finalize_next();
                self.prune();
                true
            }
            ClaudeOutput::Result(_) => {
                let changed = !self.messages.is_empty();
                self.clear();
                changed
            }
            _ => false,
        }
    }

    /// Apply one `stream_event` frame. Returns true when the live view
    /// changed.
    pub fn ingest_event(&mut self, frame: &StreamEventMessage) -> bool {
        let parent = frame.parent_tool_use_id.clone();
        if let StreamEvent::MessageStart(start) = &frame.event {
            let id = frame
                .api_message_id
                .clone()
                .unwrap_or_else(|| start.message.id.clone());
            // A replayed `message_start` restarts that response.
            self.messages
                .retain(|m| !(m.api_message_id == id && m.parent_tool_use_id == parent));
            let mut live = LiveMessage::new(id, parent);
            live.model = start.message.model.clone();
            live.text_runs_joined = frame.text_runs_joined == Some(true);
            self.messages.push(live);
            if self.messages.len() > MAX_MESSAGES {
                self.messages.remove(0);
            }
            return false;
        }

        // Events carry `api_message_id` since CLI 2.1.295; before that they
        // belong to the latest response started for this parent.
        let live = match frame.api_message_id.as_deref() {
            Some(id) => self.find_mut(id, parent.as_deref()),
            None => self
                .messages
                .iter_mut()
                .rev()
                .find(|m| m.parent_tool_use_id == parent),
        };
        let Some(live) = live else {
            return false;
        };

        let changed = match &frame.event {
            StreamEvent::ContentBlockStart(e) => {
                live.blocks
                    .insert(e.index, LiveBlock::new(&e.content_block));
                true
            }
            StreamEvent::ContentBlockDelta(e) => match live.blocks.get_mut(&e.index) {
                Some(block) if !block.finalized => {
                    block.apply(&e.delta);
                    true
                }
                _ => false,
            },
            StreamEvent::ContentBlockStop(e) => {
                if let Some(block) = live.blocks.get_mut(&e.index) {
                    block.stopped = true;
                }
                false
            }
            StreamEvent::MessageDelta(e) => {
                live.stop_reason = e.delta.stop_reason.clone();
                live.usage = e.usage.clone();
                false
            }
            StreamEvent::MessageStop(_) => {
                live.stopped = true;
                let mut changed = false;
                if let Some(abandoned) = &frame.abandoned_blocks {
                    if abandoned.api_message_id == live.api_message_id {
                        let from = abandoned.from_block_index as usize;
                        let before = live.blocks.len();
                        live.blocks.retain(|i, _| *i < from);
                        changed = live.blocks.len() != before;
                    }
                }
                changed
            }
            _ => false,
        };
        let pruned = self.prune();
        changed || pruned
    }

    fn find_mut(&mut self, id: &str, parent: Option<&str>) -> Option<&mut LiveMessage> {
        self.messages
            .iter_mut()
            .rev()
            .find(|m| m.api_message_id == id && m.parent_tool_use_id.as_deref() == parent)
    }

    /// Drop stopped responses with nothing left to show. Returns true when
    /// anything was dropped.
    fn prune(&mut self) -> bool {
        let before = self.messages.len();
        self.messages
            .retain(|m| !(m.stopped && !m.has_live_blocks()));
        self.messages.len() != before
    }
}
