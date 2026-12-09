//! Coverage for the CLI 2.1.336 stream-json drift.
//!
//! 2.1.335 → 2.1.336 added the `system/subagent_file_changes` subtype,
//! `tool_use_labels` on assistant frames, `failure` / `turn_limit` /
//! `no_report_note` on `task_notification`, `plan_feedback` /
//! `relayed_person_turn` on user frames (modeled with the older
//! `plan_content`), and `mcp_server` on `tool_result_meta` entries.
//!
//! Each frame below carries the new fields and is asserted **fully wrapped** —
//! the typed model captures every wire field with nothing left in an untyped
//! escape hatch.

use claude_codes::{
    assert_fully_wrapped, ClaudeOutput, KnownSystemEvent, SubagentApiFailure, SubagentTurnLimit,
    ToolMcpServer, ToolUseLabel,
};
use serde_json::json;

fn system(frame: serde_json::Value) -> claude_codes::SystemMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    sys
}

fn user(extra: serde_json::Value) -> claude_codes::io::UserMessage {
    let mut frame = json!({
        "type": "user",
        "message": {"role": "user", "content": [{"type": "text", "text": "Implement the plan."}]},
        "parent_tool_use_id": null,
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    });
    for (k, v) in extra.as_object().unwrap() {
        frame[k] = v.clone();
    }
    assert_fully_wrapped(&frame);
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    user
}

/// The files subagents and Stop hooks changed arrive ahead of the result.
#[test]
fn subagent_file_changes_parses() {
    let diff = json!({
        "screened": false,
        "files": [{"path": "src/lib.rs", "added": 3, "removed": 1}]
    });
    let sys = system(json!({
        "type": "system",
        "subtype": "subagent_file_changes",
        "bash_edit_diff": diff,
        "uuid": "u1",
        "session_id": "s1",
        "written_at": "2026-12-03T18:30:00.000Z"
    }));
    assert!(sys.is_subagent_file_changes());
    let Some(KnownSystemEvent::SubagentFileChanges(msg)) = sys.as_known_system_event() else {
        panic!("expected SubagentFileChanges");
    };
    assert_eq!(msg.bash_edit_diff, diff);
    assert_eq!(
        sys.as_subagent_file_changes().unwrap().session_id,
        "s1".to_string()
    );
}

/// Assistant frames carry per-block row text for their tool calls.
#[test]
fn assistant_carries_tool_use_labels() {
    let frame = json!({
        "type": "assistant",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "claude-opus-5-5",
            "content": [{"type": "tool_use", "id": "toolu_1", "name": "CronList", "input": {}}],
            "stop_reason": null,
            "usage": {"input_tokens": 1, "output_tokens": 1}
        },
        "tool_use_labels": [{
            "id": "toolu_1",
            "running": "Listing scheduled prompts",
            "done": "Listed scheduled prompts",
            "failed": "Failed to list scheduled prompts"
        }],
        "session_id": "s1",
        "uuid": "u1",
        "parent_tool_use_id": null
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(
        msg.tool_use_labels,
        vec![ToolUseLabel {
            id: "toolu_1".into(),
            running: "Listing scheduled prompts".into(),
            done: "Listed scheduled prompts".into(),
            failed: "Failed to list scheduled prompts".into(),
        }]
    );
}

/// A subagent that ended on an API error, at its turn limit, or without
/// its owed report says so on its notification.
#[test]
fn task_notification_failure_turn_limit_and_no_report_note() {
    let sys = system(json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "t1",
        "status": "failed",
        "output_file": "",
        "summary": "Agent failed: Overloaded (overloaded_error, 529)",
        "failure": {"message": "Overloaded", "details": "overloaded_error, 529"},
        "turn_limit": {"turns": 50, "note": "The run stopped at its 50-turn limit."},
        "no_report_note": "The agent ended without its report.",
        "uuid": "u1",
        "session_id": "s1"
    }));
    let note = sys.as_task_notification().expect("task_notification");
    assert_eq!(
        note.failure,
        Some(SubagentApiFailure {
            message: "Overloaded".into(),
            details: "overloaded_error, 529".into(),
        })
    );
    assert_eq!(
        note.turn_limit,
        Some(SubagentTurnLimit {
            turns: 50,
            note: "The run stopped at its 50-turn limit.".into(),
        })
    );
    assert_eq!(
        note.no_report_note.as_deref(),
        Some("The agent ended without its report.")
    );
}

/// A plan approved with its context cleared carries the plan and what the
/// person typed with the approval.
#[test]
fn user_carries_plan_feedback_and_relayed_person_turn() {
    let msg = user(json!({
        "plan_content": "1. Add the field\n2. Test it",
        "plan_feedback": "",
        "relayed_person_turn": true
    }));
    assert_eq!(
        msg.plan_content.as_deref(),
        Some("1. Add the field\n2. Test it")
    );
    assert_eq!(msg.plan_feedback.as_deref(), Some(""));
    assert_eq!(msg.relayed_person_turn, Some(true));
}

/// A subagent's MCP App tool result names the server that ran it; a
/// malformed value reads as absent.
#[test]
fn tool_result_meta_carries_mcp_server() {
    let msg = user(json!({
        "message": {
            "role": "user",
            "content": [{"type": "tool_result", "tool_use_id": "toolu_1", "content": "ok"}]
        },
        "tool_result_meta": [{
            "id": "toolu_1",
            "mcp_server": {"name": "figma", "source": "agent", "opens_mcp_app": true}
        }]
    }));
    let meta = &msg.tool_result_meta.unwrap()[0];
    assert_eq!(
        meta.mcp_server,
        Some(ToolMcpServer {
            name: "figma".into(),
            source: "agent".into(),
            opens_mcp_app: Some(true),
            built_in: None,
        })
    );

    let frame = json!({
        "type": "user",
        "message": {"role": "user", "content": "x"},
        "parent_tool_use_id": null,
        "tool_result_meta": [{"id": "toolu_1", "mcp_server": "figma"}],
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    });
    let ClaudeOutput::User(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    assert_eq!(msg.tool_result_meta.unwrap()[0].mcp_server, None);
}
