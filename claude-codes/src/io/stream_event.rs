//! Typed `stream_event` payloads (`--include-partial-messages`).
//!
//! With `--include-partial-messages` the CLI forwards the Anthropic Messages
//! API's server-sent events, one per [`StreamEventMessage`](super::StreamEventMessage),
//! in its `event` field. [`StreamEvent`] types those events and
//! [`StreamAssembler`] folds them into in-progress messages for live display.
//!
//! Parsing never fails: an event with an unknown `type`, or a known `type`
//! whose shape doesn't match, becomes [`StreamEvent::Unknown`] holding the raw
//! JSON. Typed events keep fields this crate doesn't model in their `extra`
//! maps, so re-serializing an event reproduces it.

use super::content_blocks::ContentBlock;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

/// One Anthropic Messages streaming event.
#[derive(Debug, Clone)]
pub enum StreamEvent {
    /// A response begins. `message.content` is empty; blocks follow.
    MessageStart(MessageStartEvent),
    /// A content block begins at `index` (text, thinking, tool use, ...).
    ContentBlockStart(ContentBlockStartEvent),
    /// An incremental piece of the block at `index`.
    ContentBlockDelta(ContentBlockDeltaEvent),
    /// The block at `index` is complete.
    ContentBlockStop(ContentBlockStopEvent),
    /// Top-level changes to the response: stop reason and cumulative usage.
    MessageDelta(MessageDeltaEvent),
    /// The response is complete.
    MessageStop(MessageStopEvent),
    /// Keep-alive.
    Ping,
    /// The API reported an error mid-stream.
    Error(StreamErrorEvent),
    /// An event this crate doesn't model, or a known one in an unexpected
    /// shape. Holds the raw JSON.
    Unknown(Value),
}

impl StreamEvent {
    /// The event's `type` tag.
    pub fn event_type(&self) -> &str {
        match self {
            Self::MessageStart(_) => "message_start",
            Self::ContentBlockStart(_) => "content_block_start",
            Self::ContentBlockDelta(_) => "content_block_delta",
            Self::ContentBlockStop(_) => "content_block_stop",
            Self::MessageDelta(_) => "message_delta",
            Self::MessageStop(_) => "message_stop",
            Self::Ping => "ping",
            Self::Error(_) => "error",
            Self::Unknown(v) => v.get("type").and_then(Value::as_str).unwrap_or(""),
        }
    }
}

