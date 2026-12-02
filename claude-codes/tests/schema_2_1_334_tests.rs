//! Coverage for the CLI 2.1.334 stream-json drift.
//!
//! 2.1.333 → 2.1.334 added `names_plan_file` on assistant frames, `form` on
//! `local_command_run`, `shell_line_end` and the `disabled` kind on
//! `local_command_outcome`, the `plan_limit_line` / `stream_cut_line`
//! api_error parameters, `idle` on `command_lifecycle`,
//! `summary_ends_in_waiting_note` / `duration_ms` on `task_notification`,
//! `resultEndsInWaitingNote` / `wakeup_source` / `wakeup_prompt` on user
//! frames, `refused_by` / `file_refusal` / `input_invalid` / `uploaded_files`
//! on `tool_result_meta` entries, the `allow_rule` / `check_failed` /
//! `removal_refused` remedies with their `tool` / `check_failure` /
//! `removal_risk` / `long_sleep` / `sign_in` parameters,
//! `menuDescription` / `descriptionEnding` on command rows, and three
//! startup-failure reasons.
//!
//! Each frame below carries the new fields and is asserted **fully wrapped** —
//! the typed model captures every wire field with nothing left in an untyped
//! escape hatch.

use claude_codes::{
    assert_fully_wrapped, ClaudeOutput, CommandWakeupSource, FileRefusalReason, KnownSystemEvent,
    LocalCommandForm, LocalCommandOutcomeKind, PermissionDeniedReasonCode, PlanFileLocation,
    RemedyCheckFailure, RemedyRemovalRisk, RemedySignIn, ShellLineEnd, StartupFailureReason,
    ToolRefusedBy, ToolResultRemedyKind,
};
use serde_json::json;

fn system(frame: serde_json::Value) -> claude_codes::SystemMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    sys
}

fn user_frame(extra: serde_json::Value) -> serde_json::Value {
    let mut frame = json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": [
                {"type": "tool_result", "tool_use_id": "toolu_1", "content": "refused"}
            ]
        },
        "parent_tool_use_id": null,
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    });
    for (k, v) in extra.as_object().unwrap() {
        frame[k] = v.clone();
    }
    frame
}

fn user(frame: serde_json::Value) -> claude_codes::io::UserMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    user
}

fn assistant_frame(extra: serde_json::Value) -> serde_json::Value {
    let mut frame = json!({
        "type": "assistant",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "<synthetic>",
            "content": [{"type": "text", "text": "done"}],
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
        "parent_tool_use_id": null
    });
    for (k, v) in extra.as_object().unwrap() {
        frame[k] = v.clone();
    }
    frame
}

fn assistant(frame: serde_json::Value) -> claude_codes::io::AssistantMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    msg
}

fn assert_open_enum<T>(wires: &[&str], as_str: fn(&T) -> &str)
where
    T: serde::de::DeserializeOwned + serde::Serialize,
{
    for wire in wires {
        let parsed: T = serde_json::from_value(json!(wire)).unwrap();
        assert_eq!(as_str(&parsed), *wire);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), json!(wire));
    }
}

/// A Write of the plan file is marked with where the file is kept.
#[test]
fn assistant_names_plan_file() {
    let msg = assistant(assistant_frame(json!({"names_plan_file": "in_project"})));
    assert_eq!(msg.names_plan_file, Some(PlanFileLocation::InProject));

    let frame = assistant_frame(json!({"names_plan_file": 7}));
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(msg.names_plan_file, None);

    assert_open_enum::<PlanFileLocation>(
        &["in_default_directory", "in_project", "elsewhere"],
        PlanFileLocation::as_str,
    );
}

