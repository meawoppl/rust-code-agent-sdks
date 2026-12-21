use codex_codes::io::items::{
    CommandExecutionStatus, FileChangeItem, PatchApplyStatus, PatchChangeKind, ThreadItem,
};
use codex_codes::protocol::{
    ConfigReadResponse, FeedbackSaveParams, FeedbackSaveResponse, FeedbackUploadResponse,
    FunctionCallOutputKind, GatewayOAuthChangedNotification, GatewayOAuthLoginParams,
    GatewayOAuthLoginResponse, GatewayOAuthReadParams, GatewayOAuthReadResponse,
    GetAccountRateLimitsParams, GetAccountRateLimitsResponse, McpServerStatus, ModelListParams,
    Thread, ThreadItemPayload, ThreadListParams, TurnToolOutput,
};
use codex_codes::{
    JsonRpcMessage, JsonRpcNotification, McpServerElicitationRequestParams, Notification,
    ParseError, ThreadEvent, ThreadItemsListResponse, ThreadRevertResponse,
    ThreadTurnsListResponse, TurnSteerResponse,
};

/// config/read round-trips snake_case wire fields and keeps unknown Config/AnalyticsConfig properties in the flatten maps.
#[test]
fn config_read_preserves_additional_properties() {
    let original = serde_json::json!({
        "config": {
            "analytics": {
                "enabled": true,
                "unknownAnalyticsSetting": "kept"
            },
            "sandbox_workspace_write": {
                "network_access": true,
                "writable_roots": ["/tmp/cache"]
            },
            "model_providers": {
                "local": {
                    "base_url": "http://localhost:11434/v1"
                }
            }
        },
        "origins": {}
    });

    let response: ConfigReadResponse =
        serde_json::from_value(original.clone()).expect("deserialize config/read response");

    assert_eq!(
        response.config.additional.get("model_providers"),
        original["config"].get("model_providers")
    );
    assert_eq!(
        response
            .config
            .analytics
            .as_ref()
            .and_then(|analytics| analytics.additional.get("unknownAnalyticsSetting")),
        Some(&serde_json::json!("kept"))
    );
    assert_eq!(
        response
            .config
            .sandbox_workspace_write
            .as_ref()
            .and_then(|sandbox| sandbox.writable_roots.as_deref()),
        Some(["/tmp/cache".to_string()].as_slice())
    );
    assert_eq!(
        serde_json::to_value(response).expect("serialize config/read response"),
        original
    );
}

/// GetAccountRateLimitsResponse decodes accountId and the backend-owned rateLimitUpsell banner, round-tripping both.
#[test]
fn account_rate_limits_include_account_and_upsell() {
    let original = serde_json::json!({
        "accountId": "workspace-123",
        "rateLimits": {},
        "rateLimitUpsell": {
            "message": "Upgrade for more usage"
        }
    });

    let response: GetAccountRateLimitsResponse =
        serde_json::from_value(original.clone()).expect("deserialize rate limits response");

    assert_eq!(response.account_id.as_deref(), Some("workspace-123"));
    assert_eq!(
        response.rate_limit_upsell.as_ref(),
        original.get("rateLimitUpsell")
    );
    assert_eq!(
        serde_json::to_value(response).expect("serialize rate limits response"),
        original
    );
}

/// GetAccountRateLimitsParams omits false capability flags (default is `{}`) and writes set ones in camelCase.
#[test]
fn account_rate_limits_params_omit_false_capabilities() {
    assert_eq!(
        serde_json::to_value(GetAccountRateLimitsParams::default()).unwrap(),
        serde_json::json!({})
    );

    let params = GetAccountRateLimitsParams {
        thread_id: None,
        supports_luna_reserve: true,
        exclude_reset_credit_details: true,
    };
    let wire = serde_json::to_value(&params).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({
            "supportsLunaReserve": true,
            "excludeResetCreditDetails": true
        })
    );
    let back: GetAccountRateLimitsParams = serde_json::from_value(wire).unwrap();
    assert_eq!(back, params);
}

/// Provider-scoped gatewayOAuth read/login and model/list params write `modelProvider` only when set.
#[test]
fn provider_scoped_params_write_model_provider() {
    let provider = || Some("gateway".to_string());
    let expected = serde_json::json!({ "modelProvider": "gateway" });

    assert_eq!(
        serde_json::to_value(GatewayOAuthReadParams::default()).unwrap(),
        serde_json::json!({})
    );
    let read = GatewayOAuthReadParams {
        model_provider: provider(),
    };
    assert_eq!(serde_json::to_value(&read).unwrap(), expected);

    let login = GatewayOAuthLoginParams {
        model_provider: provider(),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&login).unwrap(), expected);
    let back: GatewayOAuthLoginParams = serde_json::from_value(expected.clone()).unwrap();
    assert_eq!(back, login);

    let device = GatewayOAuthLoginParams {
        device_auth: true,
        ..login
    };
    assert_eq!(
        serde_json::to_value(&device).unwrap(),
        serde_json::json!({ "modelProvider": "gateway", "deviceAuth": true })
    );

    let list = ModelListParams {
        model_provider: provider(),
        ..Default::default()
    };
    assert_eq!(serde_json::to_value(&list).unwrap(), expected);
}

/// Model discovery reports Daybreak availability; missing or unrecognized
/// statuses fall back to `default` (openai/codex#62499).
#[test]
fn model_access_programs_daybreak_availability() {
    use codex_codes::protocol::{CyberAccessProgram, DaybreakAvailability, ModelAccessPrograms};

    let json = serde_json::json!({
        "cyber": ["daybreakBlue"],
        "daybreakAvailability": "enrollmentRequired"
    });
    let programs: ModelAccessPrograms = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(
        programs,
        ModelAccessPrograms {
            cyber: vec![CyberAccessProgram::DaybreakBlue],
            daybreak_availability: DaybreakAvailability::EnrollmentRequired,
        }
    );
    assert_eq!(serde_json::to_value(&programs).unwrap(), json);

    let legacy: ModelAccessPrograms =
        serde_json::from_value(serde_json::json!({ "cyber": [] })).unwrap();
    assert_eq!(legacy.daybreak_availability, DaybreakAvailability::Default);

    let unknown: DaybreakAvailability =
        serde_json::from_value(serde_json::json!("somethingNew")).unwrap();
    assert_eq!(unknown, DaybreakAvailability::Default);
}

/// `fs/getMetadata` reports file sizes; older servers omit `sizeBytes`
/// (openai/codex#62653).
#[test]
fn fs_get_metadata_size_bytes() {
    use codex_codes::protocol::FsGetMetadataResponse;

    let json = serde_json::json!({
        "createdAtMs": 123, "isDirectory": false, "isFile": true,
        "isSymlink": false, "modifiedAtMs": 456, "sizeBytes": 5
    });
    let meta: FsGetMetadataResponse = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(meta.size_bytes, Some(5));
    assert_eq!(serde_json::to_value(&meta).unwrap(), json);

    let legacy: FsGetMetadataResponse = serde_json::from_value(serde_json::json!({
        "createdAtMs": 123, "isDirectory": true, "isFile": false,
        "isSymlink": false, "modifiedAtMs": 456
    }))
    .unwrap();
    assert_eq!(legacy.size_bytes, None);
    let null: FsGetMetadataResponse = serde_json::from_value(serde_json::json!({
        "createdAtMs": 0, "isDirectory": true, "isFile": false,
        "isSymlink": false, "modifiedAtMs": 0, "sizeBytes": null
    }))
    .unwrap();
    assert_eq!(null.size_bytes, None);
}

/// Gateway OAuth device authorization: read advertises support, login returns a prompt,
/// and the changed notification echoes the prompt's `loginId`.
#[test]
fn gateway_oauth_device_auth_round_trips() {
    let read: GatewayOAuthReadResponse = serde_json::from_value(serde_json::json!({
        "providerId": "gw", "providerName": "Gateway", "required": true,
        "status": "notReady", "supportsDeviceAuth": true
    }))
    .unwrap();
    assert!(read.supports_device_auth);
    let legacy: GatewayOAuthReadResponse = serde_json::from_value(serde_json::json!({
        "providerId": "gw", "providerName": "Gateway", "required": false
    }))
    .unwrap();
    assert!(!legacy.supports_device_auth);

    let wire = serde_json::json!({
        "prompt": {"loginId": "l-1", "userCode": "ABCD-EFGH", "verificationUrl": "https://example.test/device"}
    });
    let login: GatewayOAuthLoginResponse = serde_json::from_value(wire.clone()).unwrap();
    let prompt = login.prompt.as_ref().unwrap();
    assert_eq!(prompt.user_code, "ABCD-EFGH");
    assert!(!format!("{prompt:?}").contains("ABCD-EFGH"));
    assert_eq!(serde_json::to_value(&login).unwrap(), wire);
    assert_eq!(
        serde_json::from_value::<GatewayOAuthLoginResponse>(serde_json::json!({})).unwrap(),
        GatewayOAuthLoginResponse::default()
    );

    let changed: GatewayOAuthChangedNotification = serde_json::from_value(serde_json::json!({
        "providerId": "gw", "status": "succeeded", "loginId": "l-1"
    }))
    .unwrap();
    assert_eq!(changed.login_id.as_deref(), Some("l-1"));
}

/// `--startup-oauth` login targets the config server and receives a browser
/// handoff with the target echoed back (openai/codex#62859).
#[test]
fn startup_gateway_oauth_target_round_trips() {
    use codex_codes::protocol::{
        GatewayOAuthStatus, GatewayOAuthTarget, StartupGatewayOAuthChangedNotification,
    };

    let login = GatewayOAuthLoginParams {
        target: Some(GatewayOAuthTarget::ConfigServer),
        ..Default::default()
    };
    let wire = serde_json::json!({ "target": { "kind": "configServer" } });
    assert_eq!(serde_json::to_value(&login).unwrap(), wire);
    let back: GatewayOAuthLoginParams = serde_json::from_value(wire).unwrap();
    assert_eq!(back, login);
    let null_target: GatewayOAuthLoginParams =
        serde_json::from_value(serde_json::json!({ "target": null })).unwrap();
    assert_eq!(null_target, GatewayOAuthLoginParams::default());

    let wire = serde_json::json!({
        "target": { "kind": "configServer" },
        "status": "started",
        "authUrl": "https://example.test/authorize?state=secret"
    });
    let handoff: StartupGatewayOAuthChangedNotification =
        serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(handoff.target, GatewayOAuthTarget::ConfigServer);
    assert_eq!(handoff.status, GatewayOAuthStatus::Started);
    assert!(!format!("{handoff:?}").contains("secret"));
    assert_eq!(serde_json::to_value(&handoff).unwrap(), wire);
}

/// Agent message items carry an optional `fileEnvironment` (openai/codex#68845).
#[test]
fn agent_message_file_environment_round_trip() {
    use codex_codes::protocol::{MessageFileEnvironment, ThreadItemPayload};

    let json = serde_json::json!({
        "type": "agentMessage",
        "id": "msg-1",
        "text": "see [lib](src/lib.rs)",
        "fileEnvironment": {
            "environmentId": "remote",
            "cwd": "/workspace/repo/src",
            "workspaceRoots": ["/workspace/repo"]
        }
    });
    let item: ThreadItemPayload = serde_json::from_value(json.clone()).unwrap();
    match &item {
        ThreadItemPayload::AgentMessage {
            file_environment, ..
        } => {
            let env: &MessageFileEnvironment = file_environment.as_ref().unwrap();
            assert_eq!(env.environment_id, "remote");
            assert!(env.cwd.is_some());
            assert_eq!(env.workspace_roots.len(), 1);
        }
        other => panic!("expected agentMessage, got {other:?}"),
    }
    assert_eq!(serde_json::to_value(&item).unwrap(), json);

    let roots_only = serde_json::json!({
        "environmentId": "local",
        "workspaceRoots": []
    });
    let env: MessageFileEnvironment = serde_json::from_value(roots_only.clone()).unwrap();
    assert!(env.cwd.is_none());
    assert_eq!(serde_json::to_value(&env).unwrap(), roots_only);

    let bare: ThreadItemPayload = serde_json::from_value(serde_json::json!({
        "type": "agentMessage", "id": "msg-2", "text": ""
    }))
    .unwrap();
    assert!(!serde_json::to_value(&bare)
        .unwrap()
        .as_object()
        .unwrap()
        .contains_key("fileEnvironment"));
}

