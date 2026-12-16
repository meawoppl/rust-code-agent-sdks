//! Coverage for the CLI 2.1.350 stream-json drift.
//!
//! 2.1.350 is a Bun AOT build with no JavaScript source, so its zod schemas
//! could not be extracted. The live wrapping audit found `wakes_on_message`
//! on `task_started`. The frame below is the one the audit captured, and it
//! is asserted **fully wrapped**.

use claude_codes::{assert_fully_wrapped, ClaudeOutput};
use serde_json::json;

/// A subagent's start says whether a message sent to it wakes it.
#[test]
fn task_started_carries_wakes_on_message() {
    let frame = json!({
        "type": "system",
        "subtype": "task_started",
        "accepts_messages": true,
        "description": "Compute 6 times 7",
        "is_backgrounded": false,
        "prompt": "Compute 6 times 7. Reply with just the number, nothing else.",
        "run_id": "0mxqn32n1-4f80dd38",
        "session_id": "5849bdae-9e11-4db2-91c4-af7167cb3505",
        "spawn_depth": 1,
        "subagent_type": "general-purpose",
        "task_id": "a50e7267bd13f96b2",
        "task_type": "local_agent",
        "tool_use_id": "toolu_01UtiBdZEfZq9Kr2WFtPunG3",
        "uuid": "2a83c330-9b32-4da2-a63f-17933221ae24",
        "wakes_on_message": true,
        "written_at": "2026-12-16T21:25:22.337Z"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    let started = sys.as_task_started().expect("task_started");
    assert_eq!(started.wakes_on_message, Some(true));
    assert_eq!(started.accepts_messages, Some(true));
}

/// Older CLIs leave the field out, and it stays out on re-serialization.
#[test]
fn task_started_without_wakes_on_message() {
    let frame = json!({
        "type": "system",
        "subtype": "task_started",
        "task_id": "t1",
        "description": "d",
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    let started = sys.as_task_started().expect("task_started");
    assert_eq!(started.wakes_on_message, None);
    let back = serde_json::to_value(started).unwrap();
    assert!(back.get("wakes_on_message").is_none());
}
