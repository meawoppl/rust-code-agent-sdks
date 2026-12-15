//! Coverage for the CLI 2.1.347 stream-json drift.
//!
//! 2.1.346 → 2.1.347 added one optional field, `rate_limit_info.usageScopes`,
//! read from the `anthropic-ratelimit-unified-usage-scopes` header. It was
//! caught by the live wrapping audit (the build is Bun AOT, so the schema
//! drift check cannot run).
//!
//! The frames below are asserted **fully wrapped**: the typed model captures
//! every wire field with nothing left in an untyped escape hatch.

use claude_codes::{assert_fully_wrapped, ClaudeOutput};
use serde_json::json;

/// The live frame from the 2.1.347 audit: no claimed scope, one other.
#[test]
fn rate_limit_event_carries_usage_scopes_others() {
    let frame = json!({
        "type": "rate_limit_event",
        "session_id": "s1",
        "uuid": "u1",
        "written_at": "2026-12-15T15:24:12.529Z",
        "rate_limit_info": {
            "status": "allowed",
            "resetsAt": 1797944400u64,
            "rateLimitType": "seven_day",
            "isUsingOverage": false,
            "overageStatus": "rejected",
            "overageDisabledReason": "org_level_disabled",
            "unifiedWindows": {
                "seven_day": {"resetsAt": 1797944400u64, "status": "allowed", "utilization": 0.01}
            },
            "usageScopes": {
                "others": {
                    "264d05e766ec": {"at_limit": false, "resets_at": 1797944400u64, "utilization": 0}
                }
            }
        }
    });
    assert_fully_wrapped(&frame);

    let ClaudeOutput::RateLimitEvent(evt) = serde_json::from_value(frame).unwrap() else {
        panic!("expected rate_limit_event");
    };
    let scopes = evt.rate_limit_info.usage_scopes.unwrap();
    assert!(scopes.claimed.is_none());
    let other = &scopes.others["264d05e766ec"];
    assert!(!other.at_limit);
    assert_eq!(other.resets_at, 1797944400);
    assert_eq!(other.utilization, 0.0);
}

/// A claimed scope carries its identifier next to the usage fields.
#[test]
fn rate_limit_event_carries_claimed_usage_scope() {
    let frame = json!({
        "type": "rate_limit_event",
        "session_id": "s1",
        "uuid": "u1",
        "rate_limit_info": {
            "status": "allowed",
            "usageScopes": {
                "claimed": {
                    "usage_scope": "abc123",
                    "at_limit": true,
                    "resets_at": 1797944400u64,
                    "utilization": 1.0
                },
                "others": {}
            }
        }
    });
    assert_fully_wrapped(&frame);

    let ClaudeOutput::RateLimitEvent(evt) = serde_json::from_value(frame).unwrap() else {
        panic!("expected rate_limit_event");
    };
    let claimed = evt.rate_limit_info.usage_scopes.unwrap().claimed.unwrap();
    assert_eq!(claimed.usage_scope.as_deref(), Some("abc123"));
    assert!(claimed.usage.at_limit);
}
