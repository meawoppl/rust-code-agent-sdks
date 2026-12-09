//! Coverage for the CLI 2.1.337 stream-json drift.
//!
//! 2.1.336 → 2.1.337 added `auto_mode_check_block` on results,
//! `system/api_retry` and `system/informational`; `errors` on success
//! results beside `auto_mode_unchecked` permission denials;
//! `resume_refusal` and `startup_failure_detail` on results; `error_source`
//! on `auth_status`; `task_type` and the `unfinished_at_resume` reason on
//! `task_notification`; `start_time` on `background_tasks_changed` entries;
//! `comparison_fork_asked` / `comparison_fork_deny_mark` on
//! `turn_handoff_available`; `hook_source` on `prompt_submit_outcome`; and
//! `built_in` on MCP server entries.
//!
//! Each frame below carries the new fields and is asserted **fully wrapped** —
//! the typed model captures every wire field with nothing left in an untyped
//! escape hatch.

use claude_codes::{
    assert_fully_wrapped, AuthErrorSource, AutoModeCheckBlock, AutoModeUnchecked, ClaudeOutput,
    KnownSystemEvent, StartupFailureDetail, TaskEndReason, ToolMcpServer,
};
use serde_json::json;

fn system(frame: serde_json::Value) -> claude_codes::SystemMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    sys
}

fn result(extra: serde_json::Value) -> claude_codes::io::ResultMessage {
    let mut frame = json!({
        "type": "result",
        "subtype": "success",
        "is_error": false,
        "duration_ms": 1200,
        "duration_api_ms": 900,
        "num_turns": 1,
        "result": "done",
        "stop_reason": "end_turn",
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
        "permission_denials": []
    });
    for (k, v) in extra.as_object().unwrap() {
        frame[k] = v.clone();
    }
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Result(result) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Result");
    };
    result
}

/// A success result can be an error when auto mode could not check some
/// actions; the denials say which, and the result says where the check was
/// lost.
#[test]
fn success_result_carries_unchecked_denials_and_check_block() {
    let r = result(json!({
        "is_error": true,
        "errors": ["Some actions did not run because auto mode could not check them."],
        "permission_denials": [{
            "tool_name": "Bash",
            "tool_use_id": "toolu_1",
            "tool_input": {"command": "rm -rf build"},
            "auto_mode_unchecked": "no_verdict"
        }],
        "auto_mode_check_block": "not_served"
    }));
    assert!(r.is_error);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(
        r.permission_denials[0].auto_mode_unchecked,
        Some(AutoModeUnchecked::NoVerdict)
    );
    assert_eq!(r.auto_mode_check_block, Some(AutoModeCheckBlock::NotServed));
}

/// A malformed `auto_mode_check_block` reads as absent; an unknown value is
/// kept.
#[test]
fn auto_mode_check_block_is_lenient() {
    let r: claude_codes::io::ResultMessage = serde_json::from_value(json!({
        "subtype": "success",
        "is_error": false,
        "duration_ms": 1,
        "duration_api_ms": 1,
        "num_turns": 1,
        "session_id": "s1",
        "total_cost_usd": 0.0,
        "auto_mode_check_block": 7
    }))
    .unwrap();
    assert_eq!(r.auto_mode_check_block, None);
    assert_eq!(
        AutoModeCheckBlock::from("lost_somewhere"),
        AutoModeCheckBlock::Unknown("lost_somewhere".into())
    );
}

/// The zeroed startup-failure result names the specific org-config cause
/// and a refused resume's cause.
#[test]
fn result_carries_startup_failure_detail_and_resume_refusal() {
    let r = result(json!({
        "subtype": "error_during_execution",
        "is_error": true,
        "num_turns": 0,
        "result": null,
        "errors": ["Your organization does not allow this IP address."],
        "startup_failure_reason": "org_config_refused",
        "startup_failure_detail": "ip_not_in_allowed_range",
        "resume_refusal": "session_in_use"
    }));
    assert_eq!(
        r.startup_failure_detail,
        Some(StartupFailureDetail::IpNotInAllowedRange)
    );
    assert_eq!(r.resume_refusal.as_deref(), Some("session_in_use"));
}

