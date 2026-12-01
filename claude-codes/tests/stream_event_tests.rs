//! `--include-partial-messages` captures from CLI 2.1.332
//! (`test_cases/stream_captures/`): typed parsing, lossless round trips, and
//! `StreamAssembler` replays checked against the CLI's own `assistant` frames.

use claude_codes::io::{
    ClaudeOutput, ContentBlock, ContentDelta, LiveContent, StreamAssembler, StreamEvent,
};
use serde_json::Value;

const CAPTURES: &[&str] = &[
    "text_and_tool",
    "thinking_updates",
    "thinking_summarized",
    "text_runs_joined",
    "interrupt",
    "parallel_tools",
];

fn frames(name: &str) -> Vec<(Value, ClaudeOutput)> {
    let path = format!(
        "{}/test_cases/stream_captures/{name}.jsonl",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let raw: Value = serde_json::from_str(l).unwrap();
            let out: ClaudeOutput = serde_json::from_str(l)
                .unwrap_or_else(|e| panic!("{name}: frame failed to parse: {e}\n{l}"));
            (raw, out)
        })
        .collect()
}

/// Every captured stream event and delta parses as a typed variant (never
/// `Unknown`) and re-serializes to exactly the original JSON.
#[test]
fn every_stream_event_is_typed_and_round_trips() {
    for name in CAPTURES {
        for (raw, out) in frames(name) {
            let ClaudeOutput::StreamEvent(frame) = out else {
                continue;
            };
            assert!(
                !matches!(frame.event, StreamEvent::Unknown(_)),
                "{name}: untyped event {}",
                raw["event"]
            );
            if let StreamEvent::ContentBlockDelta(d) = &frame.event {
                assert!(
                    !matches!(d.delta, ContentDelta::Unknown(_)),
                    "{name}: untyped delta {}",
                    raw["event"]
                );
            }
            assert_eq!(
                serde_json::to_value(&frame.event).unwrap(),
                raw["event"],
                "{name}: event did not round-trip"
            );
        }
    }
}