/// Agent message items carry optional `moderation`; queued submissions carry optional `responsesapiClientMetadata`.
#[test]
fn agent_message_moderation_and_queued_metadata_round_trip() {
    use codex_codes::protocol::{AgentMessageModeration, QueuedSubmission, ThreadItemPayload};

    let json = serde_json::json!({
        "type": "agentMessage",
        "id": "msg-1",
        "text": "hi",
        "moderation": { "moderated": true }
    });
    let item: ThreadItemPayload = serde_json::from_value(json.clone()).unwrap();
    match &item {
        ThreadItemPayload::AgentMessage { moderation, .. } => {
            assert_eq!(
                *moderation,
                Some(AgentMessageModeration {
                    moderated: true,
                    display: None,
                    prompt_wellbeing_results: None,
                })
            );
        }
        other => panic!("expected agentMessage, got {other:?}"),
    }
    assert_eq!(serde_json::to_value(&item).unwrap(), json);

    let scored = serde_json::json!({
        "moderated": false,
        "promptWellbeingResults": [{
            "inputItemId": "item-1",
            "scores": { "distress": 0.125 },
            "labels": ["ok"]
        }]
    });
    let moderation: AgentMessageModeration = serde_json::from_value(scored.clone()).unwrap();
    let results = moderation.prompt_wellbeing_results.as_ref().unwrap();
    assert_eq!(results[0].input_item_id, "item-1");
    assert_eq!(results[0].scores["distress"].as_f64(), Some(0.125));
    assert_eq!(results[0].labels, vec!["ok".to_string()]);
    assert_eq!(serde_json::to_value(&moderation).unwrap(), scored);

    let bare: ThreadItemPayload = serde_json::from_value(serde_json::json!({
        "type": "agentMessage", "id": "msg-2", "text": ""
    }))
    .unwrap();
    assert!(!serde_json::to_value(&bare)
        .unwrap()
        .as_object()
        .unwrap()
        .contains_key("moderation"));

    let queued = serde_json::json!({
        "id": "q-1",
        "clientUserMessageId": "c-1",
        "input": [],
        "responsesapiClientMetadata": { "origin": "ide" }
    });
    let sub: QueuedSubmission = serde_json::from_value(queued.clone()).unwrap();
    assert_eq!(
        sub.responsesapi_client_metadata
            .as_ref()
            .and_then(|m| m.get("origin"))
            .map(String::as_str),
        Some("ide")
    );
    assert_eq!(serde_json::to_value(&sub).unwrap(), queued);

    let legacy: QueuedSubmission = serde_json::from_value(serde_json::json!({
        "id": "q-2", "clientUserMessageId": "c-2", "input": []
    }))
    .unwrap();
    assert_eq!(legacy.responsesapi_client_metadata, None);
}

/// Agent message moderation carries an optional `display` instruction tagged by `mode`.
#[test]
fn agent_message_moderation_display_round_trip() {
    use codex_codes::protocol::{
        AgentMessageDisplay, AgentMessageDisplayVersion, AgentMessageModeration, AnswerAnnotation,
        AnswerReplacement, BlockReason, HelplineSubject, TrustedContacts,
    };

    let cases = [
        (
            serde_json::json!({
                "mode": "show",
                "version": 1,
                "annotation": { "kind": "wellbeingHelpline", "subject": "prompt" },
                "trustedContacts": "check"
            }),
            AgentMessageDisplay::Show {
                version: AgentMessageDisplayVersion,
                annotation: Some(AnswerAnnotation::WellbeingHelpline {
                    subject: HelplineSubject::Prompt,
                }),
                trusted_contacts: TrustedContacts::Check,
            },
        ),
        (
            serde_json::json!({ "mode": "show", "version": 1, "trustedContacts": "skip" }),
            AgentMessageDisplay::Show {
                version: AgentMessageDisplayVersion,
                annotation: None,
                trusted_contacts: TrustedContacts::Skip,
            },
        ),
        (
            serde_json::json!({
                "mode": "hide",
                "version": 1,
                "replacement": { "kind": "wellbeingPromptHelpline" }
            }),
            AgentMessageDisplay::Hide {
                version: AgentMessageDisplayVersion,
                replacement: AnswerReplacement::WellbeingPromptHelpline {},
            },
        ),
        (
            serde_json::json!({
                "mode": "block",
                "version": 1,
                "reason": { "kind": "protection", "protectionType": "selfHarm" }
            }),
            AgentMessageDisplay::Block {
                version: AgentMessageDisplayVersion,
                reason: BlockReason::Protection {
                    protection_type: "selfHarm".into(),
                },
            },
        ),
        (
            serde_json::json!({
                "mode": "block",
                "version": 1,
                "reason": { "kind": "cyber", "trustedAccess": false }
            }),
            AgentMessageDisplay::Block {
                version: AgentMessageDisplayVersion,
                reason: BlockReason::Cyber {
                    trusted_access: Some(false),
                },
            },
        ),
    ];
    for (display, expected) in cases {
        let json = serde_json::json!({ "moderated": true, "display": display });
        let moderation: AgentMessageModeration = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(moderation.display, Some(expected));
        assert_eq!(serde_json::to_value(&moderation).unwrap(), json);
    }

    let unsupported = serde_json::json!({
        "mode": "show", "version": 2, "trustedContacts": "skip"
    });
    assert!(serde_json::from_value::<AgentMessageDisplay>(unsupported).is_err());
}

/// TurnToolOutput omits `retain` when false, defaults it when absent, and round-trips `retain: true`.
#[test]
fn turn_tool_output_retain_round_trips() {
    let output: TurnToolOutput =
        serde_json::from_value(serde_json::json!({"name": "lookup", "output": "ok"})).unwrap();
    assert!(!output.retain);
    assert_eq!(
        serde_json::to_value(&output).unwrap(),
        serde_json::json!({"name": "lookup", "output": "ok"})
    );

    let retained = TurnToolOutput {
        retain: true,
        ..output
    };
    let wire = serde_json::to_value(&retained).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({"name": "lookup", "output": "ok", "retain": true})
    );
    let back: TurnToolOutput = serde_json::from_value(wire).unwrap();
    assert_eq!(back, retained);

    let delegated = TurnToolOutput {
        kind: Some(FunctionCallOutputKind::Delegation),
        ..retained
    };
    let wire = serde_json::to_value(&delegated).unwrap();
    assert_eq!(wire["kind"], "delegation");
    let back: TurnToolOutput = serde_json::from_value(wire).unwrap();
    assert_eq!(back, delegated);
}

/// ThreadItemPayload::FunctionCallOutput decodes `isSteer` and `kind`, and omits both when unset.
#[test]
fn function_call_output_item_decodes_steer_and_kind() {
    let wire = serde_json::json!({
        "type": "functionCallOutput",
        "id": "item-1",
        "name": "spawn_agent",
        "output": "done",
        "isSteer": true,
        "kind": "automation"
    });
    let item: ThreadItemPayload = serde_json::from_value(wire.clone()).unwrap();
    match &item {
        ThreadItemPayload::FunctionCallOutput { is_steer, kind, .. } => {
            assert!(is_steer);
            assert_eq!(*kind, Some(FunctionCallOutputKind::Automation));
        }
        other => panic!("unexpected item: {other:?}"),
    }
    assert_eq!(serde_json::to_value(&item).unwrap(), wire);

    let legacy = serde_json::json!({
        "type": "functionCallOutput",
        "id": "item-2",
        "name": "lookup",
        "output": "ok"
    });
    let item: ThreadItemPayload = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(serde_json::to_value(&item).unwrap(), legacy);
}

/// GetAccountRateLimitsResponse decodes ordinaryUsageAllowed and RateLimitSnapshot.normalModelSlug, round-tripping both.
#[test]
fn account_rate_limits_decode_usage_permission_and_model_slug() {
    let original = serde_json::json!({
        "ordinaryUsageAllowed": false,
        "rateLimits": {
            "limitId": "codex",
            "normalModelSlug": "gpt-5-codex"
        }
    });

    let response: GetAccountRateLimitsResponse = serde_json::from_value(original.clone()).unwrap();
    assert_eq!(response.ordinary_usage_allowed, Some(false));
    assert_eq!(
        serde_json::to_value(&response).unwrap()["rateLimits"]["normalModelSlug"],
        "gpt-5-codex"
    );
    assert_eq!(serde_json::to_value(response).unwrap(), original);
}

/// Thread.originator and ThreadListParams.originators round-trip and stay absent when unset.
#[test]
fn thread_originator_fields_round_trip() {
    let thread: Thread = serde_json::from_value(serde_json::json!({
        "id": "thr-1",
        "originator": "codex_cli_rs"
    }))
    .unwrap();
    assert_eq!(thread.originator.as_deref(), Some("codex_cli_rs"));

    let bare: Thread = serde_json::from_value(serde_json::json!({"id": "thr-2"})).unwrap();
    assert!(serde_json::to_value(bare)
        .unwrap()
        .get("originator")
        .is_none());

    let params = ThreadListParams {
        originators: Some(vec!["codex_vscode".to_string()]),
        ..ThreadListParams::default()
    };
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        serde_json::json!({"originators": ["codex_vscode"]})
    );

    let params = ThreadListParams {
        excluded_thread_ids: Some(vec!["thr_1".to_string()]),
        ..ThreadListParams::default()
    };
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        serde_json::json!({"excludedThreadIds": ["thr_1"]})
    );

    let params = ThreadListParams {
        current_account_only: Some(true),
        ..ThreadListParams::default()
    };
    assert_eq!(
        serde_json::to_value(params).unwrap(),
        serde_json::json!({"currentAccountOnly": true})
    );
}

/// `item/completed` carries an optional `contentTokenCount`
/// (openai/codex@main 16ddd538b). `Config.client_search_provider` was
/// removed upstream (openai/codex#62808); a server that still sends it
/// lands in `Config.additional`.
#[test]
fn item_completed_token_count_and_config_search_provider_round_trip() {
    use codex_codes::protocol::{Config, ItemCompletedNotification};

    let raw = serde_json::json!({
        "completedAtMs": 1, "contentTokenCount": 42,
        "item": {"content": [], "id": "x", "type": "userMessage"},
        "threadId": "t", "turnId": "u"
    });
    let n: ItemCompletedNotification = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(n.content_token_count, Some(42));
    assert_eq!(serde_json::to_value(&n).unwrap()["contentTokenCount"], 42);

    let mut bare = raw;
    bare["contentTokenCount"] = serde_json::Value::Null;
    let n: ItemCompletedNotification = serde_json::from_value(bare).unwrap();
    assert_eq!(n.content_token_count, None);
    assert!(serde_json::to_value(&n)
        .unwrap()
        .get("contentTokenCount")
        .is_none());

    let config: Config =
        serde_json::from_value(serde_json::json!({"client_search_provider": "search_mcp"}))
            .unwrap();
    assert_eq!(
        config.additional.get("client_search_provider"),
        Some(&serde_json::json!("search_mcp"))
    );
    assert_eq!(
        serde_json::to_value(&config).unwrap(),
        serde_json::json!({"client_search_provider": "search_mcp"})
    );
}

