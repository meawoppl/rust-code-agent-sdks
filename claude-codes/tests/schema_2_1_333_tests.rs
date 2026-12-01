//! Coverage for the CLI 2.1.333 stream-json drift.
//!
//! 2.1.332 → 2.1.333 added `written_at` to every frame, `code_mode` and the
//! `mcp_servers_denied_by_name` / `mcp_servers_left_out_by_lock` lists on
//! `system/init`, `code_mode_refusal` on results and `system/notification`,
//! `waiting_on_agents` on `task_notification`, a `review_warning` patch on
//! `task_updated`, `description` on `tool_progress`, `local_command_run` on
//! user frames, `screened_by_plugin` / `input_changed` on `tool_result_meta`
//! entries, `hostLineRunsOwn` on command rows, and the `launcher_helper`,
//! `refusal` and `body_kind` api_error parameters.
//!
//! Each frame below carries the new fields and is asserted **fully wrapped** —
//! the typed model captures every wire field with nothing left in an untyped
//! escape hatch.

use claude_codes::{
    assert_fully_wrapped, ApiErrorBodyKind, ApiErrorRefusal, ClaudeOutput, KnownSystemEvent,
    McpConfigScope, TaskReviewWarningKind,
};
use serde_json::json;

const WRITTEN_AT: &str = "2026-11-30T19:30:00.123Z";

fn system(frame: serde_json::Value) -> claude_codes::SystemMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    sys
}

fn user(frame: serde_json::Value) -> claude_codes::io::UserMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    user
}

/// `written_at` rides on the system envelope, so every subtype's typed view
/// still round-trips without it.
#[test]
fn system_written_at_is_on_the_envelope() {
    let sys = system(json!({
        "type": "system",
        "subtype": "shell_cwd",
        "cwd": "/work",
        "written_at": WRITTEN_AT,
        "uuid": "u1",
        "session_id": "s1"
    }));
    assert_eq!(sys.written_at.as_deref(), Some(WRITTEN_AT));
    assert!(sys.data.get("written_at").is_none());

    let reserialized = serde_json::to_value(&sys).unwrap();
    assert_eq!(reserialized["written_at"], json!(WRITTEN_AT));
}