/// Unknown event or delta types, and known types in an unexpected shape,
/// parse as `Unknown` holding the raw JSON instead of failing.
#[test]
fn unknown_and_malformed_events_fall_back_to_raw() {
    for raw in [
        r#"{"type":"content_block_restated","message_id":"m","index":0}"#,
        r#"{"type":"content_block_delta","index":"not-a-number","delta":{}}"#,
    ] {
        let event: StreamEvent = serde_json::from_str(raw).unwrap();
        assert!(matches!(event, StreamEvent::Unknown(_)));
        assert_eq!(
            serde_json::to_value(&event).unwrap(),
            serde_json::from_str::<Value>(raw).unwrap()
        );
    }
    let delta: ContentDelta =
        serde_json::from_str(r#"{"type":"compaction_delta","content":"x"}"#).unwrap();
    assert!(matches!(delta, ContentDelta::Unknown(_)));
}

/// Text a live block shows, in the terms its `assistant` block uses.
fn live_text(content: &LiveContent) -> Option<String> {
    match content {
        LiveContent::Text { text, .. } => Some(text.clone()),
        LiveContent::Thinking { thinking, .. } => Some(thinking.clone()),
        _ => None,
    }
}

/// Replaying each capture, the live block the assembler built from deltas
/// equals the block in the CLI's `assistant` frame that finalizes it, and
/// nothing is left live after the turn's `result`.
#[test]
fn assembler_rebuilds_each_block_its_assistant_frame_carries() {
    let mut checked = 0;
    for name in CAPTURES {
        let mut asm = StreamAssembler::new();
        for (_, out) in frames(name) {
            if let ClaudeOutput::Assistant(msg) = &out {
                let live = asm
                    .live_messages()
                    .find(|m| m.api_message_id == msg.message.id);
                if let (Some(live), Some(block)) = (live, msg.message.content.first()) {
                    let (_, first) = live.live_blocks().next().expect("a live block to finalize");
                    match block {
                        ContentBlock::ToolUse(tool) => {
                            assert_eq!(first.tool_input().as_ref(), Some(&tool.input), "{name}");
                        }
                        ContentBlock::Text(text) if live.text_runs_joined => {
                            // One frame carries the joined run of text blocks.
                            let run: String = live
                                .live_blocks()
                                .map_while(|(_, b)| match &b.content {
                                    LiveContent::Text { text, .. } => Some(text.as_str()),
                                    _ => None,
                                })
                                .collect();
                            assert_eq!(run, text.text, "{name}");
                        }
                        ContentBlock::Text(text) => {
                            assert_eq!(live_text(&first.content), Some(text.text.clone()), "{name}")
                        }
                        ContentBlock::Thinking(thinking) => {
                            assert_eq!(
                                live_text(&first.content),
                                Some(thinking.thinking.clone()),
                                "{name}"
                            );
                            if let LiveContent::Thinking { signature, .. } = &first.content {
                                assert_eq!(signature, &thinking.signature, "{name}");
                            }
                        }
                        _ => {}
                    }
                    checked += 1;
                }
            }
            asm.ingest(&out);
        }
        assert!(asm.is_empty(), "{name}: live state left after the result");
    }
    assert!(checked >= 10, "only {checked} blocks compared");
}

/// In the CLI's default `thinking.display: "updates"` mode a live thinking
/// block has no text, and its token estimate is the sum of its deltas'.
#[test]
fn thinking_updates_mode_streams_no_text() {
    let mut asm = StreamAssembler::new();
    let mut estimate_sum = 0;
    let mut saw_thinking = false;
    for (_, out) in frames("thinking_updates") {
        if let ClaudeOutput::StreamEvent(f) = &out {
            if let StreamEvent::ContentBlockDelta(d) = &f.event {
                if let ContentDelta::Thinking(t) = &d.delta {
                    estimate_sum += t.estimated_tokens.unwrap_or(0);
                }
            }
        }
        asm.ingest(&out);
        for m in asm.live_messages() {
            for (_, b) in m.live_blocks() {
                if let LiveContent::Thinking {
                    thinking,
                    estimated_tokens,
                    ..
                } = &b.content
                {
                    saw_thinking = true;
                    assert!(thinking.is_empty());
                    assert_eq!(*estimated_tokens, estimate_sum);
                }
            }
        }
    }
    assert!(saw_thinking);
}

/// `estimated_tokens` from successive thinking deltas add up on the live
/// thinking block.
#[test]
fn thinking_estimates_accumulate() {
    let frame = |event: &str| -> ClaudeOutput {
        serde_json::from_str(&format!(
            r#"{{"type":"stream_event","event":{event},"parent_tool_use_id":null,"uuid":"u","session_id":"s","api_message_id":"msg_1"}}"#
        ))
        .unwrap()
    };
    let mut asm = StreamAssembler::new();
    asm.ingest(&frame(
        r#"{"type":"message_start","message":{"id":"msg_1","model":"m","role":"assistant","content":[]}}"#,
    ));
    asm.ingest(&frame(
        r#"{"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":"","signature":""}}"#,
    ));
    for n in [50, 70] {
        asm.ingest(&frame(&format!(
            r#"{{"type":"content_block_delta","index":0,"delta":{{"type":"thinking_delta","thinking":"","estimated_tokens":{n}}}}}"#
        )));
    }
    let (_, block) = asm
        .live_messages()
        .next()
        .unwrap()
        .live_blocks()
        .next()
        .unwrap();
    assert!(matches!(
        block.content,
        LiveContent::Thinking {
            estimated_tokens: 120,
            ..
        }
    ));
}

/// An interrupted stream's CLI-made `message_stop` drops the blocks its
/// `abandoned_blocks` names, and the turn ends with nothing live.
#[test]
fn interrupt_drops_abandoned_blocks() {
    let mut asm = StreamAssembler::new();
    let mut saw_abandoned = false;
    for (_, out) in frames("interrupt") {
        let abandoned = match &out {
            ClaudeOutput::StreamEvent(f) => f.abandoned_blocks.clone(),
            _ => None,
        };
        asm.ingest(&out);
        if let Some(a) = abandoned {
            saw_abandoned = true;
            for m in asm.live_messages() {
                if m.api_message_id == a.api_message_id {
                    assert!(m.blocks.keys().all(|i| (*i as u64) < a.from_block_index));
                }
            }
        }
    }
    assert!(saw_abandoned);
    assert!(asm.is_empty());
}

/// A long reply's live text block updates many times and only ever grows.
#[test]
fn live_text_grows_while_streaming() {
    let mut asm = StreamAssembler::new();
    let mut lengths = Vec::new();
    for (_, out) in frames("interrupt") {
        if !asm.ingest(&out) {
            continue;
        }
        if let Some(LiveContent::Text { text, .. }) = asm
            .live_messages()
            .last()
            .and_then(|m| m.live_blocks().last())
            .map(|(_, b)| &b.content)
        {
            lengths.push(text.len());
        }
    }
    assert!(lengths.len() > 10, "text never streamed");
    assert!(lengths.windows(2).all(|w| w[0] <= w[1]));
}