/// McpServerStatus.toolsError decodes the discovery failure message and is omitted when a catalog was returned.
#[test]
fn mcp_server_status_decodes_tools_error() {
    let status: McpServerStatus = serde_json::from_value(serde_json::json!({
        "authStatus": "unsupported",
        "name": "broken",
        "toolsError": "transport closed during tools/list"
    }))
    .unwrap();
    assert_eq!(
        status.tools_error.as_deref(),
        Some("transport closed during tools/list")
    );

    let healthy: McpServerStatus = serde_json::from_value(serde_json::json!({
        "authStatus": "unsupported",
        "name": "ok"
    }))
    .unwrap();
    assert!(serde_json::to_value(healthy)
        .unwrap()
        .get("toolsError")
        .is_none());
}

/// McpServerStatus.toolListMeta round-trips the opaque tool-catalog `_meta` and is omitted when unavailable.
#[test]
fn mcp_server_status_decodes_tool_list_meta() {
    let meta = serde_json::json!({"io.example/catalog": {"revision": 7}});
    let status: McpServerStatus = serde_json::from_value(serde_json::json!({
        "authStatus": "unsupported",
        "name": "docs",
        "toolListMeta": meta
    }))
    .unwrap();
    assert_eq!(status.tool_list_meta.as_ref(), Some(&meta));
    assert_eq!(serde_json::to_value(status).unwrap()["toolListMeta"], meta);

    let bare: McpServerStatus = serde_json::from_value(serde_json::json!({
        "authStatus": "unsupported",
        "name": "docs",
        "toolListMeta": null
    }))
    .unwrap();
    assert!(bare.tool_list_meta.is_none());
    assert!(serde_json::to_value(bare)
        .unwrap()
        .get("toolListMeta")
        .is_none());
}

/// FeedbackUploadResponse.promptHash decodes the base-instructions hash and is omitted when the rollout has no prompt metadata.
#[test]
fn feedback_upload_response_decodes_prompt_hash() {
    let response: FeedbackUploadResponse = serde_json::from_value(serde_json::json!({
        "threadId": "thr_123",
        "promptHash": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
    }))
    .unwrap();
    assert_eq!(
        response.prompt_hash.as_deref(),
        Some("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
    );

    let bare: FeedbackUploadResponse =
        serde_json::from_value(serde_json::json!({"threadId": "thr_123"})).unwrap();
    assert_eq!(bare.prompt_hash, None);
    assert!(serde_json::to_value(bare)
        .unwrap()
        .get("promptHash")
        .is_none());
}

/// FeedbackSaveParams flattens the feedback/upload fields alongside savePath, and FeedbackSaveResponse decodes savedPath.
#[test]
fn feedback_save_params_flatten_upload_fields() {
    let wire = serde_json::json!({
        "classification": "bug",
        "includeLogs": true,
        "threadId": "thr_123",
        "savePath": "/tmp/feedback.zip"
    });
    let params: FeedbackSaveParams = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(params.feedback.classification, "bug");
    assert_eq!(params.feedback.include_logs, Some(true));
    assert_eq!(params.save_path.0, "/tmp/feedback.zip");
    assert_eq!(serde_json::to_value(&params).unwrap(), wire);

    let response: FeedbackSaveResponse = serde_json::from_value(serde_json::json!({
        "savedPath": "/tmp/feedback.zip",
        "threadId": "thr_123",
        "promptHash": null
    }))
    .unwrap();
    assert_eq!(response.saved_path.0, "/tmp/feedback.zip");
    assert_eq!(response.prompt_hash, None);
}

/// MCP elicitation requests with the newer camelCase "openaiForm" mode decode to the OpenAiElicitationForm arm.
#[test]
fn mcp_elicitation_accepts_current_openai_form_mode() {
    let request: McpServerElicitationRequestParams = serde_json::from_value(serde_json::json!({
        "mode": "openaiForm",
        "message": "Choose an account",
        "requestedSchema": {"type": "object"}
    }))
    .expect("deserialize openaiForm elicitation");

    assert!(matches!(
        request,
        McpServerElicitationRequestParams::OpenAiElicitationForm { .. }
    ));
}

/// Response types behind the new sync helpers (turn/steer, items/turns list, thread/revert) decode minimal wire shapes.
#[test]
fn sync_helper_response_types_decode_current_wire_shapes() {
    let steer: TurnSteerResponse =
        serde_json::from_value(serde_json::json!({"turnId": "turn-1"})).unwrap();
    let items: ThreadItemsListResponse =
        serde_json::from_value(serde_json::json!({"data": []})).unwrap();
    let turns: ThreadTurnsListResponse =
        serde_json::from_value(serde_json::json!({"data": []})).unwrap();
    let revert: ThreadRevertResponse =
        serde_json::from_value(serde_json::json!({"thread": {}})).unwrap();

    assert_eq!(steer.turn_id, "turn-1");
    assert!(items.data.is_empty());
    assert!(turns.data.is_empty());
    assert_eq!(revert.thread, codex_codes::Thread::default());
}

/// `itemsRevision` on `thread/turns/list` round-trips and stays absent when unset.
#[test]
fn thread_turns_list_items_revision_round_trips() {
    let with: ThreadTurnsListResponse =
        serde_json::from_value(serde_json::json!({"data": [], "itemsRevision": "rev-7"})).unwrap();
    assert_eq!(with.items_revision.as_deref(), Some("rev-7"));
    assert_eq!(
        serde_json::to_value(&with).unwrap()["itemsRevision"],
        "rev-7"
    );

    let without: ThreadTurnsListResponse =
        serde_json::from_value(serde_json::json!({"data": []})).unwrap();
    assert_eq!(without.items_revision, None);
    assert!(serde_json::to_value(&without)
        .unwrap()
        .get("itemsRevision")
        .is_none());
}

/// Parse every line from a JSONL capture file into ThreadEvents,
/// panicking on any deserialization failure.
fn parse_capture(jsonl: &str) -> Vec<ThreadEvent> {
    jsonl
        .lines()
        .filter(|line| !line.trim().is_empty())
        .enumerate()
        .map(|(i, line)| {
            serde_json::from_str::<ThreadEvent>(line)
                .unwrap_or_else(|e| panic!("Failed to parse line {}: {}\n  JSON: {}", i, e, line))
        })
        .collect()
}

/// Extract all ThreadItems from ItemCompleted events.
fn completed_items(events: &[ThreadEvent]) -> Vec<&ThreadItem> {
    events
        .iter()
        .filter_map(|e| match e {
            ThreadEvent::ItemCompleted(ic) => Some(&ic.item),
            _ => None,
        })
        .collect()
}

/// Every capture must start with thread.started and end with turn.completed.
fn assert_standard_envelope(events: &[ThreadEvent]) {
    assert!(
        events.len() >= 3,
        "Expected at least 3 events, got {}",
        events.len()
    );
    assert_eq!(events[0].event_type(), "thread.started");
    assert_eq!(events[1].event_type(), "turn.started");
    assert_eq!(
        events.last().unwrap().event_type(),
        "turn.completed",
        "Last event should be turn.completed"
    );

    // thread.started always carries a thread_id
    if let ThreadEvent::ThreadStarted(e) = &events[0] {
        assert!(!e.thread_id.is_empty(), "thread_id must not be empty");
    }

    // turn.completed always carries usage with non-zero tokens
    if let ThreadEvent::TurnCompleted(e) = events.last().unwrap() {
        assert!(e.usage.input_tokens > 0, "input_tokens should be > 0");
        assert!(e.usage.output_tokens > 0, "output_tokens should be > 0");
    }
}

// ── hello_world: simplest possible session ──────────────────────────

/// Every line of the captured hello-world exec stream parses into a typed event.
#[test]
fn test_hello_world_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/hello_world.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 5);
}

/// The hello-world capture contains both reasoning and agent-message items - the minimal turn vocabulary.
#[test]
fn test_hello_world_contains_reasoning_and_message() {
    let events = parse_capture(include_str!("../test_cases/captures/hello_world.jsonl"));
    let items = completed_items(&events);

    let reasoning_count = items
        .iter()
        .filter(|i| matches!(i, ThreadItem::Reasoning(_)))
        .count();
    let message_count = items
        .iter()
        .filter(|i| matches!(i, ThreadItem::AgentMessage(_)))
        .count();

    assert!(reasoning_count >= 1, "Expected at least one reasoning item");
    assert!(message_count >= 1, "Expected at least one agent message");

    // The final agent message should contain "hello world"
    let last_msg = items
        .iter()
        .rev()
        .find_map(|i| match i {
            ThreadItem::AgentMessage(m) => Some(&m.text),
            _ => None,
        })
        .expect("Should have an agent message");
    assert_eq!(last_msg, "hello world");
}

// ── list_files: command execution with item.started lifecycle ────────

/// Every line of the captured list-files exec stream parses into a typed event.
#[test]
fn test_list_files_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/list_files.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 8);
}

/// The list-files capture shows the full command lifecycle: item.started, command output, item.completed.
#[test]
fn test_list_files_command_lifecycle() {
    let events = parse_capture(include_str!("../test_cases/captures/list_files.jsonl"));

    // Find the item.started / item.completed pair for the command
    let started_cmd = events.iter().find_map(|e| match e {
        ThreadEvent::ItemStarted(is) => match &is.item {
            ThreadItem::CommandExecution(c) => Some(c),
            _ => None,
        },
        _ => None,
    });
    let completed_cmd = completed_items(&events).into_iter().find_map(|i| match i {
        ThreadItem::CommandExecution(c) => Some(c),
        _ => None,
    });

    let started = started_cmd.expect("Should have an item.started command");
    let completed = completed_cmd.expect("Should have an item.completed command");

    // Same item id
    assert_eq!(started.id, completed.id);

    // Started has in_progress status, no exit code, empty output
    assert_eq!(started.status, CommandExecutionStatus::InProgress);
    assert_eq!(started.exit_code, None);
    assert!(started
        .aggregated_output
        .as_deref()
        .unwrap_or("")
        .is_empty());

    // Completed has exit code 0, non-empty output
    assert_eq!(completed.status, CommandExecutionStatus::Completed);
    assert_eq!(completed.exit_code, Some(0));
    assert!(!completed
        .aggregated_output
        .as_deref()
        .unwrap_or("")
        .is_empty());
    assert!(completed.command.contains("ls"));
}

// ── file_create: command that creates a file ────────────────────────

/// Every line of the captured file-create exec stream parses into a typed event.
#[test]
fn test_file_create_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/file_create.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 8);
}

/// The file-create capture carries the command output text on the completed item.
#[test]
fn test_file_create_command_output() {
    let events = parse_capture(include_str!("../test_cases/captures/file_create.jsonl"));
    let cmd = completed_items(&events)
        .into_iter()
        .find_map(|i| match i {
            ThreadItem::CommandExecution(c) => Some(c),
            _ => None,
        })
        .expect("Should have a completed command");

    assert_eq!(cmd.exit_code, Some(0));
    assert_eq!(cmd.aggregated_output.as_deref(), Some("hello from codex"));
}

// ── failed_command: non-zero exit code ──────────────────────────────

/// Every line of the captured failed-command exec stream parses into a typed event.
#[test]
fn test_failed_command_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/failed_command.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 8);
}