/// The top-level frames carry `written_at` as their own field.
#[test]
fn top_level_frames_carry_written_at() {
    let frames = [
        json!({
            "type": "tool_progress",
            "tool_use_id": "toolu_1",
            "tool_name": "Bash",
            "parent_tool_use_id": null,
            "elapsed_time_seconds": 2.5,
            "description": "Running the tests",
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "command_lifecycle",
            "command_uuid": "c1",
            "state": "queued",
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "auth_status",
            "isAuthenticating": false,
            "output": [],
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "tool_use_summary",
            "summary": "Read two files",
            "preceding_tool_use_ids": ["toolu_1"],
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "prompt_suggestion",
            "suggestion": "run the tests",
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "conversation_reset",
            "new_conversation_id": "c2",
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
        json!({
            "type": "rate_limit_event",
            "rate_limit_info": {"status": "allowed"},
            "written_at": WRITTEN_AT,
            "uuid": "u1",
            "session_id": "s1"
        }),
    ];
    for frame in frames {
        assert_fully_wrapped(&frame);
        let parsed: ClaudeOutput = serde_json::from_value(frame.clone()).unwrap();
        let written_at = match &parsed {
            ClaudeOutput::ToolProgress(m) => {
                assert_eq!(m.description.as_deref(), Some("Running the tests"));
                m.written_at.as_deref()
            }
            ClaudeOutput::CommandLifecycle(m) => m.written_at.as_deref(),
            ClaudeOutput::AuthStatus(m) => m.written_at.as_deref(),
            ClaudeOutput::ToolUseSummary(m) => m.written_at.as_deref(),
            ClaudeOutput::PromptSuggestion(m) => m.written_at.as_deref(),
            ClaudeOutput::ConversationReset(m) => m.written_at.as_deref(),
            ClaudeOutput::RateLimitEvent(m) => m.written_at.as_deref(),
            other => panic!("unexpected frame {other:?}"),
        };
        assert_eq!(written_at, Some(WRITTEN_AT), "{frame}");
    }
}

/// A resume that Code Mode refused ends on a zeroed result that says why.
#[test]
fn result_carries_code_mode_refusal_and_written_at() {
    let frame = json!({
        "type": "result",
        "subtype": "error_during_execution",
        "is_error": true,
        "duration_ms": 0,
        "duration_api_ms": 0,
        "num_turns": 0,
        "session_id": "s1",
        "total_cost_usd": 0.0,
        "usage": {
            "input_tokens": 0,
            "output_tokens": 0,
            "cache_creation_input_tokens": 0,
            "cache_read_input_tokens": 0
        },
        "code_mode_refusal": "resume_not_code_mode",
        "written_at": WRITTEN_AT,
        "uuid": "u1"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Result(result) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Result");
    };
    assert_eq!(
        result.code_mode_refusal.as_deref(),
        Some("resume_not_code_mode")
    );
    assert_eq!(result.written_at.as_deref(), Some(WRITTEN_AT));
}

/// A start without Code Mode says why on its notification.
#[test]
fn notification_carries_code_mode_refusal() {
    let sys = system(json!({
        "type": "system",
        "subtype": "notification",
        "key": "code-mode",
        "text": "Code Mode is off for this session",
        "priority": "medium",
        "code_mode_refusal": "policy",
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::Notification(note)) = sys.as_known_system_event() else {
        panic!("expected Notification");
    };
    assert_eq!(note.code_mode_refusal.as_deref(), Some("policy"));
}

/// Init frames of a Code tab session list the MCP servers it left out.
#[test]
fn init_carries_code_mode_and_left_out_mcp_servers() {
    let sys = system(json!({
        "type": "system",
        "subtype": "init",
        "code_mode": true,
        "mcp_servers_denied_by_name": [
            {"name": "github", "scope": "user"},
            {"name": "jira", "scope": "workspace"}
        ],
        "mcp_servers_left_out_by_lock": [
            {"name": "repo-tools", "scope": "project"},
            {"name": "notes", "scope": "local"}
        ],
        "written_at": WRITTEN_AT,
        "uuid": "u1",
        "session_id": "s1"
    }));
    assert_eq!(sys.written_at.as_deref(), Some(WRITTEN_AT));
    let init = sys.as_init().expect("typed init");
    assert_eq!(init.code_mode, Some(true));

    let denied = init.mcp_servers_denied_by_name.unwrap();
    assert_eq!(denied[0].name, "github");
    assert_eq!(denied[0].scope, McpConfigScope::User);
    assert_eq!(denied[1].scope, McpConfigScope::Unknown("workspace".into()));

    let locked = init.mcp_servers_left_out_by_lock.unwrap();
    assert_eq!(locked[0].scope, McpConfigScope::Project);
    assert_eq!(locked[1].scope, McpConfigScope::Local);
}

/// A subagent that waits for agents it started reports a completed turn that
/// is not its end.
#[test]
fn task_notification_waiting_on_agents() {
    let sys = system(json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "t1",
        "status": "completed",
        "output_file": "",
        "summary": "waiting on two agents",
        "waiting_on_agents": true,
        "uuid": "u1",
        "session_id": "s1"
    }));
    let note = sys.as_task_notification().expect("task_notification");
    assert_eq!(note.waiting_on_agents, Some(true));
}

/// Auto mode's review of a background run arrives as a lone patch.
#[test]
fn task_updated_review_warning() {
    let sys = system(json!({
        "type": "system",
        "subtype": "task_updated",
        "task_id": "t1",
        "run_id": "r1",
        "patch": {
            "review_warning": {"kind": "flagged", "text": "The review blocked this work."}
        },
        "uuid": "u1",
        "session_id": "s1"
    }));
    let updated = sys.as_task_updated().expect("task_updated");
    let warning = updated.patch.review_warning.expect("review_warning");
    assert_eq!(warning.kind, TaskReviewWarningKind::Flagged);
    assert_eq!(warning.text, "The review blocked this work.");

    for wire in ["flagged", "refused", "unavailable", "deferred"] {
        let parsed: TaskReviewWarningKind = serde_json::from_value(json!(wire)).unwrap();
        assert_eq!(parsed.as_str(), wire);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), json!(wire));
    }
}

/// Command rows say when a host's `/name` line runs Claude Code's own
/// command.
#[test]
fn commands_changed_host_line_runs_own() {
    let sys = system(json!({
        "type": "system",
        "subtype": "commands_changed",
        "commands": [
            {"name": "model", "description": "Switch models", "argumentHint": "", "hostLineRunsOwn": true}
        ],
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::CommandsChanged(changed)) = sys.as_known_system_event() else {
        panic!("expected CommandsChanged");
    };
    assert_eq!(changed.commands[0].host_line_runs_own, Some(true));
}

/// A user-role row of local command output names the command that printed
/// it, and tool results say whether a plugin screened them or the input
/// changed.
#[test]
fn user_local_command_run_and_tool_result_meta_marks() {
    let user = user(json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": [
                {"type": "tool_result", "tool_use_id": "toolu_1", "content": "edited"}
            ]
        },
        "parent_tool_use_id": null,
        "local_command_run": {"command": "model", "args": "opus"},
        "tool_result_meta": [
            {"id": "toolu_1", "screened_by_plugin": true, "input_changed": true}
        ],
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    }));
    let run = user.local_command_run.as_ref().expect("local_command_run");
    assert_eq!(run.command, "model");
    assert_eq!(run.args, "opus");
    assert_eq!(run.plugin, None);
    let meta = &user.tool_result_meta.as_ref().unwrap()[0];
    assert_eq!(meta.screened_by_plugin, Some(true));
    assert_eq!(meta.input_changed, Some(true));
}