/// `message_start`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageStartEvent {
    pub message: StreamMessage,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The message skeleton carried by `message_start`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamMessage {
    /// The API's message id (`msg_…`), also `message.id` on the assistant
    /// frames the CLI emits for this response.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Initial usage (input tokens; output tokens so far).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `content_block_start`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlockStartEvent {
    pub index: usize,
    /// The block's initial state: empty `text` / `thinking`, `tool_use` with
    /// `input: {}`, or a complete block for types that don't stream.
    pub content_block: ContentBlock,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `content_block_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentBlockDeltaEvent {
    pub index: usize,
    pub delta: ContentDelta,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `content_block_stop`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContentBlockStopEvent {
    pub index: usize,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `message_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageDeltaEvent {
    pub delta: MessageDeltaBody,
    /// Cumulative usage for the response so far.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The `delta` of a `message_delta`. The API always sends `stop_reason` and
/// `stop_sequence`, often as `null`, so both serialize as `null` when unset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageDeltaBody {
    #[serde(default)]
    pub stop_reason: Option<String>,
    #[serde(default)]
    pub stop_sequence: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `message_stop`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MessageStopEvent {
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `error`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreamErrorEvent {
    /// `{type, message}` as the API sent it.
    pub error: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The `delta` of a `content_block_delta`.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentDelta {
    /// `text_delta`: text to append to a `text` block.
    Text(TextDelta),
    /// `input_json_delta`: a fragment of a tool call's JSON input.
    InputJson(InputJsonDelta),
    /// `thinking_delta`: text to append to a `thinking` block.
    Thinking(ThinkingDelta),
    /// `signature_delta`: the thinking block's signature, sent once just
    /// before its `content_block_stop`.
    Signature(SignatureDelta),
    /// `citations_delta`: one citation to add to a `text` block.
    Citations(CitationsDelta),
    /// A delta type this crate doesn't model (e.g. `compaction_delta`), or a
    /// known one in an unexpected shape. Holds the raw JSON.
    Unknown(Value),
}

/// `text_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextDelta {
    pub text: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `input_json_delta`. Fragments are raw slices of the tool input's JSON
/// text, split anywhere (the first is often empty); only their
/// concatenation at `content_block_stop` is valid JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputJsonDelta {
    pub partial_json: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `thinking_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThinkingDelta {
    /// Thinking text. Empty when the request asked for
    /// `thinking.display: "updates"` (the CLI default; see
    /// [`StreamEventMessage::thinking_display`](super::StreamEventMessage::thinking_display)):
    /// the API then sends only `estimated_tokens` progress.
    pub thinking: String,
    /// Estimated thinking tokens this delta stands for; a number in
    /// `updates` mode once there is an estimate, otherwise `null` (always
    /// sent, so it serializes as `null` when unset).
    #[serde(default)]
    pub estimated_tokens: Option<u64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `signature_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignatureDelta {
    pub signature: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `citations_delta`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CitationsDelta {
    pub citation: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl ContentDelta {
    /// The delta's `type` tag.
    pub fn delta_type(&self) -> &str {
        match self {
            Self::Text(_) => "text_delta",
            Self::InputJson(_) => "input_json_delta",
            Self::Thinking(_) => "thinking_delta",
            Self::Signature(_) => "signature_delta",
            Self::Citations(_) => "citations_delta",
            Self::Unknown(v) => v.get("type").and_then(Value::as_str).unwrap_or(""),
        }
    }
}

/// Parse `v` (minus its `type` tag, which is re-added on serialize and so is
/// kept out of `extra`) as `T`; `None` when the shape doesn't match.
fn untagged<T: serde::de::DeserializeOwned>(v: &Value) -> Option<T> {
    let mut body = v.clone();
    body.as_object_mut()?.remove("type");
    serde_json::from_value(body).ok()
}

/// Serialize `body` with `type: tag` added.
fn tagged<T: Serialize>(tag: &str, body: &T) -> Value {
    let mut v = serde_json::to_value(body).unwrap_or(Value::Null);
    if let Value::Object(map) = &mut v {
        map.insert("type".to_string(), Value::String(tag.to_string()));
    }
    v
}

impl<'de> Deserialize<'de> for ContentDelta {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let typed = match value.get("type").and_then(Value::as_str) {
            Some("text_delta") => untagged(&value).map(Self::Text),
            Some("input_json_delta") => untagged(&value).map(Self::InputJson),
            Some("thinking_delta") => untagged(&value).map(Self::Thinking),
            Some("signature_delta") => untagged(&value).map(Self::Signature),
            Some("citations_delta") => untagged(&value).map(Self::Citations),
            _ => None,
        };
        Ok(typed.unwrap_or(Self::Unknown(value)))
    }
}

impl Serialize for ContentDelta {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = match self {
            Self::Text(d) => tagged("text_delta", d),
            Self::InputJson(d) => tagged("input_json_delta", d),
            Self::Thinking(d) => tagged("thinking_delta", d),
            Self::Signature(d) => tagged("signature_delta", d),
            Self::Citations(d) => tagged("citations_delta", d),
            Self::Unknown(v) => v.clone(),
        };
        value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for StreamEvent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let event = match value.get("type").and_then(Value::as_str) {
            Some("message_start") => untagged(&value).map(Self::MessageStart),
            Some("content_block_start") => untagged(&value).map(Self::ContentBlockStart),
            Some("content_block_delta") => untagged(&value).map(Self::ContentBlockDelta),
            Some("content_block_stop") => untagged(&value).map(Self::ContentBlockStop),
            Some("message_delta") => untagged(&value).map(Self::MessageDelta),
            Some("message_stop") => untagged(&value).map(Self::MessageStop),
            Some("ping") if value.as_object().is_some_and(|o| o.len() == 1) => Some(Self::Ping),
            Some("error") => untagged(&value).map(Self::Error),
            _ => None,
        };
        Ok(event.unwrap_or(Self::Unknown(value)))
    }
}

impl Serialize for StreamEvent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let value = match self {
            Self::MessageStart(e) => tagged("message_start", e),
            Self::ContentBlockStart(e) => tagged("content_block_start", e),
            Self::ContentBlockDelta(e) => tagged("content_block_delta", e),
            Self::ContentBlockStop(e) => tagged("content_block_stop", e),
            Self::MessageDelta(e) => tagged("message_delta", e),
            Self::MessageStop(e) => tagged("message_stop", e),
            Self::Ping => tagged("ping", &Map::new()),
            Self::Error(e) => tagged("error", e),
            Self::Unknown(v) => v.clone(),
        };
        value.serialize(serializer)
    }
}
