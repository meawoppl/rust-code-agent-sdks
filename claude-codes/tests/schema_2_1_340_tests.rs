//! Coverage for the CLI 2.1.340 stream-json drift.
//!
//! 2.1.340 is a Bun AOT build with no JavaScript source, so its zod schemas
//! could not be extracted. The live wrapping audit found `accepts_messages`
//! on `task_started`. The frame below is the one the audit captured, and it
//! is asserted **fully wrapped**.

use claude_codes::{assert_fully_wrapped, ClaudeOutput};
use serde_json::json;

/// A subagent's start says whether it takes messages while it runs.
#[test]
fn task_started_carries_accepts_messages() {
    let frame = json!({
        "type": "system",
        "subtype": "task_started",
        "accepts_messages": true,
        "description": "Compute 6 times 7",
        "is_backgrounded": false,
        "prompt": "Compute 6 times 7. Reply with just the number, nothing else. No tools are needed.",
        "run_id": "0mxf7k85f-57a515b1",
        "session_id": "4e62ce9c-c66d-4362-8963-03a2028c0b88",
        "spawn_depth": 1,
        "subagent_type": "general-purpose",
        "task_id": "a30c6e763347fc86f",
        "task_type": "local_agent",
        "tool_use_id": "toolu_01Tm8jtrDusHMkssTxWdLLBc",
        "uuid": "34d048fc-de92-417a-8a8b-54fbd3d4d007",
        "written_at": "2026-12-08T21:25:20.836Z"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    let started = sys.as_task_started().expect("task_started");
    assert_eq!(started.accepts_messages, Some(true));
}

/// Older CLIs leave the field out, and it stays out on re-serialization.
#[test]
fn task_started_without_accepts_messages() {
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
    assert_eq!(started.accepts_messages, None);
    let back = serde_json::to_value(started).unwrap();
    assert!(back.get("accepts_messages").is_none());
}