/// The local-command twin says what form its text takes, and a failed run
/// how its shell line ended.
#[test]
fn assistant_local_command_form_and_shell_line_end() {
    let msg = assistant(assistant_frame(json!({
        "local_command_run": {"command": "cost", "args": "", "form": "columns"},
        "local_command_outcome": {"kind": "failed", "shell_line_end": "refused"}
    })));
    let run = msg.local_command_run.unwrap();
    assert_eq!(run.form, Some(LocalCommandForm::Columns));
    let outcome = msg.local_command_outcome.unwrap();
    assert_eq!(outcome.kind, LocalCommandOutcomeKind::Failed);
    assert_eq!(outcome.shell_line_end, Some(ShellLineEnd::Refused));

    let msg = assistant(assistant_frame(json!({
        "local_command_outcome": {"kind": "disabled"}
    })));
    assert_eq!(
        msg.local_command_outcome.unwrap().kind,
        LocalCommandOutcomeKind::Disabled
    );

    let frame = assistant_frame(json!({
        "local_command_run": {"command": "cost", "args": "", "form": false},
        "local_command_outcome": {"kind": "failed", "shell_line_end": 1}
    }));
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(msg.local_command_run.unwrap().form, None);
    assert_eq!(msg.local_command_outcome.unwrap().shell_line_end, None);

    assert_open_enum::<LocalCommandForm>(
        &["note", "note_and_more", "columns", "table"],
        LocalCommandForm::as_str,
    );
    assert_open_enum::<ShellLineEnd>(
        &["failed", "refused", "interrupted", "killed"],
        ShellLineEnd::as_str,
    );
}

/// The new api_error kinds pass through, and the two new text lines are
/// typed and `.catch(undefined)`.
#[test]
fn assistant_plan_limit_and_stream_cut_lines() {
    let msg = assistant(assistant_frame(json!({
        "is_api_error_message": true,
        "error": "rate_limit",
        "api_error": "usage_limit_reached",
        "api_error_params": {"plan_limit_line": "You've hit your limit · resets 5pm"}
    })));
    assert_eq!(
        msg.api_error_params.unwrap().plan_limit_line.as_deref(),
        Some("You've hit your limit · resets 5pm")
    );

    let msg = assistant(assistant_frame(json!({
        "is_api_error_message": true,
        "error": "server_error",
        "api_error_params": {"stream_cut_line": "Connection lost mid-response."}
    })));
    assert_eq!(
        msg.api_error_params.unwrap().stream_cut_line.as_deref(),
        Some("Connection lost mid-response.")
    );

    for kind in [
        "prompt_too_long",
        "request_too_large",
        "no_credential",
        "token_revoked",
    ] {
        let msg = assistant(assistant_frame(json!({
            "is_api_error_message": true,
            "error": "invalid_request",
            "api_error": kind
        })));
        assert_eq!(msg.api_error.as_deref(), Some(kind));
    }

    let frame = assistant_frame(json!({
        "api_error_params": {"plan_limit_line": 1, "stream_cut_line": {}}
    }));
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    let params = msg.api_error_params.unwrap();
    assert_eq!(params.plan_limit_line, None);
    assert_eq!(params.stream_cut_line, None);
}