/// A failed command reports failed status and its nonzero exit code on the completed item.
#[test]
fn test_failed_command_status_and_exit_code() {
    let events = parse_capture(include_str!("../test_cases/captures/failed_command.jsonl"));

    let started_cmd = events.iter().find_map(|e| match e {
        ThreadEvent::ItemStarted(is) => match &is.item {
            ThreadItem::CommandExecution(c) => Some(c),
            _ => None,
        },
        _ => None,
    });
    let completed_cmd = completed_items(&events).into_iter().find_map(|i| match i {
        ThreadItem::CommandExecution(c) => Some(c),
        _ => None,
    });

    let started = started_cmd.expect("Should have started command");
    let completed = completed_cmd.expect("Should have completed command");

    assert_eq!(started.status, CommandExecutionStatus::InProgress);
    assert_eq!(started.exit_code, None);

    assert_eq!(completed.status, CommandExecutionStatus::Failed);
    assert_eq!(completed.exit_code, Some(42));
    assert!(completed
        .aggregated_output
        .as_deref()
        .unwrap_or("")
        .is_empty());
}

// ── file_change: patch-based file modification ──────────────────────

/// Every line of the captured file-change exec stream parses into a typed event.
#[test]
fn test_file_change_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/file_change.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 12);
}

/// A fileChange item carries the changed paths and change kinds.
#[test]
fn test_file_change_item_fields() {
    let events = parse_capture(include_str!("../test_cases/captures/file_change.jsonl"));

    let fc: &FileChangeItem = completed_items(&events)
        .into_iter()
        .find_map(|i| match i {
            ThreadItem::FileChange(f) => Some(f),
            _ => None,
        })
        .expect("Should have a file_change item");

    assert_eq!(fc.status, PatchApplyStatus::Completed);
    assert_eq!(fc.changes.len(), 1);
    assert!(matches!(fc.changes[0].kind, PatchChangeKind::Update { .. }));
    assert!(fc.changes[0].path.contains("test.txt"));
}

/// The file-change capture also runs a verification command - both item kinds coexist in one turn.
#[test]
fn test_file_change_also_has_command_verification() {
    let events = parse_capture(include_str!("../test_cases/captures/file_change.jsonl"));
    let cmds: Vec<_> = completed_items(&events)
        .into_iter()
        .filter_map(|i| match i {
            ThreadItem::CommandExecution(c) => Some(c),
            _ => None,
        })
        .collect();

    assert!(!cmds.is_empty());
    assert!(cmds.iter().any(|c| c.command.contains("cat")));
    assert!(cmds.iter().any(|c| c
        .aggregated_output
        .as_deref()
        .unwrap_or("")
        .contains("new content")));
}

// ── multi_command: multiple sequential commands ─────────────────────

/// Every line of the captured multi-command exec stream parses into a typed event.
#[test]
fn test_multi_command_parses_all_lines() {
    let events = parse_capture(include_str!("../test_cases/captures/multi_command.jsonl"));
    assert_standard_envelope(&events);
    assert_eq!(events.len(), 12);
}

/// The multi-command capture executed all three requested commands.
#[test]
fn test_multi_command_three_commands_executed() {
    let events = parse_capture(include_str!("../test_cases/captures/multi_command.jsonl"));

    let cmds: Vec<_> = completed_items(&events)
        .into_iter()
        .filter_map(|i| match i {
            ThreadItem::CommandExecution(c) => Some(c),
            _ => None,
        })
        .collect();

    assert_eq!(cmds.len(), 3, "Expected exactly 3 completed commands");

    for (i, cmd) in cmds.iter().enumerate() {
        let step = format!("step{}", i + 1);
        assert!(
            cmd.command.contains(&step),
            "Command {} should contain '{}'",
            i,
            step
        );
        assert_eq!(cmd.exit_code, Some(0));
        assert_eq!(cmd.status, CommandExecutionStatus::Completed);
        assert!(
            cmd.aggregated_output
                .as_deref()
                .unwrap_or("")
                .contains(&step),
            "Output of command {} should contain '{}'",
            i,
            step
        );
    }
}