/// Upstream declares `screened_by_plugin` with `.catch(true)` and
/// `input_changed` with `.catch(undefined)`.
#[test]
fn tool_result_meta_malformed_marks_follow_upstream_catch() {
    let frame = json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": [{"type": "tool_result", "tool_use_id": "toolu_1", "content": "x"}]
        },
        "parent_tool_use_id": null,
        "tool_result_meta": [
            {"id": "toolu_1", "screened_by_plugin": "yes", "input_changed": 1}
        ],
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    });
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    let meta = &user.tool_result_meta.unwrap()[0];
    assert_eq!(meta.screened_by_plugin, Some(true));
    assert_eq!(meta.input_changed, None);
}

fn api_error_frame(
    error: &str,
    api_error: Option<&str>,
    params: serde_json::Value,
) -> serde_json::Value {
    let mut frame = json!({
        "type": "assistant",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "<synthetic>",
            "content": [{"type": "text", "text": "API Error"}],
            "stop_reason": null,
            "usage": {
                "input_tokens": 0,
                "output_tokens": 0,
                "cache_creation_input_tokens": 0,
                "cache_read_input_tokens": 0
            }
        },
        "session_id": "s1",
        "uuid": "u1",
        "parent_tool_use_id": null,
        "is_api_error_message": true,
        "error": error,
        "api_error_params": params,
        "written_at": WRITTEN_AT
    });
    if let Some(api_error) = api_error {
        frame["api_error"] = json!(api_error);
    }
    frame
}

/// `unexpected_response` says what kind of body came back, and
/// `stored_login_refused` which refusal it was.
#[test]
fn assistant_api_error_body_kind_and_refusal() {
    let frame = api_error_frame(
        "unknown",
        Some("unexpected_response"),
        json!({"body_kind": "html"}),
    );
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(msg.api_error.as_deref(), Some("unexpected_response"));
    assert_eq!(msg.written_at.as_deref(), Some(WRITTEN_AT));
    assert_eq!(
        msg.api_error_params.unwrap().body_kind,
        Some(ApiErrorBodyKind::Html)
    );

    let frame = api_error_frame(
        "authentication_failed",
        Some("stored_login_refused"),
        json!({"refusal": "session_owner_profile"}),
    );
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(
        msg.api_error_params.unwrap().refusal,
        Some(ApiErrorRefusal::SessionOwnerProfile)
    );

    for wire in [
        "empty",
        "event-stream",
        "html",
        "xml",
        "json-text",
        "not-json",
        "json-not-message",
        "other-text",
        "other",
        "binary",
    ] {
        let parsed: ApiErrorBodyKind = serde_json::from_value(json!(wire)).unwrap();
        assert_eq!(parsed.as_str(), wire);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), json!(wire));
    }
}

/// A 401 to the main thread carries the launcher helper's text; the new
/// params are `.catch(undefined)`, so malformed values read as absent.
#[test]
fn assistant_launcher_helper_and_malformed_params() {
    let frame = api_error_frame(
        "authentication_failed",
        None,
        json!({"launcher_helper": "Your launcher's credential helper failed."}),
    );
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(
        msg.api_error_params.unwrap().launcher_helper.as_deref(),
        Some("Your launcher's credential helper failed.")
    );

    let frame = api_error_frame(
        "unknown",
        Some("unexpected_response"),
        json!({"launcher_helper": 3, "refusal": false, "body_kind": ["html"]}),
    );
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    let params = msg.api_error_params.unwrap();
    assert_eq!(params.launcher_helper, None);
    assert_eq!(params.refusal, None);
    assert_eq!(params.body_kind, None);
}