/// A cancel that leaves the session idle says no result is owed.
#[test]
fn command_lifecycle_idle() {
    let frame = json!({
        "type": "command_lifecycle",
        "command_uuid": "c1",
        "state": "cancelled",
        "idle": true,
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::CommandLifecycle(m) = serde_json::from_value(frame).unwrap() else {
        panic!("expected CommandLifecycle");
    };
    assert_eq!(m.idle, Some(true));
}

/// A shell task's notification says how long it ran, and a subagent's
/// summary can end in the waiting note.
#[test]
fn task_notification_waiting_note_and_duration() {
    let sys = system(json!({
        "type": "system",
        "subtype": "task_notification",
        "task_id": "t1",
        "status": "completed",
        "output_file": "",
        "summary": "Ran the build\n(still waiting on its own background work)",
        "summary_ends_in_waiting_note": true,
        "duration_ms": 41250,
        "uuid": "u1",
        "session_id": "s1"
    }));
    let note = sys.as_task_notification().expect("task_notification");
    assert_eq!(note.summary_ends_in_waiting_note, Some(true));
    assert_eq!(note.duration_ms, Some(41250));
}

/// Scheduler echoes say which scheduler fired, and a subagent's notice can
/// end in the waiting note.
#[test]
fn user_wakeup_echo_and_waiting_note() {
    let user = user(user_frame(json!({
        "message": {"role": "user", "content": []},
        "isReplay": true,
        "wakeup_source": "schedule_wakeup",
        "wakeup_prompt": {"text": "check the deploy"},
        "resultEndsInWaitingNote": true
    })));
    assert_eq!(
        user.wakeup_source,
        Some(CommandWakeupSource::ScheduleWakeup)
    );
    assert_eq!(
        user.wakeup_prompt.as_ref().unwrap().text.as_deref(),
        Some("check the deploy")
    );
    assert_eq!(user.result_ends_in_waiting_note, Some(true));

    let reserialized = serde_json::to_value(&user).unwrap();
    assert_eq!(reserialized["resultEndsInWaitingNote"], json!(true));
    assert_eq!(reserialized["wakeup_source"], json!("schedule_wakeup"));
}

/// Tool results say what refused the call, why a file tool refused, that
/// the input was invalid, and which files were uploaded.
#[test]
fn tool_result_meta_refusals_and_uploads() {
    let user = user(user_frame(json!({
        "tool_result_meta": [
            {
                "id": "toolu_1",
                "refused_by": "auto_mode",
                "file_refusal": {"reason": "text_repeated", "matches": 3},
                "input_invalid": true,
                "uploaded_files": ["file_1", "file_2"]
            },
            {
                "id": "toolu_2",
                "file_refusal": {"reason": "file_not_found", "suggestion": "src/main.rs"}
            },
            {
                "id": "toolu_3",
                "file_refusal": {"reason": "too_large", "bytes": 1048576}
            }
        ]
    })));
    let meta = user.tool_result_meta.unwrap();
    assert_eq!(meta[0].refused_by, Some(ToolRefusedBy::AutoMode));
    let refusal = meta[0].file_refusal.as_ref().unwrap();
    assert_eq!(refusal.reason, FileRefusalReason::TextRepeated);
    assert_eq!(refusal.matches, Some(3));
    assert_eq!(meta[0].input_invalid, Some(true));
    assert_eq!(
        meta[0].uploaded_files.as_deref(),
        Some(&["file_1".to_string(), "file_2".to_string()][..])
    );
    let refusal = meta[1].file_refusal.as_ref().unwrap();
    assert_eq!(refusal.reason, FileRefusalReason::FileNotFound);
    assert_eq!(refusal.suggestion.as_deref(), Some("src/main.rs"));
    assert_eq!(meta[2].file_refusal.as_ref().unwrap().bytes, Some(1048576));

    assert_open_enum::<ToolRefusedBy>(
        &["rule", "hook", "auto_mode", "sandbox"],
        ToolRefusedBy::as_str,
    );
    assert_open_enum::<FileRefusalReason>(
        &[
            "changed_since_read",
            "not_read",
            "text_not_found",
            "text_repeated",
            "no_change",
            "file_not_found",
            "folder_not_found",
            "path_not_found",
            "too_large",
            "part_too_large",
            "is_folder",
            "binary",
        ],
        FileRefusalReason::as_str,
    );
}

/// The four new `tool_result_meta` members are `.catch(undefined)`.
#[test]
fn tool_result_meta_malformed_refusals_read_as_absent() {
    let frame = user_frame(json!({
        "tool_result_meta": [{
            "id": "toolu_1",
            "refused_by": 3,
            "file_refusal": {"matches": 2},
            "input_invalid": "yes",
            "uploaded_files": "file_1"
        }]
    }));
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    let meta = &user.tool_result_meta.unwrap()[0];
    assert_eq!(meta.refused_by, None);
    assert_eq!(meta.file_refusal, None);
    assert_eq!(meta.input_invalid, None);
    assert_eq!(meta.uploaded_files, None);
}

/// The three new remedy kinds and their parameters, plus `sign_in` and
/// `long_sleep` on older kinds.
#[test]
fn tool_result_remedy_new_kinds() {
    let user = user(user_frame(json!({
        "tool_result_meta": [
            {"id": "toolu_1", "remedy": {"kind": "allow_rule", "tool": "Bash"}},
            {"id": "toolu_2", "remedy": {"kind": "check_failed", "check_failure": "overloaded"}},
            {"id": "toolu_3", "remedy": {"kind": "removal_refused", "removal_risk": "variable_target"}},
            {"id": "toolu_4", "remedy": {"kind": "mcp_needs_auth", "servers": ["github"], "sign_in": "only"}},
            {"id": "toolu_5", "remedy": {"kind": "advice_to_claude", "long_sleep": true}}
        ]
    })));
    let meta = user.tool_result_meta.unwrap();
    let remedy = |i: usize| meta[i].remedy.clone().unwrap();

    assert_eq!(remedy(0).kind, ToolResultRemedyKind::AllowRule);
    assert_eq!(remedy(0).tool.as_deref(), Some("Bash"));
    assert_eq!(remedy(1).kind, ToolResultRemedyKind::CheckFailed);
    assert_eq!(
        remedy(1).check_failure,
        Some(RemedyCheckFailure::Overloaded)
    );
    assert_eq!(remedy(2).kind, ToolResultRemedyKind::RemovalRefused);
    assert_eq!(
        remedy(2).removal_risk,
        Some(RemedyRemovalRisk::VariableTarget)
    );
    assert_eq!(remedy(3).sign_in, Some(RemedySignIn::Only));
    assert_eq!(remedy(4).long_sleep, Some(true));

    let frame = user_frame(json!({
        "tool_result_meta": [{"id": "toolu_1", "remedy": {
            "kind": "check_failed",
            "check_failure": 5,
            "removal_risk": [],
            "sign_in": null
        }}]
    }));
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    let remedy = user.tool_result_meta.unwrap()[0].remedy.clone().unwrap();
    assert_eq!(remedy.check_failure, None);
    assert_eq!(remedy.removal_risk, None);
    assert_eq!(remedy.sign_in, None);

    assert_open_enum::<ToolResultRemedyKind>(
        &["allow_rule", "check_failed", "removal_refused"],
        ToolResultRemedyKind::as_str,
    );
    assert_open_enum::<RemedySignIn>(&["only", "and_more", "never"], RemedySignIn::as_str);
    assert_open_enum::<RemedyCheckFailure>(
        &[
            "timed_out",
            "rate_limited",
            "overloaded",
            "server_error",
            "connection_failed",
            "response_ended",
            "other",
            "quota",
        ],
        RemedyCheckFailure::as_str,
    );
    assert_open_enum::<RemedyRemovalRisk>(
        &[
            "top_folder",
            "working_folder",
            "variable_target",
            "command_output",
            "unknown_target",
            "unread_command",
            "glob",
        ],
        RemedyRemovalRisk::as_str,
    );
}

/// Command rows carry the terminal's menu text and the source suffix.
#[test]
fn commands_changed_menu_description_and_ending() {
    let sys = system(json!({
        "type": "system",
        "subtype": "commands_changed",
        "commands": [{
            "name": "review",
            "description": "Review the diff (project)",
            "argumentHint": "",
            "menuDescription": "Review changes (project)",
            "descriptionEnding": " (project)"
        }],
        "uuid": "u1",
        "session_id": "s1"
    }));
    let Some(KnownSystemEvent::CommandsChanged(changed)) = sys.as_known_system_event() else {
        panic!("expected CommandsChanged");
    };
    let row = &changed.commands[0];
    assert_eq!(
        row.menu_description.as_deref(),
        Some("Review changes (project)")
    );
    assert_eq!(row.description_ending.as_deref(), Some(" (project)"));
}

/// Three new startup refusals, and the decision-reason codes the type lists.
#[test]
fn new_startup_failure_reasons_and_reason_codes() {
    assert_open_enum::<StartupFailureReason>(
        &[
            "resume_target_not_found",
            "consumer_terms_review_in_terminal",
            "consumer_terms_accept_on_web",
        ],
        StartupFailureReason::as_str,
    );
    assert_eq!(
        StartupFailureReason::from("resume_target_not_found"),
        StartupFailureReason::ResumeTargetNotFound
    );
    assert_eq!(
        StartupFailureReason::from("consumer_terms_accept_on_web"),
        StartupFailureReason::ConsumerTermsAcceptOnWeb
    );

    assert_eq!(
        PermissionDeniedReasonCode::from("call_got_no_result"),
        PermissionDeniedReasonCode::CallGotNoResult
    );
    assert_eq!(
        PermissionDeniedReasonCode::from("workflow_first_run"),
        PermissionDeniedReasonCode::WorkflowFirstRun
    );
    assert_open_enum::<PermissionDeniedReasonCode>(
        &["call_got_no_result", "workflow_first_run"],
        PermissionDeniedReasonCode::as_str,
    );
}