/// Every item.started in the multi-command capture has a matching item.completed - no orphaned lifecycle events.
#[test]
fn test_multi_command_started_events_match_completed() {
    let events = parse_capture(include_str!("../test_cases/captures/multi_command.jsonl"));

    let started_ids: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            ThreadEvent::ItemStarted(is) => match &is.item {
                ThreadItem::CommandExecution(c) => Some(c.id.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect();

    let completed_ids: Vec<_> = completed_items(&events)
        .into_iter()
        .filter_map(|i| match i {
            ThreadItem::CommandExecution(c) => Some(c.id.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(started_ids.len(), 3);
    assert_eq!(completed_ids.len(), 3);
    assert_eq!(
        started_ids, completed_ids,
        "Every started command should have a matching completed event"
    );
}

// ── cross-capture: verify all captures share structural invariants ──

/// Thread ids are unique across all captures - the identity guarantee downstream keying relies on.
#[test]
fn test_all_captures_have_unique_thread_ids() {
    let captures = [
        include_str!("../test_cases/captures/hello_world.jsonl"),
        include_str!("../test_cases/captures/list_files.jsonl"),
        include_str!("../test_cases/captures/file_create.jsonl"),
        include_str!("../test_cases/captures/failed_command.jsonl"),
        include_str!("../test_cases/captures/file_change.jsonl"),
        include_str!("../test_cases/captures/multi_command.jsonl"),
    ];

    let thread_ids: Vec<String> = captures
        .iter()
        .map(|c| {
            let events = parse_capture(c);
            match &events[0] {
                ThreadEvent::ThreadStarted(e) => e.thread_id.clone(),
                _ => panic!("First event should be ThreadStarted"),
            }
        })
        .collect();

    let mut deduped = thread_ids.clone();
    deduped.sort();
    deduped.dedup();
    assert_eq!(
        thread_ids.len(),
        deduped.len(),
        "All captures should have unique thread IDs"
    );
}

/// Every capture reports cached-token usage - the accounting field consumers bill against.
#[test]
fn test_all_captures_have_cached_tokens() {
    let captures = [
        include_str!("../test_cases/captures/hello_world.jsonl"),
        include_str!("../test_cases/captures/list_files.jsonl"),
        include_str!("../test_cases/captures/file_create.jsonl"),
        include_str!("../test_cases/captures/failed_command.jsonl"),
        include_str!("../test_cases/captures/file_change.jsonl"),
        include_str!("../test_cases/captures/multi_command.jsonl"),
    ];

    for (i, capture) in captures.iter().enumerate() {
        let events = parse_capture(capture);
        if let ThreadEvent::TurnCompleted(tc) = events.last().unwrap() {
            assert!(
                tc.usage.cached_input_tokens > 0,
                "Capture {} should have cached_input_tokens > 0",
                i
            );
        }
    }
}

/// Item ids increase sequentially within a capture - the ordering guarantee for item lists.
#[test]
fn test_all_item_ids_are_sequential_within_capture() {
    let captures = [
        include_str!("../test_cases/captures/hello_world.jsonl"),
        include_str!("../test_cases/captures/list_files.jsonl"),
        include_str!("../test_cases/captures/file_create.jsonl"),
        include_str!("../test_cases/captures/failed_command.jsonl"),
        include_str!("../test_cases/captures/file_change.jsonl"),
        include_str!("../test_cases/captures/multi_command.jsonl"),
    ];

    for capture in &captures {
        let events = parse_capture(capture);
        let ids: Vec<String> = completed_items(&events)
            .into_iter()
            .map(|item| match item {
                ThreadItem::UserMessage(u) => u.id.clone(),
                ThreadItem::AgentMessage(m) => m.id.clone(),
                ThreadItem::Reasoning(r) => r.id.clone(),
                ThreadItem::CommandExecution(c) => c.id.clone(),
                ThreadItem::FileChange(f) => f.id.clone(),
                ThreadItem::McpToolCall(m) => m.id.clone(),
                ThreadItem::WebSearch(w) => w.id.clone(),
                ThreadItem::TodoList(t) => t.id.clone(),
                ThreadItem::Error(e) => e.id.clone(),
            })
            .collect();

        // IDs follow the pattern "item_N" with increasing N
        let mut seen: Vec<usize> = Vec::new();
        for id in &ids {
            assert!(
                id.starts_with("item_"),
                "ID '{}' should start with 'item_'",
                id
            );
            let n: usize = id[5..]
                .parse()
                .unwrap_or_else(|_| panic!("ID '{}' should have a numeric suffix", id));
            if !seen.contains(&n) {
                seen.push(n);
            }
        }

        for window in seen.windows(2) {
            assert!(
                window[1] > window[0],
                "Item IDs should be monotonically increasing, got {} after {}",
                window[1],
                window[0]
            );
        }
    }
}

// ── typed-decode failure plumbing (issue #128) ───────────────────────────
//
// When a wire frame's envelope parses but the typed-payload decode fails,
// callers must still be able to recover the original `method` + `params` for
// bug reports. These tests pin the exact code path used by
// `AsyncClient::next_message` / `SyncClient::next_message`: deserialize the
// line as a `JsonRpcMessage`, run `Notification::from_envelope` /
// `ServerRequest::from_envelope`, wrap the resulting `serde_json::Error` in a
// `ParseError`, and check that nothing was dropped on the floor.

/// An unmodeled notification surfaces as a parse error carrying its method and params - named, not silently dropped.
#[test]
fn parse_error_carries_method_and_params_for_unmodeled_notification_variant() {
    // Simulates a notification whose envelope is fine but whose params don't
    // match any modeled variant — e.g. a future `FileUpdateChange.type` value
    // the crate version doesn't yet know about.
    //
    // The crate uses an `Unknown { method, params }` fallback for unmodeled
    // *methods*, so to actually trigger a typed-decode failure on a *known*
    // method we send malformed params for it.
    let line = r#"{"method":"item/completed","params":{"item":42}}"#;
    let envelope: JsonRpcMessage = serde_json::from_str(line).expect("envelope parses");
    let JsonRpcMessage::Notification(JsonRpcNotification { method, params }) = envelope else {
        panic!("expected Notification, got: {:?}", envelope);
    };

    let err = Notification::from_envelope(&method, params.clone())
        .expect_err("malformed params must fail typed decode");
    let pe = ParseError::from_envelope(method.clone(), params.clone(), err);

    assert_eq!(pe.method.as_deref(), Some("item/completed"));
    assert_eq!(pe.raw_json, params);
    assert!(
        !pe.error_message.is_empty(),
        "error_message should be populated"
    );
    // raw_line is a wire-equivalent reconstruction, parseable back into an envelope.
    let echoed: JsonRpcMessage = serde_json::from_str(&pe.raw_line)
        .unwrap_or_else(|e| panic!("raw_line should re-parse as JsonRpcMessage: {}", e));
    if let JsonRpcMessage::Notification(n) = echoed {
        assert_eq!(n.method, "item/completed");
        assert_eq!(n.params.unwrap()["item"], 42);
    } else {
        panic!("raw_line should re-parse as a Notification");
    }
}

/// A malformed envelope keeps the raw line in the parse error so the bad wire bytes are recoverable.
#[test]
fn parse_error_from_invalid_envelope_keeps_raw_line_without_method() {
    // The bare-JSON failure path: line is not a valid JsonRpcMessage.
    let line = r#"{"completely":"unexpected"}"#;
    let err = serde_json::from_str::<JsonRpcMessage>(line).expect_err("should not parse");
    let pe = ParseError::from_line(line, err);
    assert!(pe.method.is_none());
    assert_eq!(pe.raw_line, line);
    // raw_json is populated because the line was valid JSON, just not a JsonRpcMessage.
    assert_eq!(pe.raw_json.as_ref().unwrap()["completely"], "unexpected");
}

/// `UserInput::Image` flattens an untagged image reference: an inline `url`
/// or an uploaded `fileId`, never both (openai/codex@main 50d77959b).
#[test]
fn user_input_image_round_trips_url_and_file_id() {
    use codex_codes::protocol::{ImageDetail, UserInput, UserInputImageReference};

    let inline = UserInput::Image {
        detail: Some(ImageDetail::High),
        image: UserInputImageReference::Inline {
            url: "data:image/png;base64,AAAA".into(),
        },
    };
    let wire = serde_json::to_value(&inline).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({"type": "image", "detail": "high", "url": "data:image/png;base64,AAAA"})
    );
    assert_eq!(serde_json::from_value::<UserInput>(wire).unwrap(), inline);

    let uploaded: UserInput =
        serde_json::from_value(serde_json::json!({"type": "image", "fileId": "file_123"})).unwrap();
    assert_eq!(
        uploaded,
        UserInput::Image {
            detail: None,
            image: UserInputImageReference::File {
                file_id: "file_123".into()
            },
        }
    );
    let wire = serde_json::to_value(&uploaded).unwrap();
    assert_eq!(wire["fileId"], "file_123");
    assert!(wire.get("url").is_none());
    assert!(wire.get("detail").is_none());
}

/// `UserInput::Audio` flattens an untagged audio reference: an inline `url`
/// or an uploaded `fileId` (openai/codex#58430).
#[test]
fn user_input_audio_round_trips_url_and_file_id() {
    use codex_codes::protocol::{UserInput, UserInputAudioReference};

    let inline = UserInput::Audio {
        audio: UserInputAudioReference::Inline {
            url: "data:audio/wav;base64,AAAA".into(),
        },
    };
    let wire = serde_json::to_value(&inline).unwrap();
    assert_eq!(
        wire,
        serde_json::json!({"type": "audio", "url": "data:audio/wav;base64,AAAA"})
    );
    assert_eq!(serde_json::from_value::<UserInput>(wire).unwrap(), inline);

    let uploaded: UserInput =
        serde_json::from_value(serde_json::json!({"type": "audio", "fileId": "file_456"})).unwrap();
    assert_eq!(
        uploaded,
        UserInput::Audio {
            audio: UserInputAudioReference::File {
                file_id: "file_456".into()
            },
        }
    );
    let wire = serde_json::to_value(&uploaded).unwrap();
    assert_eq!(wire["fileId"], "file_456");
    assert!(wire.get("url").is_none());
}

/// `thread/section/changed` decodes to its typed variant, with a `null`
/// `sectionId` meaning the thread left its section (openai/codex#58380).
#[test]
fn thread_section_changed_decodes() {
    use codex_codes::Notification;

    let n: Notification = serde_json::from_value(serde_json::json!({
        "method": "thread/section/changed",
        "params": {"threadId": "thr_1", "sectionId": null}
    }))
    .unwrap();
    let Notification::ThreadSectionChanged(p) = n else {
        panic!("expected ThreadSectionChanged, got {n:?}");
    };
    assert_eq!(p.thread_id, "thr_1");
    assert_eq!(p.section_id, None);
}

/// `FunctionCallOutputContentItem::InputImage` keeps its snake_case
/// Responses-API keys and accepts either `image_url` or `file_id`.
#[test]
fn function_call_output_input_image_round_trips_image_url_and_file_id() {
    use codex_codes::protocol::{FunctionCallOutputContentItem, ImageReference};

    let inline: FunctionCallOutputContentItem = serde_json::from_value(serde_json::json!({
        "type": "input_image",
        "image_url": "https://example.test/a.png",
        "detail": "low"
    }))
    .unwrap();
    let FunctionCallOutputContentItem::InputImage { image, detail } = &inline else {
        panic!("expected InputImage");
    };
    assert_eq!(
        *image,
        ImageReference::Inline {
            image_url: "https://example.test/a.png".into()
        }
    );
    assert!(detail.is_some());
    let wire = serde_json::to_value(&inline).unwrap();
    assert_eq!(wire["image_url"], "https://example.test/a.png");
    assert!(wire.get("file_id").is_none());

    let uploaded: FunctionCallOutputContentItem =
        serde_json::from_value(serde_json::json!({"type": "input_image", "file_id": "file_9"}))
            .unwrap();
    assert_eq!(
        uploaded,
        FunctionCallOutputContentItem::InputImage {
            detail: None,
            image: ImageReference::File {
                file_id: "file_9".into()
            },
        }
    );
}

/// `FunctionCallOutputContentItem::InputAudio` keeps its snake_case
/// Responses-API keys and accepts either `audio_url` or `file_id`.
#[test]
fn function_call_output_input_audio_round_trips_audio_url_and_file_id() {
    use codex_codes::protocol::{AudioReference, FunctionCallOutputContentItem};

    let inline: FunctionCallOutputContentItem = serde_json::from_value(serde_json::json!({
        "type": "input_audio",
        "audio_url": "data:audio/wav;base64,UklGRg=="
    }))
    .unwrap();
    assert_eq!(
        inline,
        FunctionCallOutputContentItem::InputAudio {
            audio: AudioReference::Inline {
                audio_url: "data:audio/wav;base64,UklGRg==".into()
            },
        }
    );
    let wire = serde_json::to_value(&inline).unwrap();
    assert_eq!(wire["type"], "input_audio");
    assert_eq!(wire["audio_url"], "data:audio/wav;base64,UklGRg==");
    assert!(wire.get("file_id").is_none());

    let uploaded: FunctionCallOutputContentItem =
        serde_json::from_value(serde_json::json!({"type": "input_audio", "file_id": "file_7"}))
            .unwrap();
    assert_eq!(
        uploaded,
        FunctionCallOutputContentItem::InputAudio {
            audio: AudioReference::File {
                file_id: "file_7".into()
            },
        }
    );
    let wire = serde_json::to_value(&uploaded).unwrap();
    assert_eq!(wire["file_id"], "file_7");
    assert!(wire.get("audio_url").is_none());
}

/// An `imageGeneration` item carries either an inline `result` or a durable
/// `fileId`; migration-era items with both prefer the file reference.
#[test]
fn image_generation_item_accepts_file_id_or_inline_result() {
    use codex_codes::protocol::{
        GeneratedImageRef, ThreadItem as ProtocolThreadItem, ThreadItemPayload,
    };

    let inline: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_1",
        "status": "completed",
        "result": "iVBORw0KGgo="
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration { image, .. } = &inline.payload else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(
        *image,
        GeneratedImageRef::Inline {
            result: "iVBORw0KGgo=".into()
        }
    );
    let wire = serde_json::to_value(&inline).unwrap();
    assert_eq!(wire["result"], "iVBORw0KGgo=");
    assert!(wire.get("fileId").is_none());

    let migrated: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_2",
        "status": "completed",
        "result": "",
        "fileId": "file_7"
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration { image, .. } = &migrated.payload else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(
        *image,
        GeneratedImageRef::File {
            file_id: "file_7".into()
        }
    );
    let wire = serde_json::to_value(&migrated).unwrap();
    assert_eq!(wire["fileId"], "file_7");
    assert!(wire.get("result").is_none());
}

/// `imageView` and `imageGeneration` items carry environment path URIs
/// (openai/codex#69103); items without them still parse and stay off the wire.
#[test]
fn image_items_carry_environment_path_uris() {
    use codex_codes::protocol::{
        EnvironmentPathUri, ThreadItem as ProtocolThreadItem, ThreadItemPayload,
    };

    let view: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageView",
        "id": "iv_1",
        "path": "/tmp/shot.png",
        "pathUri": "env://build/tmp/shot.png"
    }))
    .unwrap();
    let ThreadItemPayload::ImageView { path_uri, .. } = &view.payload else {
        panic!("expected ImageView");
    };
    assert_eq!(
        *path_uri,
        Some(EnvironmentPathUri("env://build/tmp/shot.png".into()))
    );
    assert_eq!(
        serde_json::to_value(&view).unwrap()["pathUri"],
        "env://build/tmp/shot.png"
    );

    let generated: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_9",
        "status": "completed",
        "fileId": "file_1",
        "savedPath": "/out/image.png",
        "savedPathUri": "env://build/out/image.png",
        "savedPathDisplay": "C:\\out\\image.png",
        "inputImages": [{
            "path": "/tmp/reference.png",
            "pathUri": "env://build/tmp/reference.png",
            "sha256": "cd".repeat(32)
        }]
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration {
        saved_path_uri,
        saved_path_display,
        input_images,
        ..
    } = &generated.payload
    else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(
        *saved_path_uri,
        Some(EnvironmentPathUri("env://build/out/image.png".into()))
    );
    assert_eq!(saved_path_display.as_deref(), Some("C:\\out\\image.png"));
    assert_eq!(
        input_images.as_ref().unwrap()[0].path_uri,
        Some(EnvironmentPathUri("env://build/tmp/reference.png".into()))
    );

    let legacy: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageView",
        "id": "iv_2",
        "path": "/tmp/old.png"
    }))
    .unwrap();
    let wire = serde_json::to_value(&legacy).unwrap();
    assert!(wire.get("pathUri").is_none());
}

/// A completed `imageGeneration` item records the local `inputImages` it read;
/// older items without the field still parse.
#[test]
fn image_generation_item_carries_input_images() {
    use codex_codes::protocol::{
        GeneratedImageRef, ImageGenerationInputImage, LegacyAppPathString,
        ThreadItem as ProtocolThreadItem, ThreadItemPayload,
    };

    let sha = "ab".repeat(32);
    let item: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_3",
        "status": "completed",
        "fileId": "file_8",
        "inputImages": [{"path": "/tmp/reference.png", "sha256": sha}]
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration {
        image,
        input_images,
        ..
    } = &item.payload
    else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(
        *image,
        GeneratedImageRef::File {
            file_id: "file_8".into()
        }
    );
    assert_eq!(
        input_images.as_deref(),
        Some(
            &[ImageGenerationInputImage {
                path: LegacyAppPathString("/tmp/reference.png".into()),
                path_uri: None,
                sha256: sha.clone(),
            }][..]
        )
    );
    let wire = serde_json::to_value(&item).unwrap();
    assert_eq!(wire["inputImages"][0]["sha256"], sha);

    let older: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_4",
        "status": "completed",
        "fileId": "file_9"
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration {
        input_images,
        generation_id,
        ..
    } = &older.payload
    else {
        panic!("expected ImageGeneration");
    };
    assert!(input_images.is_none());
    assert!(generation_id.is_none());
    let older_wire = serde_json::to_value(&older).unwrap();
    assert!(older_wire.get("inputImages").is_none());
    assert!(older_wire.get("generationId").is_none());

    let tagged: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_5",
        "status": "completed",
        "fileId": "file_10",
        "generationId": "gen_abc"
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration { generation_id, .. } = &tagged.payload else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(generation_id.as_deref(), Some("gen_abc"));
    assert_eq!(
        serde_json::to_value(&tagged).unwrap()["generationId"],
        "gen_abc"
    );

    let metadata = serde_json::json!({
        "entries": [{"name": "first", "value": 1.5}],
        "futureKey": {"nestedKey": [0, false, null]}
    });
    let with_metadata: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "imageGeneration",
        "id": "ig_6",
        "status": "completed",
        "fileId": "file_11",
        "imageMetadata": metadata
    }))
    .unwrap();
    let ThreadItemPayload::ImageGeneration { image_metadata, .. } = &with_metadata.payload else {
        panic!("expected ImageGeneration");
    };
    assert_eq!(
        image_metadata.as_ref().unwrap()["futureKey"]["nestedKey"][1],
        false
    );
    assert_eq!(
        serde_json::to_value(&with_metadata).unwrap()["imageMetadata"],
        metadata
    );
    assert!(older_wire.get("imageMetadata").is_none());
}