/// `auth_status` names the setting whose command failed.
#[test]
fn auth_status_carries_error_source() {
    let frame = json!({
        "type": "auth_status",
        "isAuthenticating": false,
        "output": [],
        "error": "awsAuthRefresh: token expired",
        "error_source": "awsAuthRefresh",
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::AuthStatus(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected AuthStatus");
    };
    assert_eq!(msg.error_source, Some(AuthErrorSource::AwsAuthRefresh));
}

/// The third lost check in a row of one model call says so on the retry.
#[test]
fn api_retry_carries_auto_mode_check_block() {
    let sys = system(json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": 3,
        "max_retries": 10,
        "retry_delay_ms": 2000,
        "error_status": 403,
        "error": "check_refused_on_route",
        "auto_mode_check_block": "refused_on_route",
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::ApiRetry(msg)) = sys.as_known_system_event() else {
        panic!("expected ApiRetry");
    };
    assert_eq!(
        msg.auto_mode_check_block,
        Some(AutoModeCheckBlock::RefusedOnRoute)
    );
}

/// The `auto_mode_no_server_check` line carries the block, and a hook's
/// prompt outcome names the plugin or skill whose hook it was.
#[test]
fn informational_carries_check_block_and_hook_source() {
    let sys = system(json!({
        "type": "system",
        "subtype": "informational",
        "content": "Auto mode's check did not run.",
        "level": "warning",
        "tag": "auto_mode_no_server_check",
        "auto_mode_check_block": "dropped_on_route",
        "prompt_submit_outcome": {
            "kind": "blocked_by_hook",
            "prompt_kept": false,
            "reason": "Not allowed",
            "hook_source": "plugin:guard"
        },
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::Informational(msg)) = sys.as_known_system_event() else {
        panic!("expected Informational");
    };
    assert_eq!(
        msg.auto_mode_check_block,
        Some(AutoModeCheckBlock::DroppedOnRoute)
    );
    assert_eq!(
        msg.prompt_submit_outcome.unwrap().hook_source.as_deref(),
        Some("plugin:guard")
    );
}

/// A resumed process closes a task it has no end for, and names its type.
#[test]
fn task_notification_unfinished_at_resume() {
    let sys = system(json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "t1",
        "status": "stopped",
        "output_file": "",
        "summary": "The task did not finish before the session resumed.",
        "reason": "unfinished_at_resume",
        "task_type": "local_agent",
        "uuid": "u1",
        "session_id": "s1"
    }));
    let note = sys.as_task_notification().expect("task_notification");
    assert_eq!(note.reason, Some(TaskEndReason::UnfinishedAtResume));
    assert_eq!(note.task_type.as_deref(), Some("local_agent"));
}

/// Background task entries carry when this process began tracking them.
#[test]
fn background_tasks_changed_carries_start_time() {
    let sys = system(json!({
        "type": "system",
        "subtype": "background_tasks_changed",
        "tasks": [{
            "task_id": "t1",
            "task_type": "local_bash",
            "description": "npm test",
            "start_time": 1_796_000_000_000_i64
        }],
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::BackgroundTasksChanged(msg)) = sys.as_known_system_event() else {
        panic!("expected BackgroundTasksChanged");
    };
    assert_eq!(msg.tasks[0].start_time, Some(1_796_000_000_000));
}

/// A cloud worker advertises the comparison-fork ask and deny mark.
#[test]
fn turn_handoff_available_carries_comparison_fork_flags() {
    let sys = system(json!({
        "type": "system",
        "subtype": "turn_handoff_available",
        "v": 1,
        "tools": ["Bash"],
        "worker_epoch": 5,
        "comparison_fork": true,
        "comparison_fork_asked": true,
        "comparison_fork_deny_mark": true,
        "uuid": "u1",
        "session_id": "s1"
    }));
    let msg = sys
        .as_turn_handoff_available()
        .expect("turn_handoff_available");
    assert_eq!(msg.comparison_fork_asked, Some(true));
    assert_eq!(msg.comparison_fork_deny_mark, Some(true));
    assert!(msg.extra.is_empty());
}

/// MCP server entries say whether the desktop app owns the server.
#[test]
fn mcp_server_carries_built_in() {
    let server: ToolMcpServer = serde_json::from_value(json!({
        "name": "computer",
        "source": "dynamic",
        "built_in": true
    }))
    .unwrap();
    assert_eq!(server.built_in, Some(true));
}
