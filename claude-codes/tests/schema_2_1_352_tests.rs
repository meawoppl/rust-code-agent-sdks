//! Coverage for the CLI 2.1.352 stream-json drift.
//!
//! 2.1.352 is a Bun AOT build with no JavaScript source, so its zod schemas
//! could not be extracted. The live wrapping audit found `parts` on the
//! `tool_result_meta` entries of a `user` frame. The frame below is the one
//! the audit captured (report text shortened), and it is asserted **fully
//! wrapped**.

use claude_codes::io::UserMessage;
use claude_codes::{assert_fully_wrapped, ClaudeOutput, ToolResultPartKind};
use serde_json::json;

fn hand_back_frame(parts: serde_json::Value) -> serde_json::Value {
    json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": [{
                "type": "tool_result",
                "tool_use_id": "toolu_019QetLAp5XrbUgPE14Q8nyH",
                "content": [{"type": "text", "text": "[Subagent hand-back] The report follows:\n  42\n"}]
            }]
        },
        "parent_tool_use_id": null,
        "session_id": "11cfbaec-40b7-4073-9d48-faffe80d9793",
        "timestamp": "2026-12-17T21:23:22.817Z",
        "tool_result_meta": [{
            "id": "toolu_019QetLAp5XrbUgPE14Q8nyH",
            "parts": parts,
            "permission_decision": {"decision": "accept", "reason_type": "mode", "source": "config"}
        }],
        "uuid": "5659be42-f0d1-473d-bc64-4d99b1ca5321"
    })
}

fn parse_user(frame: serde_json::Value) -> UserMessage {
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    user
}

/// A foreground agent's framed result lists its parts in order.
#[test]
fn tool_result_meta_carries_parts() {
    let frame = hand_back_frame(json!([
        {"kind": "note", "length": 0},
        {"kind": "wording", "length": 475},
        {"kind": "report", "length": 4},
        {"kind": "other", "length": 1},
        {"kind": "wording", "length": 195}
    ]));
    assert_fully_wrapped(&frame);
    let user = parse_user(frame);
    let parts = user.tool_result_meta.as_ref().unwrap()[0]
        .parts
        .as_ref()
        .expect("parts");
    let kinds: Vec<_> = parts.iter().map(|p| p.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            ToolResultPartKind::Note,
            ToolResultPartKind::Wording,
            ToolResultPartKind::Report,
            ToolResultPartKind::Other,
            ToolResultPartKind::Wording,
        ]
    );
    assert_eq!(parts.iter().map(|p| p.length).sum::<u64>(), 675);
}

/// Kinds this crate does not know survive a round trip, and search kinds
/// with underscores map to their variants.
#[test]
fn tool_result_part_kinds_are_an_open_set() {
    let frame = hand_back_frame(json!([
        {"kind": "past_end", "length": 10},
        {"kind": "total_matches", "length": 2},
        {"kind": "brand_new_kind", "length": 3}
    ]));
    assert_fully_wrapped(&frame);
    let user = parse_user(frame);
    let parts = user.tool_result_meta.as_ref().unwrap()[0]
        .parts
        .as_ref()
        .unwrap();
    assert_eq!(parts[0].kind, ToolResultPartKind::PastEnd);
    assert_eq!(parts[1].kind, ToolResultPartKind::TotalMatches);
    assert_eq!(
        parts[2].kind,
        ToolResultPartKind::Unknown("brand_new_kind".into())
    );
    assert_eq!(parts[2].kind.as_str(), "brand_new_kind");
}

/// A malformed `parts` reads as absent instead of failing the frame, and
/// an absent one stays absent on re-serialization.
#[test]
fn tool_result_meta_parts_lenient_and_omitted() {
    let user = parse_user(hand_back_frame(json!("not-a-list")));
    assert!(user.tool_result_meta.as_ref().unwrap()[0].parts.is_none());

    let mut frame = hand_back_frame(json!([]));
    frame["tool_result_meta"][0]
        .as_object_mut()
        .unwrap()
        .remove("parts");
    let user = parse_user(frame);
    let meta = &user.tool_result_meta.as_ref().unwrap()[0];
    assert!(meta.parts.is_none());
    assert!(serde_json::to_value(meta).unwrap().get("parts").is_none());
}
