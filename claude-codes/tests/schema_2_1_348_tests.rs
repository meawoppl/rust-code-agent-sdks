//! Coverage for the CLI 2.1.348 stream-json drift.
//!
//! 2.1.347 → 2.1.348 added one optional field, `system/api_retry`
//! `usage_limit`, present while a retry waits for the account's usage limit
//! to reset. It comes from the public Agent SDK types (the build is Bun AOT,
//! so the schema drift check cannot run).
//!
//! The frames below are asserted **fully wrapped**: the typed model captures
//! every wire field with nothing left in an untyped escape hatch.

use claude_codes::{assert_fully_wrapped, ClaudeOutput, KnownSystemEvent};
use serde_json::json;

fn api_retry(frame: serde_json::Value) -> claude_codes::ApiRetryMessage {
    let ClaudeOutput::System(sys) = serde_json::from_value(frame).unwrap() else {
        panic!("expected system");
    };
    let Some(KnownSystemEvent::ApiRetry(retry)) = sys.as_known_system_event() else {
        panic!("expected ApiRetry event");
    };
    retry
}

/// A retry waiting on a named usage limit carries its type and reset time.
#[test]
fn api_retry_carries_usage_limit() {
    let frame = json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": 1,
        "max_retries": 10,
        "retry_delay_ms": 21600000u64,
        "error_status": 429,
        "error": "rate_limit",
        "usage_limit": {"rate_limit_type": "five_hour", "resets_at": 1797944400u64},
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);

    let limit = api_retry(frame).usage_limit.expect("usage_limit present");
    assert_eq!(limit.rate_limit_type.as_deref(), Some("five_hour"));
    assert_eq!(limit.resets_at, 1797944400);
}

/// `rate_limit_type` is absent when the API didn't name a limit.
#[test]
fn api_retry_usage_limit_without_type() {
    let frame = json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": 1,
        "max_retries": 10,
        "retry_delay_ms": 60000,
        "error_status": 429,
        "error": "rate_limit",
        "usage_limit": {"resets_at": 1797944400u64},
        "uuid": "u1",
        "session_id": "s1"
    });
    assert_fully_wrapped(&frame);

    let retry = api_retry(frame);
    let limit = retry.usage_limit.as_ref().expect("usage_limit present");
    assert!(limit.rate_limit_type.is_none());
    let out = serde_json::to_string(&retry).unwrap();
    assert!(!out.contains("rate_limit_type"));
}

/// An ordinary retry has no `usage_limit` and does not serialize one.
#[test]
fn api_retry_without_usage_limit() {
    let retry = api_retry(json!({
        "type": "system",
        "subtype": "api_retry",
        "attempt": 2,
        "max_retries": 10,
        "retry_delay_ms": 2000,
        "error_status": 529,
        "error": "overloaded",
        "uuid": "u2",
        "session_id": "s1"
    }));
    assert!(retry.usage_limit.is_none());
    assert!(!serde_json::to_string(&retry)
        .unwrap()
        .contains("usage_limit"));
}