/// An `mcpToolCall` item carries the new `mcpAppUi` block beside the legacy
/// `mcpAppResourceUri`, and older history without it still parses.
#[test]
fn mcp_tool_call_item_carries_mcp_app_ui() {
    use codex_codes::protocol::{
        McpAppDisplayMode, McpAppUi, ThreadItem as ProtocolThreadItem, ThreadItemPayload,
    };

    let item: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "mcpToolCall",
        "id": "item_1",
        "server": "widgets",
        "tool": "lookup",
        "arguments": {"q": "x"},
        "status": "completed",
        "mcpAppResourceUri": "ui://widget/lookup.html",
        "mcpAppUi": {
            "resourceUri": "ui://widget/lookup.html",
            "preferredModelDisplayMode": "fullscreen"
        }
    }))
    .unwrap();
    let ThreadItemPayload::McpToolCall {
        mcp_app_ui,
        mcp_app_resource_uri,
        ..
    } = &item.payload
    else {
        panic!("expected McpToolCall");
    };
    assert_eq!(
        *mcp_app_ui,
        Some(McpAppUi {
            resource_uri: "ui://widget/lookup.html".into(),
            preferred_model_display_mode: McpAppDisplayMode::Fullscreen,
        })
    );
    assert_eq!(
        mcp_app_resource_uri.as_deref(),
        Some("ui://widget/lookup.html")
    );
    let wire = serde_json::to_value(&item).unwrap();
    assert_eq!(wire["mcpAppUi"]["preferredModelDisplayMode"], "fullscreen");

    let legacy: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "mcpToolCall",
        "id": "item_1",
        "server": "widgets",
        "tool": "lookup",
        "arguments": {},
        "status": "inProgress"
    }))
    .unwrap();
    let ThreadItemPayload::McpToolCall { mcp_app_ui, .. } = &legacy.payload else {
        panic!("expected McpToolCall");
    };
    assert!(mcp_app_ui.is_none());
    assert!(serde_json::to_value(&legacy)
        .unwrap()
        .get("mcpAppUi")
        .is_none());
}

/// A thread item carries flat `startedAtMs`/`completedAtMs` lifecycle times
/// beside its tagged payload; items without them still parse and stay untimed.
#[test]
fn thread_item_carries_lifecycle_timestamps() {
    use codex_codes::protocol::{ThreadItem as ProtocolThreadItem, ThreadItemPayload};

    let timed: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "contextCompaction",
        "id": "item_9",
        "startedAtMs": 1_700_000_000_000_i64,
        "completedAtMs": 1_700_000_000_250_i64
    }))
    .unwrap();
    assert_eq!(timed.started_at_ms, Some(1_700_000_000_000));
    assert_eq!(timed.completed_at_ms, Some(1_700_000_000_250));
    assert!(matches!(
        &timed.payload,
        ThreadItemPayload::ContextCompaction { id } if id == "item_9"
    ));
    let wire = serde_json::to_value(&timed).unwrap();
    assert_eq!(wire["type"], "contextCompaction");
    assert_eq!(wire["completedAtMs"], 1_700_000_000_250_i64);

    let untimed: ProtocolThreadItem = serde_json::from_value(serde_json::json!({
        "type": "contextCompaction",
        "id": "item_10",
        "startedAtMs": null
    }))
    .unwrap();
    assert_eq!(
        untimed,
        ProtocolThreadItem::untimed(ThreadItemPayload::ContextCompaction {
            id: "item_10".into()
        })
    );
    assert_eq!(
        serde_json::to_value(&untimed).unwrap(),
        serde_json::json!({"type": "contextCompaction", "id": "item_10"})
    );
}

/// `ConfigRequirements` reads the new `allowedLoginMethods` list and the
/// widened `allowedWindowsSandboxImplementations` (now including `mxc`).
#[test]
fn config_requirements_reads_login_methods_and_sandbox_implementations() {
    use codex_codes::protocol::{
        ConfigRequirements, ForcedLoginMethod, WindowsSandboxImplementation,
    };

    let reqs: ConfigRequirements = serde_json::from_value(serde_json::json!({
        "allowedLoginMethods": ["chatgpt"],
        "allowedWindowsSandboxImplementations": ["elevated", "mxc"]
    }))
    .unwrap();
    assert_eq!(
        reqs.allowed_login_methods,
        Some(vec![ForcedLoginMethod::Chatgpt])
    );
    assert_eq!(
        reqs.allowed_windows_sandbox_implementations,
        Some(vec![
            WindowsSandboxImplementation::Elevated,
            WindowsSandboxImplementation::Mxc
        ])
    );

    let none: ConfigRequirements = serde_json::from_value(serde_json::json!({
        "allowedLoginMethods": []
    }))
    .unwrap();
    assert_eq!(none.allowed_login_methods, Some(vec![]));
    let wire = serde_json::to_value(ConfigRequirements::default()).unwrap();
    assert!(wire.get("allowedLoginMethods").is_none());
}

/// `ConfigRequirements.allowedModelProviders` managed allowlist
/// (openai/codex#65776).
#[test]
fn config_requirements_allowed_model_providers_round_trips() {
    use codex_codes::protocol::ConfigRequirements;

    let raw = serde_json::json!({ "allowedModelProviders": ["openai", "azure"] });
    let reqs: ConfigRequirements = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(
        reqs.allowed_model_providers,
        Some(vec!["openai".to_string(), "azure".to_string()])
    );
    assert_eq!(serde_json::to_value(&reqs).unwrap(), raw);

    let none: ConfigRequirements = serde_json::from_value(serde_json::json!({
        "allowedModelProviders": []
    }))
    .unwrap();
    assert_eq!(none.allowed_model_providers, Some(vec![]));
    let wire = serde_json::to_value(ConfigRequirements::default()).unwrap();
    assert!(wire.get("allowedModelProviders").is_none());
}

/// `ConfigRequirements.workspaceAnnouncements`, managed workspace
/// announcements in display order (openai/codex#68311, #68341).
#[test]
fn config_requirements_workspace_announcements_round_trip() {
    use codex_codes::protocol::{ConfigRequirements, WorkspaceAnnouncement};

    let raw = serde_json::json!({
        "workspaceAnnouncements": [
            {
                "id": "maint-1",
                "message": "Maintenance tonight",
                "title": "Heads up",
                "buttonLabel": "Got it"
            },
            { "id": "plain", "message": "No title or label" }
        ]
    });
    let reqs: ConfigRequirements = serde_json::from_value(raw.clone()).unwrap();
    let announcements = reqs.workspace_announcements.as_deref().unwrap();
    assert_eq!(
        announcements[0],
        WorkspaceAnnouncement {
            id: "maint-1".into(),
            message: "Maintenance tonight".into(),
            title: Some("Heads up".into()),
            button_label: Some("Got it".into()),
        }
    );
    assert_eq!(announcements[1].title, None);
    assert_eq!(announcements[1].button_label, None);
    assert_eq!(serde_json::to_value(&reqs).unwrap(), raw);

    let wire = serde_json::to_value(ConfigRequirements::default()).unwrap();
    assert!(wire.get("workspaceAnnouncements").is_none());
}

/// `ConfigReadParams.excludeOrigins` opt-out of origin metadata
/// (openai/codex#68460).
#[test]
fn config_read_params_exclude_origins_round_trip() {
    use codex_codes::protocol::ConfigReadParams;

    let raw = serde_json::json!({ "excludeOrigins": true, "includeLayers": false });
    let params: ConfigReadParams = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(params.exclude_origins, Some(true));
    assert_eq!(serde_json::to_value(&params).unwrap(), raw);

    let wire = serde_json::to_value(ConfigReadParams::default()).unwrap();
    assert!(wire.get("excludeOrigins").is_none());
}

/// `experimentalFeature/list` name filtering and compact `states` rows
/// (openai/codex#68467).
#[test]
fn experimental_feature_list_compact_states_round_trip() {
    use codex_codes::protocol::{
        ExperimentalFeatureListParams, ExperimentalFeatureListResponse, ExperimentalFeatureStage,
        ExperimentalFeatureState,
    };

    let params_raw = serde_json::json!({ "compact": true, "names": ["apps", "memories"] });
    let params: ExperimentalFeatureListParams = serde_json::from_value(params_raw.clone()).unwrap();
    assert_eq!(params.compact, Some(true));
    assert_eq!(params.names.as_ref().map(|n| n.len()), Some(2));
    assert_eq!(serde_json::to_value(&params).unwrap(), params_raw);

    let raw = serde_json::json!({
        "data": [],
        "states": [
            ["apps", "stable", true, true],
            {
                "name": "memories",
                "stage": "beta",
                "displayName": "Memories",
                "enabled": false,
                "defaultEnabled": false
            }
        ]
    });
    let resp: ExperimentalFeatureListResponse = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(
        resp.states[0],
        ExperimentalFeatureState::State(
            "apps".into(),
            ExperimentalFeatureStage::Stable,
            true,
            true
        )
    );
    match &resp.states[1] {
        ExperimentalFeatureState::Full(feature) => {
            assert_eq!(feature.display_name.as_deref(), Some("Memories"))
        }
        other => panic!("expected full record, got {other:?}"),
    }
    assert_eq!(serde_json::to_value(&resp).unwrap(), raw);

    let regular: ExperimentalFeatureListResponse =
        serde_json::from_value(serde_json::json!({ "data": [] })).unwrap();
    assert!(regular.states.is_empty());
    assert!(serde_json::to_value(&regular)
        .unwrap()
        .get("states")
        .is_none());
}

/// `Turn.clientTurnId` caller-supplied turn ID (openai/codex#66236).
#[test]
fn turn_client_turn_id_round_trips() {
    use codex_codes::protocol::Turn;

    let raw = serde_json::json!({
        "clientTurnId": "caller-42",
        "id": "turn-1",
        "items": [],
        "status": "completed"
    });
    let turn: Turn = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(turn.client_turn_id.as_deref(), Some("caller-42"));
    assert_eq!(serde_json::to_value(&turn).unwrap(), raw);

    let older: Turn = serde_json::from_value(serde_json::json!({
        "id": "turn-1",
        "items": [],
        "status": "completed"
    }))
    .unwrap();
    assert_eq!(older.client_turn_id, None);
    let wire = serde_json::to_value(&older).unwrap();
    assert!(wire.get("clientTurnId").is_none());
}

/// `ConfigRequirements.otel` reads managed OpenTelemetry settings with their
/// snake_case keys and externally-tagged kebab-case exporters.
#[test]
fn config_requirements_reads_otel() {
    use codex_codes::protocol::{ConfigRequirements, OtelExporter, OtelHttpProtocol};

    let original = serde_json::json!({
        "otel": {
            "tool_result": { "max_bytes": 4096 },
            "log_user_prompt": false,
            "environment": "prod",
            "exporter": {
                "otlp-http": {
                    "endpoint": "https://otel.example/v1/logs",
                    "headers": { "authorization": "[REDACTED]" },
                    "protocol": "binary",
                    "tls": { "ca-certificate": "/etc/ca.pem" }
                }
            },
            "trace_exporter": "statsig",
            "metrics_exporter": {
                "otlp-grpc": { "endpoint": "https://otel.example:4317", "headers": {} }
            },
            "tracestate": { "vendor": { "k": "v" } }
        }
    });
    let reqs: ConfigRequirements = serde_json::from_value(original.clone()).unwrap();
    let otel = reqs.otel.as_ref().expect("otel");
    assert_eq!(otel.tool_result.as_ref().unwrap().max_bytes, 4096);
    assert_eq!(otel.log_user_prompt, Some(false));
    assert_eq!(otel.environment.as_deref(), Some("prod"));
    let Some(OtelExporter::OtlpHttp {
        protocol,
        tls,
        headers,
        ..
    }) = &otel.exporter
    else {
        panic!("expected otlp-http exporter");
    };
    assert_eq!(*protocol, OtelHttpProtocol::Binary);
    assert_eq!(headers["authorization"], "[REDACTED]");
    assert_eq!(
        tls.as_ref().unwrap().ca_certificate.as_deref(),
        Some("/etc/ca.pem")
    );
    assert_eq!(otel.trace_exporter, Some(OtelExporter::Statsig));
    assert!(matches!(
        otel.metrics_exporter,
        Some(OtelExporter::OtlpGrpc { .. })
    ));
    assert_eq!(serde_json::to_value(&reqs).unwrap(), original);

    let wire = serde_json::to_value(ConfigRequirements::default()).unwrap();
    assert!(wire.get("otel").is_none());
}

