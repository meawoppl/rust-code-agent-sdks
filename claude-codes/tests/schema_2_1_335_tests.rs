//! Coverage for the CLI 2.1.335 stream-json drift.
//!
//! 2.1.334 → 2.1.335 added `model_invocable_skills` on `system/init`,
//! `bash_edit_diff` on user frames, and the `largest_part` api_error
//! parameter for `autocompact_thrashing`.
//!
//! Each frame below carries the new fields and is asserted **fully wrapped** —
//! the typed model captures every wire field with nothing left in an untyped
//! escape hatch.

use claude_codes::{assert_fully_wrapped, ClaudeOutput};
use serde_json::json;

fn system(frame: serde_json::Value) -> claude_codes::SystemMessage {
    assert_fully_wrapped(&frame);
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected System");
    };
    sys
}

fn assistant(extra: serde_json::Value) -> claude_codes::io::AssistantMessage {
    let mut frame = json!({
        "type": "assistant",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "<synthetic>",
            "content": [{"type": "text", "text": "Context keeps refilling."}],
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
    assert_fully_wrapped(&frame);
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    msg
}

/// Remote workers list the skills Claude may start; an empty list is a
/// claim of none, absence is no claim.
#[test]
fn init_carries_model_invocable_skills() {
    let sys = system(json!({
        "type": "system",
        "subtype": "init",
        "model": "claude-opus-5-5",
        "model_invocable_skills": ["review", "security-review"],
        "uuid": "u1",
        "session_id": "s1"
    }));
    let init = sys.as_init().expect("typed init");
    assert_eq!(
        init.model_invocable_skills.as_deref(),
        Some(&["review".to_string(), "security-review".to_string()][..])
    );

    let sys = system(json!({
        "type": "system",
        "subtype": "init",
        "model_invocable_skills": [],
        "uuid": "u1",
        "session_id": "s1"
    }));
    assert_eq!(
        sys.as_init().unwrap().model_invocable_skills,
        Some(Vec::new())
    );

    let sys = system(json!({
        "type": "system",
        "subtype": "init",
        "uuid": "u1",
        "session_id": "s1"
    }));
    assert_eq!(sys.as_init().unwrap().model_invocable_skills, None);
}

/// A failed Bash command's file changes ride on its tool_result message.
#[test]
fn user_carries_bash_edit_diff() {
    let diff = json!({
        "screened": false,
        "files": [{"path": "src/lib.rs", "hunks": [{"lines": ["-a", "+b"]}]}]
    });
    let frame = json!({
        "type": "user",
        "message": {
            "role": "user",
            "content": [
                {"type": "tool_result", "tool_use_id": "toolu_1", "content": "exit 1", "is_error": true}
            ]
        },
        "parent_tool_use_id": null,
        "bash_edit_diff": diff,
        "uuid": "6f1c2e8a-3b4d-4e5f-8a9b-0c1d2e3f4a5b",
        "session_id": "7a2b3c4d-5e6f-4a8b-9c0d-1e2f3a4b5c6d"
    });
    assert_fully_wrapped(&frame);
    let ClaudeOutput::User(user) = serde_json::from_value(frame).unwrap() else {
        panic!("expected User");
    };
    assert_eq!(user.bash_edit_diff, Some(diff));
}

/// `autocompact_thrashing` names the largest part of the context; a
/// malformed value reads as absent.
#[test]
fn assistant_autocompact_thrashing_largest_part() {
    let msg = assistant(json!({
        "is_api_error_message": true,
        "error": "invalid_request",
        "api_error": "autocompact_thrashing",
        "api_error_params": {"largest_part": "The largest part is CLAUDE.md (48k tokens)."}
    }));
    assert_eq!(
        msg.api_error_params.unwrap().largest_part.as_deref(),
        Some("The largest part is CLAUDE.md (48k tokens).")
    );

    let frame = json!({
        "type": "assistant",
        "message": {
            "id": "msg_1",
            "type": "message",
            "role": "assistant",
            "model": "<synthetic>",
            "content": [{"type": "text", "text": "x"}],
            "stop_reason": null,
            "usage": {"input_tokens": 0, "output_tokens": 0}
        },
        "session_id": "s1",
        "uuid": "u1",
        "parent_tool_use_id": null,
        "api_error_params": {"largest_part": 7}
    });
    let ClaudeOutput::Assistant(msg) = serde_json::from_value(frame).unwrap() else {
        panic!("expected Assistant");
    };
    assert_eq!(msg.api_error_params.unwrap().largest_part, None);
}
