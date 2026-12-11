//! Coverage for the CLI 2.1.345 stream-json drift.
//!
//! 2.1.345 is a Bun AOT build with no JavaScript source, so its zod schemas
//! could not be extracted. The public Agent SDK types (0.3.341 → 0.3.345)
//! show `nobody_to_ask` as a new `auto_mode_unchecked` value,
//! `five_hour_line_reached` as a new `terminal_reason`, and `non_blocking`
//! on `can_use_tool` permission requests. Each frame below is asserted
//! **fully wrapped**.

use claude_codes::{assert_fully_wrapped, AutoModeUnchecked, ClaudeOutput, ControlRequestPayload};
use serde_json::json;

/// A denial outside auto mode, where the call needed a person and nobody
/// could be asked.
#[test]
fn result_carries_nobody_to_ask_denial_and_new_terminal_reason() {
    let frame = json!({
        "type": "result",
        "subtype": "success",
        "is_error": true,
        "errors": ["Some actions did not run because nobody could approve them."],
        "duration_ms": 1200,
        "duration_api_ms": 900,
        "num_turns": 1,
        "result": "done",
        "stop_reason": "end_turn",
        "terminal_reason": "five_hour_line_reached",
        "session_id": "s1",
        "uuid": "u1",
        "total_cost_usd": 0.01,
        "usage": {
            "input_tokens": 10,
            "output_tokens": 38,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0
        },
        "modelUsage": {},
        "permission_denials": [{
            "tool_name": "Bash",
            "tool_use_id": "toolu_1",
            "tool_input": {"command": "rm -rf build"},
            "auto_mode_unchecked": "nobody_to_ask"
        }]
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Result(r) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Result");
    };
    assert_eq!(
        r.permission_denials[0].auto_mode_unchecked,
        Some(AutoModeUnchecked::NobodyToAsk)
    );
    assert_eq!(AutoModeUnchecked::NobodyToAsk.as_str(), "nobody_to_ask");
    assert_eq!(r.terminal_reason.as_deref(), Some("five_hour_line_reached"));
}

/// A permission request Claude doesn't wait on says so.
#[test]
fn can_use_tool_carries_non_blocking() {
    let frame = json!({
        "type": "control_request",
        "request_id": "perm-1",
        "request": {
            "subtype": "can_use_tool",
            "tool_name": "Bash",
            "input": {"command": "ls"},
            "permission_suggestions": [],
            "tool_use_id": "toolu_1",
            "non_blocking": true
        }
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::ControlRequest(req) = serde_json::from_value(frame).unwrap() else {
        panic!("expected ControlRequest");
    };
    let ControlRequestPayload::CanUseTool(perm) = req.request else {
        panic!("expected CanUseTool");
    };
    assert_eq!(perm.non_blocking, Some(true));
}