/// The bare `"gateway"` exporter round-trips as `OtelExporter::Gateway`.
#[test]
fn otel_exporter_reads_gateway() {
    use codex_codes::protocol::OtelExporter;

    let exporter: OtelExporter = serde_json::from_value(serde_json::json!("gateway")).unwrap();
    assert_eq!(exporter, OtelExporter::Gateway);
    assert_eq!(
        serde_json::to_value(&exporter).unwrap(),
        serde_json::json!("gateway")
    );
}

/// `OtelRequirements` reads the managed headers-helper settings, and a zero
/// refresh interval is rejected like upstream's `NonZeroU64`.
#[test]
fn otel_requirements_reads_headers_helper() {
    use codex_codes::protocol::OtelRequirements;

    let original = serde_json::json!({
        "headers_helper": "/opt/acme/bin/otel-headers",
        "headers_helper_refresh_interval_ms": 300000
    });
    let otel: OtelRequirements = serde_json::from_value(original.clone()).unwrap();
    assert_eq!(
        otel.headers_helper.as_deref(),
        Some("/opt/acme/bin/otel-headers")
    );
    assert_eq!(
        otel.headers_helper_refresh_interval_ms.map(|n| n.get()),
        Some(300000)
    );
    assert_eq!(serde_json::to_value(&otel).unwrap(), original);

    let wire = serde_json::to_value(OtelRequirements::default()).unwrap();
    assert!(wire.get("headers_helper").is_none());
    assert!(wire.get("headers_helper_refresh_interval_ms").is_none());

    assert!(serde_json::from_value::<OtelRequirements>(
        serde_json::json!({ "headers_helper_refresh_interval_ms": 0 })
    )
    .is_err());
}

/// `OtelRequirements` round-trips custom OTLP `resource_attributes`
/// (openai/codex#68881) and omits them when unset.
#[test]
fn otel_requirements_reads_resource_attributes() {
    use codex_codes::protocol::OtelRequirements;

    let original = serde_json::json!({
        "resource_attributes": { "deployment.environment": "prod", "team": "infra" }
    });
    let otel: OtelRequirements = serde_json::from_value(original.clone()).unwrap();
    let attrs = otel.resource_attributes.as_ref().unwrap();
    assert_eq!(
        attrs.get("deployment.environment").map(String::as_str),
        Some("prod")
    );
    assert_eq!(serde_json::to_value(&otel).unwrap(), original);

    let wire = serde_json::to_value(OtelRequirements::default()).unwrap();
    assert!(wire.get("resource_attributes").is_none());
}

/// `account/workspaceMessages/read` reads the optional gateway state, and
/// `account/organizationMessages/dismiss` params use camelCase keys
/// (openai/codex#68916).
#[test]
fn organization_message_gateway_state_and_dismiss() {
    use codex_codes::protocol::{
        methods, DismissOrganizationMessageParams, DismissOrganizationMessageResponse,
        GetWorkspaceMessagesResponse,
    };

    let wire = serde_json::json!({
        "featureEnabled": true,
        "messages": [],
        "gateway": { "scopeId": "org_1", "dismissedMessageId": "msg_9" }
    });
    let resp: GetWorkspaceMessagesResponse = serde_json::from_value(wire.clone()).unwrap();
    let gateway = resp.gateway.as_ref().unwrap();
    assert_eq!(gateway.scope_id, "org_1");
    assert_eq!(gateway.dismissed_message_id.as_deref(), Some("msg_9"));
    assert_eq!(serde_json::to_value(&resp).unwrap(), wire);

    let legacy: GetWorkspaceMessagesResponse =
        serde_json::from_value(serde_json::json!({ "featureEnabled": false, "messages": [] }))
            .unwrap();
    assert!(legacy.gateway.is_none());
    assert!(serde_json::to_value(&legacy)
        .unwrap()
        .get("gateway")
        .is_none());

    let params = DismissOrganizationMessageParams {
        scope_id: "org_1".into(),
        message_id: "msg_9".into(),
    };
    assert_eq!(
        serde_json::to_value(&params).unwrap(),
        serde_json::json!({ "scopeId": "org_1", "messageId": "msg_9" })
    );
    let _: DismissOrganizationMessageResponse =
        serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!(
        methods::ACCOUNT_ORGANIZATIONMESSAGES_DISMISS,
        "account/organizationMessages/dismiss"
    );
}

/// `process/exited` reads the new `outputDrainTimedOut` flag, and older
/// servers that omit it still parse.
#[test]
fn process_exited_reads_output_drain_timed_out() {
    use codex_codes::protocol::ProcessExitedNotification;

    let base = serde_json::json!({
        "exitCode": 0,
        "processHandle": "proc_1",
        "stdout": "",
        "stderr": "",
        "stdoutCapReached": false,
        "stderrCapReached": false
    });
    let older: ProcessExitedNotification = serde_json::from_value(base.clone()).unwrap();
    assert_eq!(older.output_drain_timed_out, None);
    assert!(serde_json::to_value(&older)
        .unwrap()
        .get("outputDrainTimedOut")
        .is_none());

    let mut newer = base;
    newer["outputDrainTimedOut"] = serde_json::json!(true);
    let newer: ProcessExitedNotification = serde_json::from_value(newer).unwrap();
    assert_eq!(newer.output_drain_timed_out, Some(true));
}

/// `thread/resume` reports the effective `collaborationMode` when the server
/// is new enough, and older servers that omit it still parse.
#[test]
fn thread_resume_response_reads_collaboration_mode() {
    use codex_codes::protocol::ThreadResumeResponse;

    let base = serde_json::json!({
        "thread": {
            "id": "thr_1",
            "preview": "",
            "modelProvider": "openai",
            "createdAt": 0,
            "updatedAt": 0,
            "path": "/tmp/thr_1.jsonl",
            "cwd": "/tmp",
            "cliVersion": "0.155.1",
            "source": "cli",
            "agentNickname": null,
            "agentRole": null,
            "gitInfo": null,
            "name": null,
            "turns": []
        },
        "model": "gpt-5",
        "modelProvider": "openai",
        "cwd": "/tmp",
        "approvalPolicy": "never",
        "approvalsReviewer": "user",
        "sandbox": {"type": "readOnly"},
        "serviceTier": null,
        "reasoningEffort": null
    });

    let mut with_mode = base.clone();
    with_mode["collaborationMode"] = serde_json::json!({
        "mode": "default",
        "settings": {"model": "gpt-5", "reasoning_effort": null, "developer_instructions": null}
    });
    let resumed: ThreadResumeResponse = serde_json::from_value(with_mode).unwrap();
    let mode = resumed.collaboration_mode.expect("collaborationMode");
    assert_eq!(serde_json::to_value(&mode.mode).unwrap(), "default");

    let older: ThreadResumeResponse = serde_json::from_value(base).unwrap();
    assert!(older.collaboration_mode.is_none());
    let wire = serde_json::to_value(&older).unwrap();
    assert!(wire.get("collaborationMode").is_none());
}

/// openai/codex#51194/#51217/#51241: browser-extension request headers,
/// misalignment review targets, and the `partial_answer` message phase.
#[test]
fn main_drift_2026_10_05_fields_round_trip() {
    use codex_codes::protocol::{BrowserUseRequirements, MessagePhase, MisalignmentErrorDetails};

    let browser = serde_json::json!({
        "allowWebmcp": true,
        "extension": {"requestHeaders": [{"name": "X-Org", "value": "acme"}]}
    });
    let parsed: BrowserUseRequirements = serde_json::from_value(browser.clone()).unwrap();
    let headers = parsed
        .extension
        .as_ref()
        .and_then(|e| e.request_headers.as_ref())
        .expect("requestHeaders");
    assert_eq!(headers[0].name, "X-Org");
    assert_eq!(headers[0].value, "acme");
    assert_eq!(serde_json::to_value(&parsed).unwrap(), browser);

    let details = serde_json::json!({"errorType": "x", "reviewTarget": "blk_1"});
    let parsed: MisalignmentErrorDetails = serde_json::from_value(details.clone()).unwrap();
    assert_eq!(parsed.review_target.as_deref(), Some("blk_1"));
    assert_eq!(serde_json::to_value(&parsed).unwrap(), details);

    let phase: MessagePhase = serde_json::from_value(serde_json::json!("partial_answer")).unwrap();
    assert_eq!(phase, MessagePhase::PartialAnswer);
}

/// openai/codex#69839: `browserUse.bypassNetworkSandboxPolicy` in
/// `configRequirements/read`, with explicit `true` and `false` preserved.
#[test]
fn browser_use_bypass_network_sandbox_policy_round_trips() {
    use codex_codes::protocol::BrowserUseRequirements;

    for value in [true, false] {
        let raw = serde_json::json!({"bypassNetworkSandboxPolicy": value});
        let parsed: BrowserUseRequirements = serde_json::from_value(raw.clone()).unwrap();
        assert_eq!(parsed.bypass_network_sandbox_policy, Some(value));
        assert_eq!(serde_json::to_value(&parsed).unwrap(), raw);
    }

    let unset = BrowserUseRequirements::default();
    assert!(serde_json::to_value(&unset)
        .unwrap()
        .get("bypassNetworkSandboxPolicy")
        .is_none());
}

/// `mcpServer/resource/read` forwards optional caller `_meta` (openai/codex#59509).
#[test]
fn mcp_resource_read_params_meta_round_trips() {
    use codex_codes::protocol::McpResourceReadParams;

    let raw = serde_json::json!({
        "_meta": {"traceId": "abc"}, "server": "docs", "uri": "file:///a"
    });
    let p: McpResourceReadParams = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(p.meta.as_ref().unwrap()["traceId"], "abc");
    assert_eq!(serde_json::to_value(&p).unwrap(), raw);

    let bare = McpResourceReadParams {
        server: "docs".into(),
        uri: "file:///a".into(),
        ..Default::default()
    };
    assert!(serde_json::to_value(bare).unwrap().get("_meta").is_none());
}

/// MCP registration scope via `environmentId` (openai/codex#61257).
#[test]
fn mcp_environment_id_round_trips() {
    use codex_codes::protocol::{
        McpServerStatus, McpServerStatusUpdatedNotification, McpServerToolCallParams,
        ThreadItemPayload,
    };

    let raw = serde_json::json!({
        "environmentId": "env_1", "server": "docs", "threadId": "thr_1", "tool": "search"
    });
    let p: McpServerToolCallParams = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(p.environment_id.as_deref(), Some("env_1"));
    assert_eq!(serde_json::to_value(&p).unwrap(), raw);

    let legacy = McpServerToolCallParams {
        server: "docs".into(),
        thread_id: "thr_1".into(),
        tool: "search".into(),
        ..Default::default()
    };
    assert!(serde_json::to_value(legacy)
        .unwrap()
        .get("environmentId")
        .is_none());

    let status = serde_json::json!({
        "authStatus": "unsupported", "environmentId": "env_1", "name": "docs",
        "resourceTemplates": [], "resources": [], "tools": {}
    });
    let s: McpServerStatus = serde_json::from_value(status).unwrap();
    assert_eq!(s.environment_id.as_deref(), Some("env_1"));

    let update = serde_json::json!({
        "environmentId": "env_1", "name": "docs", "status": "ready"
    });
    let u: McpServerStatusUpdatedNotification = serde_json::from_value(update.clone()).unwrap();
    assert_eq!(u.environment_id.as_deref(), Some("env_1"));
    assert_eq!(serde_json::to_value(&u).unwrap(), update);

    let item = serde_json::json!({
        "type": "mcpToolCall", "id": "i1", "arguments": {}, "environmentId": "env_1",
        "server": "docs", "status": "completed", "tool": "search"
    });
    let ThreadItemPayload::McpToolCall { environment_id, .. } =
        serde_json::from_value(item).unwrap()
    else {
        panic!("expected mcpToolCall");
    };
    assert_eq!(environment_id.as_deref(), Some("env_1"));
}

