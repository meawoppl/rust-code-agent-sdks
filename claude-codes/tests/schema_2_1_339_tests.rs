//! Coverage for the CLI 2.1.339 stream-json drift.
//!
//! 2.1.339 is a Bun AOT build with no JavaScript source, so its zod schemas
//! could not be extracted. The live wrapping audit found
//! `report_message_uuids` on `task_notification`. The frame below is the
//! one the audit captured, with paths and ids shortened, and it is asserted
//! **fully wrapped**.

use claude_codes::{assert_fully_wrapped, ClaudeOutput};
use serde_json::json;

/// A completed subagent's notification names the transcript message that
/// holds its report.
#[test]
fn task_notification_carries_report_message_uuids() {
    let frame = json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "a864532a6bb4b0dd1",
        "run_id": "0mxe7kd78-606a1aaa",
        "tool_use_id": "toolu_013bvK1JPY5LNjvmLjHoDoMS",
        "status": "completed",
        "output_file": "/tmp/tasks/a864532a6bb4b0dd1.output",
        "summary": "42",
        "report_message_uuids": ["2486add4-9af0-46fd-bb2a-d74ec5a84008"],
        "usage": {"duration_ms": 666, "tool_uses": 0, "total_tokens": 24892},
        "uuid": "c43f3120-aecf-484e-b03f-bce186455584",
        "session_id": "522db690-a494-4608-8248-f890061ebb41",
        "written_at": "2026-12-08T04:37:41.866Z"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    let note = sys.as_task_notification().expect("task_notification");
    assert_eq!(
        note.report_message_uuids,
        vec!["2486add4-9af0-46fd-bb2a-d74ec5a84008".to_string()]
    );
}

/// Older CLIs leave the field out, and it stays out on re-serialization.
#[test]
fn task_notification_without_report_message_uuids() {
    let frame = json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "t1",
        "status": "completed",
        "output_file": "",
        "summary": "done",
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    let note = sys.as_task_notification().expect("task_notification");
    assert!(note.report_message_uuids.is_empty());
    let back = serde_json::to_value(note).unwrap();
    assert!(back.get("report_message_uuids").is_none());
}