/// Per-server MCP startup duration on status updates (openai/codex#63613).
#[test]
fn mcp_server_status_updated_duration_round_trips() {
    use codex_codes::protocol::McpServerStatusUpdatedNotification;

    let update = serde_json::json!({
        "durationMs": 1234, "name": "docs", "status": "ready"
    });
    let u: McpServerStatusUpdatedNotification = serde_json::from_value(update.clone()).unwrap();
    assert_eq!(u.duration_ms, Some(1234));
    assert_eq!(serde_json::to_value(&u).unwrap(), update);

    let legacy: McpServerStatusUpdatedNotification =
        serde_json::from_value(serde_json::json!({"name": "docs", "status": "starting"})).unwrap();
    assert_eq!(legacy.duration_ms, None);
    assert!(serde_json::to_value(legacy)
        .unwrap()
        .get("durationMs")
        .is_none());
}

/// Full configured HTTP endpoint on MCP server status (openai/codex#65748).
#[test]
fn mcp_server_status_http_url_round_trips() {
    use codex_codes::protocol::McpServerStatus;

    let raw = serde_json::json!({
        "authStatus": "unsupported", "httpOrigin": "https://mcp.example.com",
        "httpUrl": "https://mcp.example.com/v1/mcp?tenant=a", "name": "docs",
        "resourceTemplates": [], "resources": [], "tools": {}
    });
    let s: McpServerStatus = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(
        s.http_url.as_deref(),
        Some("https://mcp.example.com/v1/mcp?tenant=a")
    );
    assert_eq!(serde_json::to_value(&s).unwrap(), raw);

    let stdio: McpServerStatus = serde_json::from_value(serde_json::json!({
        "authStatus": "unsupported", "name": "docs",
        "resourceTemplates": [], "resources": [], "tools": {}
    }))
    .unwrap();
    assert_eq!(stdio.http_url, None);
    assert!(serde_json::to_value(stdio)
        .unwrap()
        .get("httpUrl")
        .is_none());
}

/// `thread/items/list` output deferral (openai/codex#59601).
#[test]
fn thread_items_list_defer_output_round_trips() {
    use codex_codes::protocol::{ThreadItemEntry, ThreadItemOutputDeferral, ThreadItemsListParams};

    let raw = serde_json::json!({
        "deferOutput": {"commandExecution": true},
        "threadId": "thr_1",
        "turnId": "turn_1"
    });
    let p: ThreadItemsListParams = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(
        p.defer_output,
        Some(ThreadItemOutputDeferral {
            command_execution: true
        })
    );
    assert_eq!(serde_json::to_value(&p).unwrap(), raw);

    let stable = serde_json::to_value(ThreadItemOutputDeferral::default()).unwrap();
    assert_eq!(stable, serde_json::json!({}));

    let entry = serde_json::json!({
        "turnId": "turn_1",
        "outputDeferred": true,
        "item": {"type": "contextCompaction", "id": "item_1"}
    });
    let e: ThreadItemEntry = serde_json::from_value(entry).unwrap();
    assert!(e.output_deferred);

    let legacy = serde_json::json!({
        "turnId": "turn_1",
        "item": {"type": "contextCompaction", "id": "item_1"}
    });
    let e: ThreadItemEntry = serde_json::from_value(legacy).unwrap();
    assert!(!e.output_deferred);
    assert!(serde_json::to_value(&e)
        .unwrap()
        .get("outputDeferred")
        .is_none());
}

/// `item/tool/call` advertises an optional result format, and replies may carry
/// content items, structured JSON, or an error message.
#[test]
fn dynamic_tool_call_result_formats() {
    use codex_codes::protocol::{
        DynamicToolCallOutputContentItem, DynamicToolCallParams, DynamicToolCallResponse,
        DynamicToolCallResult, DynamicToolResultFormat,
    };
    use serde_json::json;

    let params: DynamicToolCallParams = serde_json::from_value(json!({
        "arguments": {"q": 1}, "callId": "c", "threadId": "t", "tool": "x", "turnId": "u",
        "supportedResultFormat": "structuredContent"
    }))
    .unwrap();
    assert_eq!(
        params.supported_result_format,
        Some(DynamicToolResultFormat::StructuredContent)
    );
    assert_eq!(
        serde_json::to_value(&params).unwrap()["supportedResultFormat"],
        "structuredContent"
    );
    let legacy: DynamicToolCallParams = serde_json::from_value(json!({
        "arguments": null, "callId": "c", "threadId": "t", "tool": "x", "turnId": "u"
    }))
    .unwrap();
    assert_eq!(legacy.supported_result_format, None);
    assert!(serde_json::to_value(&legacy)
        .unwrap()
        .get("supportedResultFormat")
        .is_none());

    let cases = [
        (
            json!({"contentItems": [{"type": "inputText", "text": "hi"}], "success": true}),
            DynamicToolCallResult::ContentItems(DynamicToolCallResponse {
                content_items: vec![DynamicToolCallOutputContentItem::InputText {
                    text: "hi".into(),
                }],
                success: true,
            }),
        ),
        (
            json!({"structuredContent": {"rows": [1, 2]}, "success": true}),
            DynamicToolCallResult::StructuredContent {
                structured_content: json!({"rows": [1, 2]}),
                success: true,
            },
        ),
        (
            json!({"structuredContent": null, "success": false}),
            DynamicToolCallResult::StructuredContent {
                structured_content: serde_json::Value::Null,
                success: false,
            },
        ),
        (
            json!({"errorMessage": "boom", "success": false}),
            DynamicToolCallResult::Error {
                error_message: "boom".into(),
                success: false,
            },
        ),
    ];
    for (wire, expected) in cases {
        let parsed: DynamicToolCallResult = serde_json::from_value(wire.clone()).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), wire);
    }

    let extended: DynamicToolCallResult =
        serde_json::from_value(json!({"errorMessage": "boom", "success": false, "extra": 1}))
            .unwrap();
    assert!(matches!(extended, DynamicToolCallResult::Error { .. }));

    for bad in [
        json!({"errorMessage": "boom", "success": true}),
        json!({"contentItems": [], "structuredContent": {}, "success": true}),
        json!({"success": true}),
        json!({"contentItems": []}),
    ] {
        assert!(serde_json::from_value::<DynamicToolCallResult>(bad).is_err());
    }
}

/// fileChange payloads carry environment path URIs from openai/codex#69076,
/// and older servers that omit them still parse.
#[test]
fn file_change_payload_environment_path_uris() {
    use codex_codes::protocol::{EnvironmentPathUri, PatchChangeKind as WirePatchChangeKind};
    use serde_json::json;

    let wire = json!({
        "type": "fileChange",
        "id": "patch",
        "status": "inProgress",
        "changes": [{
            "diff": "@@",
            "kind": {
                "type": "update",
                "move_path": "//server/share/new.txt",
                "movePathUri": "env://build//server/share/new.txt"
            },
            "path": "old.txt",
            "pathUri": "env://build/D:/repo/old.txt"
        }]
    });
    let payload: ThreadItemPayload = serde_json::from_value(wire.clone()).unwrap();
    let ThreadItemPayload::FileChange { ref changes, .. } = payload else {
        panic!("expected a fileChange payload");
    };
    assert_eq!(
        changes[0].path_uri,
        Some(EnvironmentPathUri("env://build/D:/repo/old.txt".into()))
    );
    let WirePatchChangeKind::Update {
        ref move_path_uri, ..
    } = changes[0].kind
    else {
        panic!("expected an update change");
    };
    assert_eq!(
        move_path_uri.as_ref().map(|u| u.0.as_str()),
        Some("env://build//server/share/new.txt")
    );
    assert_eq!(serde_json::to_value(&payload).unwrap(), wire);

    let legacy = json!({
        "type": "fileChange",
        "id": "patch",
        "status": "completed",
        "changes": [{"diff": "", "kind": {"type": "update"}, "path": "a.rs"}]
    });
    let parsed: ThreadItemPayload = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(serde_json::to_value(&parsed).unwrap(), legacy);
}

/// Snapshot-only definitions stay unreachable from the protocol: the turn
/// metadata records (and `ThreadImageRef`, openai/codex#69723) hang off
/// `ThreadTurnMetadataPage`, which no request, response or notification
/// references. If upstream wires them into a method, they need modeling.
#[test]
fn turn_metadata_records_are_snapshot_only() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schemas/");
    let v2: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{dir}codex_app_server_protocol.v2.schemas.json"))
            .unwrap(),
    )
    .unwrap();
    let defs = v2["definitions"].as_object().unwrap();
    let referrers = |name: &str| -> Vec<&str> {
        let needle = format!("\"#/definitions/{name}\"");
        let mut found: Vec<&str> = defs
            .iter()
            .filter(|(_, body)| body.to_string().contains(&needle))
            .map(|(key, _)| key.as_str())
            .collect();
        found.sort_unstable();
        found
    };

    assert_eq!(referrers("ThreadImageRef"), ["ThreadTurnMetadataRecord"]);
    assert_eq!(
        referrers("ThreadTurnMetadataRecord"),
        ["ThreadMetadataEntry"]
    );
    assert_eq!(referrers("ThreadMetadataEntry"), ["ThreadTurnMetadataPage"]);
    assert!(referrers("ThreadTurnMetadataPage").is_empty());

    let bundle =
        std::fs::read_to_string(format!("{dir}codex_app_server_protocol.schemas.json")).unwrap();
    assert!(!bundle.contains("/ThreadTurnMetadataPage\""));

    let image_ref = &defs["ThreadImageRef"];
    let mut required: Vec<&str> = image_ref["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    required.sort_unstable();
    assert_eq!(required, ["index", "itemId", "turnId"]);
}

/// The realtime start transport (openai/codex#69889 added the optional
/// `useVoiceBackendObserver` on `existingCall`) is snapshot-only: the
/// experimental `thread/realtime/start` method is absent from the published
/// schema, so nothing references the transport. If upstream wires it into
/// a method, it needs modeling.
#[test]
fn realtime_start_transport_is_snapshot_only() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/schemas/");
    let v2: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{dir}codex_app_server_protocol.v2.schemas.json"))
            .unwrap(),
    )
    .unwrap();
    let defs = v2["definitions"].as_object().unwrap();
    let needle = "\"#/definitions/ThreadRealtimeStartTransport\"";
    assert!(defs.values().all(|body| !body.to_string().contains(needle)));

    let existing_call = defs["ThreadRealtimeStartTransport"]["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|variant| variant["title"] == "ExistingCallThreadRealtimeStartTransport")
        .unwrap();
    assert_eq!(
        existing_call["properties"]["useVoiceBackendObserver"]["type"],
        "boolean"
    );
    assert_eq!(
        existing_call["required"],
        serde_json::json!(["callId", "type"])
    );
}
