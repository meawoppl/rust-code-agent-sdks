# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.169.46] - 2026-12-28

Refresh both schema snapshots from `openai/codex@main` (cfbdbdc). Still
tested against Codex CLI **0.180.0**.

### Added

- `Notification::ModelListChanged` for the new `model/list/changed`
  notification (openai/codex#70606), with `ModelListChangedNotification`
  and the `methods::MODEL_LIST_CHANGED` constant. The server sends it when
  the default provider or its model list changes; repeat `model/list`
  from the first page.
- `PluginSummary::installed_path` (`installedPath`), the absolute path of
  the installed package on the app-server host (openai/codex#70617).

### Notes

- Model catalog: the 15 slugs in the bundled `models.json` on main
  (219674a, unchanged) and the 11 in the live `codex debug models`
  catalog are all in `models.rs`.

## [0.169.45] - 2026-12-23

Re-pin to Codex CLI **0.180.0**; the live tier passes against it. No API
changes: the schema the 0.180.0 binary generates is a subset of the
committed snapshots, which still match `openai/codex@main` (52baeae).

### Notes

- Model catalog: the 13 slugs in the live `codex debug models` catalog and
  the bundled `models.json` on main (219674a, unchanged) are all in
  `models.rs`.

## [0.169.44] - 2026-12-21

Refresh both schema snapshots from `openai/codex@main` (ef93530). Still
tested against Codex CLI **0.179.0**.

### Notes

- openai/codex#69889 added the optional `useVoiceBackendObserver` flag to
  the `existingCall` variant of `ThreadRealtimeStartTransport`. The
  experimental `thread/realtime/start` method is not in the published
  schema and nothing references the transport, so it stays unmodeled.
  This is a snapshot-only change.
- New test `realtime_start_transport_is_snapshot_only` pins that
  reachability and the new field's shape.
- Model catalog: `models.json` on main (219674a, unchanged) lists 15 slugs
  and the live `codex debug models` catalog lists 13. All are in
  `models.rs`.

## [0.169.43] - 2026-12-21

Refresh both schema snapshots from `openai/codex@main` (37c4a20). Still
tested against Codex CLI **0.179.0**.

### Added

- `BrowserUseRequirements::bypass_network_sandbox_policy`
  (`bypassNetworkSandboxPolicy`), the managed browser network-sandbox
  bypass policy that `configRequirements/read` now returns
  (openai/codex#69839). Explicit `true` and `false` both round-trip.
- New test `browser_use_bypass_network_sandbox_policy_round_trips`.

### Notes

- Model catalog: `models.json` on main (219674a, unchanged) lists 15 slugs
  and the live `codex debug models` catalog lists 13. All are in
  `models.rs`.

## [0.169.42] - 2026-12-20

Refresh both schema snapshots from `openai/codex@main` (fe97343, current
main 6fde165). Still tested against Codex CLI **0.179.0**.

### Notes

- openai/codex#69723 added `ThreadImageRef` and the optional `detail` and
  `imageRef` fields on the `steerInlineImage` turn metadata record, plus
  `generationId` and `imageRef` on `generatedImage`. These records hang
  off `ThreadTurnMetadataPage`, which no method references, so they stay
  unmodeled. This is a snapshot-only change.
- New test `turn_metadata_records_are_snapshot_only` pins that
  reachability, so it fails if upstream wires the records into a method.
- Model catalog: `models.json` on main (219674a, unchanged) lists 15 slugs
  and the live `codex debug models` catalog lists 13. All are in
  `models.rs`.

## [0.169.41] - 2026-12-18

Add the hidden GPT-Reserve model from the live Codex catalog. Still tested
against Codex CLI **0.179.0**; both schema snapshots still match
`openai/codex@main` (137c8858bf).

### Added

- `CodexModel::GptReserve` (`gpt-reserve`, "GPT-Reserve"). The catalog
  served to Codex CLI 0.179.0 (`codex debug models`) lists it as hidden and
  gated by the cyber-access program; the bundled `models.json` on main does
  not list it yet.

### Notes

- The live catalog also marks `gpt-5.6-sol` and `gpt-5.6-terra` hidden. The
  enum does not model visibility, so nothing changes for them.

## [0.169.40] - 2026-12-18

Refresh both schema snapshots from `openai/codex@main` (951b67c536). Still
tested against Codex CLI **0.179.0**.

### Added

- Optional `pathUri` on `ThreadItemPayload::ImageView` and
  `ImageGenerationInputImage`, plus `savedPathUri` and `savedPathDisplay`
  on `ThreadItemPayload::ImageGeneration` (openai/codex#69103). Older
  servers omit them, and they are left off the wire when unset.

### Notes

- The experimental `ThreadTurnMetadataRecord` also gained `savedPathUri`;
  it stays unmodeled, so this is a snapshot-only change.
- Model catalog: `codex-rs/models-manager/models.json` on main (951b67c536)
  lists the same 15 slugs, and all of them are in `models.rs`.

## [0.169.39] - 2026-12-18

Refresh both schema snapshots from `openai/codex@main` (19a97c7e7c). Re-pin
the tested Codex CLI to **0.179.0**; the live tier passes against it.

### Added

- `EnvironmentPathUri`, a transparent `env://<registered-id>/<path>` string
  that names the environment a path belongs to (openai/codex#69076).
- Optional `pathUri` on `FileUpdateChange` and `movePathUri` on
  `PatchChangeKind::Update`, in both the protocol types and
  `io::items`. Older servers omit both, and they are left off the wire
  when unset.

### Notes

- Model catalog: `codex-rs/models-manager/models.json` on main (19a97c7e7c)
  lists the same 15 slugs, and all of them are in `models.rs`.

## [0.169.38] - 2026-12-17

Refresh both schema snapshots from `openai/codex@main` (4e9173162c). Still
tested against Codex CLI **0.178.0**.

### Added

- The `account/organizationMessages/dismiss` client request
  (`methods::ACCOUNT_ORGANIZATIONMESSAGES_DISMISS`) with
  `DismissOrganizationMessageParams` (`scopeId`, `messageId`) and an empty
  `DismissOrganizationMessageResponse` (openai/codex#68916).
- `GatewayOrganizationMessageState` (`scopeId`, optional
  `dismissedMessageId`) and an optional `gateway` field on
  `GetWorkspaceMessagesResponse`. It is present only for enrolled gateway
  delivery and is omitted from the wire when unset.
- `resource_attributes` on `OtelRequirements`: custom OTLP resource
  attributes for managed requirements (openai/codex#68881).

### Notes

- Model catalog: `codex-rs/models-manager/models.json` on main (524241f3d8)
  lists the same 15 slugs, and all of them are in `models.rs`.

## [0.169.37] - 2026-12-17

Refresh both schema snapshots from `openai/codex@main` (8751fb7bf2). Still
tested against Codex CLI **0.178.0**.

### Added

- The `MessageFileEnvironment` struct (`environmentId`, optional `cwd`,
  `workspaceRoots`). It records the environment used to resolve file links
  when an assistant message was written; the paths describe the originating
  computer and grant no file access (openai/codex#68845).
- `file_environment` (`fileEnvironment`) on `ThreadItemPayload::AgentMessage`.
  Older history may omit it; it is omitted from the wire when unset.

### Notes

- Model catalog: `codex-rs/models-manager/models.json` on main (8751fb7bf2)
  lists the same 15 slugs, and all of them are in `models.rs`.

## [0.169.36] - 2026-12-17

Refresh both schema snapshots from `openai/codex@main` (16dc7ef1e1). Still
tested against Codex CLI **0.178.0**.

### Added

- The `FunctionCallOutputKind` enum (`toolResult`, `delegation`,
  `automation`). It is the sender's display classification of a tool
  output and grants no authority (openai/codex#68719).
- `TurnToolOutput.kind`. Delegation and automation prompts require string
  output. `None` keeps legacy detection.
- `kind` and `is_steer` (`isSteer`) on `ThreadItemPayload::FunctionCallOutput`.
  A steer delivery to an active turn can be a prompt, but it cannot open the
  turn summary. Both fields are omitted from the wire when unset.

### Notes

- Model catalog: `codex-rs/models-manager/models.json` on main (16dc7ef1e1)
  lists the same 15 slugs, and all of them are in `models.rs`.

## [0.169.35] - 2026-12-16

Re-pin to Codex CLI **0.178.0** (was 0.177.4) and refresh both schema
snapshots from `openai/codex@main` (closes #650).

### Added

- `ConfigRequirements.workspace_announcements` and the new
  `WorkspaceAnnouncement` struct (`id`, `message`, optional `title` and
  `button_label`). These are managed workspace announcements returned by
  `configRequirements/read` in display order (openai/codex#68311, #68341).
- `ConfigReadParams.exclude_origins`, which asks `config/read` for an empty
  `origins` map when only the values are needed (openai/codex#68460).
- `ExperimentalFeatureListParams.names` (filter the catalog before
  pagination) and `.compact`, plus `ExperimentalFeatureListResponse.states`
  and the new untagged `ExperimentalFeatureState` enum. A compact row is a
  `[name, stage, enabled, defaultEnabled]` tuple, or the full
  `ExperimentalFeature` record when it has display text (openai/codex#68467).

### Notes

- Compared with 0.177.4, the 0.178.0 `generate-json-schema` output adds 21
  defs and changes 6, all of which the main snapshot already had. 0.178.0
  does not yet send `workspaceAnnouncements`, `excludeOrigins` or the
  compact feature-list fields. Those are only on main.
- Model catalog: the 0.178.0 binary bundles the same 15 slugs, and
  `codex-rs/models-manager/models.json` on main (58c431d) adds none. All of
  them are in `models.rs`, so it is unchanged.

## [0.169.34] - 2026-12-15

Re-pin to Codex CLI **0.177.4** (was 0.177.3) and refresh the v1 schema
snapshot from `openai/codex@main` (closes #647). No wire-shape changes.

### Changed

- `CommandExecutionRequestApprovalParams.approval_id` now has a doc comment
  that mirrors upstream. Since openai/codex#67933, a sandbox retry outside
  the sandbox needs a fresh approval. That retry keeps the same `item_id`
  and gets its own `approval_id`. Only the initial command approval sends
  `None`. The snapshot diff changes only this description.

### Notes

- The `generate-json-schema` output of 0.177.3 and 0.177.4 is byte-identical
  (`diff -r`).
- Model catalog: the 0.177.4 binary bundles the same 15 slugs as 0.177.3,
  and `codex-rs/models-manager/models.json` on main (51be6bf) adds none. All
  of them are in `models.rs`, so it is unchanged.

## [0.169.33] - 2026-12-12

Re-pin to Codex CLI **0.177.3** (was 0.177.1), published on npm just after
the nightly drift run. No wire changes.

### Notes

- The `generate-json-schema` output of 0.177.1 and 0.177.3 is byte-identical
  (`diff -r`), and `check_codex_schema_drift.py` against `openai/codex@main`
  is clean.
- Model catalog: the 0.177.3 binary bundles 15 slugs. Compared with 0.177.1,
  it adds `gpt-6.3-astra`, which 0.169.32 already models as
  `CodexModel::Gpt63Astra`. All 15 slugs are in `models.rs`, so it is
  unchanged.

## [0.169.32] - 2026-12-11

Still tested against Codex CLI **0.177.1** (latest on npm).

### Added

- **Breaking:** `CodexModel::Gpt63Astra` (`gpt-6.3-astra`, "GPT-6.3-Astra",
  272k context), from the bundled model catalog (openai/codex#67276). It is
  now the catalog's top model, and `gpt-6.2-astra` is described as
  previous generation. Exhaustive `match`es on `CodexModel` need a new arm.

### Notes

- Schema snapshots refreshed at openai/codex@5fdd47d. The only change is
  the `ThreadTurnsListResponse.itemsRevision` description: the revision is
  now also returned on eligible local experimental `summary` pages
  (openai/codex#67279). The rustdoc on `items_revision` is updated to match.
  No wire shape changed.
- Model catalog: the bundled `models.json` at 219674a lists 15 slugs. All
  are modeled now. The authenticated server-side catalog was not checked.

## [0.169.31] - 2026-12-10

Tested against Codex CLI **0.177.1** (was 0.175.0). The 0.177.0 and
0.177.1 release schemas are identical, and both are a subset of the main
snapshot below.

### Added

- `CodexErrorInfo::GatewaySpendLimitExceeded` (wire
  `gatewaySpendLimitExceeded`, openai/codex#66999): the spend limit of the
  gateway the request went through was reached.

### Notes

- Schema snapshots refreshed at openai/codex@84177a7.
  `ThreadTurnMetadataRecord` gained tool-card records (`ThreadTurnToolCard`
  with `ToolSurface`, the `Automation*`, `Browser*`, `ComputerUseApp`,
  `Site*` and `WebMcpCall*` card bodies, openai/codex#66924 and #66947).
  The record still only backs experimental, unmodeled methods.
- `AccountSessionWorkspace` gained `isDeactivated`,
  `isFedrampCompliantWorkspace` and `canAccessWithSession`
  (openai/codex#67029). `AccountSession` is not modeled, so nothing else
  changes shape.
- The bundled `models.json` at 84177a7 lists the same 14 slugs, all
  already modeled in `CodexModel`. The authenticated server-side catalog
  was not checked.

## [0.169.30] - 2026-12-10

### Added

- `ThreadResumeResponse::items_revision` and
  `ThreadTurnsListResponse::items_revision` (`itemsRevision`,
  openai/codex#66798): an opaque revision of the thread's persisted items,
  so clients can reuse item pages across `thread/resume` when all three
  reads report the same non-null revision.

### Notes

- Schema snapshots refreshed at openai/codex@e03a040.
  `ThreadTurnMetadataRecord` gained an `mcpToolCall` record (carrying the
  new `ThreadTurnMetadataExternalResource`,
  `ThreadTurnMetadataResourceActivity`, `ThreadTurnProviderCredit` and
  `ThreadTurnProviderIcon`, openai/codex#66812). The record still only
  backs experimental, unmodeled methods, so nothing else changes shape.
- The tested Codex CLI stays at 0.175.0 (latest release; the changes are
  main-only). The bundled `models.json` at e03a040 lists the same 14
  slugs, all already modeled in `CodexModel`. The authenticated
  server-side catalog was not checked.

## [0.169.29] - 2026-12-09

### Notes

- Schema snapshots refreshed at openai/codex@4a5f635. Nothing modeled
  changes shape: `ThreadTurnMetadataRecord` gained `agent` (carrying the
  new `ThreadTurnAgentActivity` union of `lifecycle`, `collaboration` and
  `participant` subagent activity, openai/codex#66678), unit `command`,
  `reasoning` and `commentary` records (openai/codex#66656),
  `generatedImage` (openai/codex#66631), and `fileEdits` (carrying the new
  `ThreadTurnMetadataFileEdit`, openai/codex#66758). The record still only
  backs the experimental `thread/metadata/list` method and the
  experimental turn `metadata` page, neither of which is modeled.
- `ConfiguredHookHandler` command and MCP-tool handlers gained an opt-in
  `includeWorkspaceRoots` flag (openai/codex#66725). The handler is only
  reachable from `ManagedHooksRequirements`, which no message references,
  so nothing modeled changes.
- The tested Codex CLI stays at 0.175.0 (latest release; the changes are
  main-only). The bundled `models.json` at 4a5f635 lists the same 14
  slugs, all already modeled in `CodexModel`. The authenticated
  server-side catalog was not checked.

## [0.169.28] - 2026-12-09

### Notes

- Schema snapshots refreshed at openai/codex@de9e759. Nothing modeled
  changes shape: `ThreadTurnMetadataRecord` gained `steer`,
  `steerInlineImage` and `attachment` record variants
  (openai/codex#66597). The record only backs the experimental
  `thread/metadata/list` method and the experimental turn `metadata`
  page, neither of which is modeled.
- The tested Codex CLI stays at 0.175.0 (latest release; the change is
  main-only). The bundled `models.json` at main lists 14 slugs, all
  already modeled in `CodexModel`. The authenticated server-side catalog
  was not checked.

## [0.169.27] - 2026-12-08

### Added

- **Breaking:** `OtelExporter` gains `Gateway` (wire `"gateway"`), which
  exports binary OTLP/HTTP to the managed inference gateway using its
  saved OAuth login (openai/codex#66513). The enum is exhaustive, so
  downstream `match` arms need updating.

### Notes

- Schema snapshots refreshed at openai/codex@ffa343f.
- Tested Codex CLI bumped from 0.174.0 to 0.175.0. The 0.175.0 release
  schema is a subset of the main snapshot: relative to 0.174.0 it adds
  `thread/sample/textDelta`, `SpendControlUnit`,
  `GetAccountRateLimitsParams.threadId` and `ConfigRequirements.allowLocal`,
  all already modeled. `Gateway` is main-only so far.
- The bundled `models.json` at ffa343f lists the same 14 slugs, all
  already modeled in `CodexModel`. The authenticated server-side catalog
  was not checked.

## [0.169.26] - 2026-12-08

### Notes

- Schema snapshots refreshed at openai/codex@342ed2d. Nothing in the
  published wire schema changed shape, so no types change:
  - `ThreadTurnsListResponse.data` now references `ThreadTurnsListTurn`
    upstream, which is `Turn` flattened plus an `#[experimental]`
    `metadata` page. The published schema strips that field, so the
    stable wire shape matches `Turn` and `data` stays `Vec<Turn>`. The
    new `ThreadMetadataEntry`, `ThreadTurnMetadataPage`,
    `ThreadTurnMetadataRecord` and `ThreadTurnSearchLink` definitions
    back the metadata page and the experimental `thread/metadata/list`
    method, neither of which is modeled (openai/codex#66420).
  - `DynamicToolSpec` and `DynamicToolNamespaceTool` gained an optional
    `outputSchema` (openai/codex#66371). Both definitions are
    unreferenced in the published schema (they back the experimental
    `dynamicTools` field), so nothing is modeled.
- The tested Codex CLI stays at 0.174.0 (latest release; both changes
  are main-only). The bundled `models.json` at main lists 14 slugs, all
  already modeled in `CodexModel`. The authenticated server-side catalog
  was not checked.

## [0.169.25] - 2026-12-08

### Added

- **Breaking:** `PlanType` gains `Hc_consumption`, `Law` and `Finserv`
  for Enterprise consumption plans (openai/codex#66340). The enum is
  exhaustive, so downstream `match` arms need updating.

### Notes

- Schema snapshots refreshed at openai/codex@e95ce11. `PlanType` is the
  only changed definition. The tested Codex CLI stays at 0.174.0 (latest
  release; the change is main-only). The bundled `models.json` at main
  lists 14 slugs, all already modeled in `CodexModel`. The authenticated
  server-side catalog was not checked.

## [0.169.24] - 2026-12-07

### Changed

- **Breaking:** `ImageGenerationInputImage::path` is now
  `LegacyAppPathString` (was `AbsolutePathBuf`). Upstream now reports the
  path as it appears on the source computer rather than a validated local
  absolute path (openai/codex#66311). The wire value is still a plain
  string.

### Notes

- Schema snapshots refreshed at openai/codex@e1bf98a. Upstream added
  `AccountVoiceSettingsReadParams` and optional
  `accent`/`description`/`previewUrl` on `AccountVoiceOption`
  (openai/codex#66252). No method references either definition yet, so
  nothing is modeled. The tested Codex CLI stays at 0.174.0 (latest
  release; both changes are main-only). The bundled `models.json` at main
  lists 14 slugs, all already modeled in `CodexModel`. The authenticated
  server-side catalog was not checked.

## [0.169.23] - 2026-12-07

### Added

- `Turn::client_turn_id` (`clientTurnId`, `Option<String>`): the opaque
  identifier the caller supplied when starting the turn, echoed in
  notifications and thread history. Older servers omit the field
  (openai/codex#66236). Schema snapshots refreshed at openai/codex@2a5bde7.
  The tested Codex CLI stays at 0.174.0 (latest release; #66236 is
  main-only). The bundled `models.json` at main lists 14 slugs, all already
  modeled in `CodexModel`. The authenticated server-side catalog was not
  checked.

## [0.169.22] - 2026-12-05

### Added

- `ConfigRequirements::allowed_model_providers` (`allowedModelProviders`,
  `Option<Vec<String>>`): the inference provider IDs that managed policy
  permits. An empty list permits no inference, and older servers omit the
  field (openai/codex#65776). Schema snapshots refreshed at
  openai/codex@363d8bc. The tested Codex CLI stays at 0.174.0 (latest
  release; #65776 is main-only). The bundled `models.json` at main lists 14
  slugs, all already modeled in `CodexModel`. The authenticated server-side
  catalog was not checked.

## [0.169.21] - 2026-12-04

### Added

- `McpServerStatus::http_url` (`httpUrl`, `Option<String>`): the full
  configured HTTP endpoint URL for an MCP server, including path and query;
  `None` for stdio servers and absent on older servers (openai/codex#65748).
  Upstream wraps it in a debug-redacting `RedactedString`. On the wire it is
  a plain string. Schema snapshots refreshed at openai/codex@b77175f. The
  tested Codex CLI stays at 0.174.0 (latest release; #65748 is main-only).
  The bundled `models.json` at main lists 14 slugs, all already modeled in
  `CodexModel`. The authenticated server-side catalog was not checked.

## [0.169.20] - 2026-12-03

### Changed

- `McpElicitationNumberSchema::{minimum, maximum, default}` are now
  `Option<serde_json::Number>` instead of `Option<f64>`, so large integer
  bounds and defaults (e.g. `9_007_199_254_740_993`) round-trip exactly
  instead of being rounded through `f64` (openai/codex#65600). Code that
  builds or reads these fields must convert via `serde_json::Number`
  (`Number::from(3)`, `Number::from_f64(1.5)`, `.as_f64()`). Schema snapshots
  refreshed at openai/codex@b5b9123.
- Re-pinned the tested Codex CLI to 0.174.0. Its `generate-json-schema`
  output is a strict subset of the tracked `openai/codex@main` snapshot (no
  release-only definitions or properties); #65600 is not in the release yet.
  The bundled `models.json` at `rust-v0.174.0` and at main lists 14 slugs,
  all already modeled in `CodexModel`. The authenticated server-side catalog
  was not checked.

## [0.169.19] - 2026-12-03

### Added

- `ConfigRequirements::allow_local` (`allowLocal`, `Option<bool>`): whether
  managed requirements allow local Codex sessions. Upstream defaults it to
  `true`, including when an older server omits the field, so callers should
  read `None` as allowed (openai/codex#65353). Schema snapshots refreshed at
  openai/codex@c32c14c. The tested CLI stays at 0.173.0. The `models.json`
  catalog at that commit lists 14 slugs, all already modeled in
  `CodexModel`.

## [0.169.18] - 2026-12-02

### Changed

- Refreshed the schema snapshots for openai/codex#65236: when
  `approvalsReviewer` is unset, eligible OpenAI sessions (OpenAI provider,
  `guardian_approval` enabled, workspace-write permissions, `on-request` or
  `granular` approval policy) now default to `auto_review` instead of `user`.
  This is a description-only schema change with no wire or type changes.
  `ApprovalsReviewer` now carries a doc comment that describes the new default.
  Upstream has shipped this only in `rust-v0.175.0-alpha.*`; the tested CLI
  stays at 0.173.0. The `models.json` catalog at openai/codex@1396b2e lists 14
  slugs, all already modeled in `CodexModel`.

## [0.169.17] - 2026-12-02

### Added

- `Notification::ThreadSampleTextDelta` (`thread/sample/textDelta`,
  experimental) with `ThreadSampleTextDeltaNotification { request_id, delta }`:
  provisional assistant text streamed for an in-flight `thread/sample`
  request. The final RPC response decides whether the sample is usable
  (openai/codex#65167).
- `GetAccountRateLimitsParams.thread_id` (`threadId`, optional): read rate
  limits through a loaded thread's provider instead of the default provider.
- `SpendControlLimitSnapshot.unit` with the new `SpendControlUnit` enum
  (`credit` | `usd`, defaulting to `credit` for older servers that omit it).
  `limit` may now be `"unlimited"` (openai/codex#65193).

### Changed

- `GetAccountRateLimitsParams` struct literals now need `thread_id`.

## [0.169.16] - 2026-12-02

### Changed

- Re-pinned the tested Codex CLI to 0.173.0. Its `generate-json-schema`
  output is a strict subset of the tracked `openai/codex@main` snapshot (no
  release-only definitions or properties; main only adds optional fields such
  as `PromptWellbeingResult`, `AccountVoiceOption`,
  `ListMcpServerStatusParams.connectorId`,
  `McpServerStatusUpdatedNotification.durationMs` and
  `ConfiguredHookHandler.additionalContextLimit`), so no type changes were
  needed. The bundled `models.json` at `rust-v0.173.0` lists 14 slugs, all
  already modeled in `CodexModel`.

## [0.169.15] - 2026-11-28

### Added

- `ListMcpServerStatusParams.connector_id` (`connectorId`, optional): limits
  `mcpServerStatus/list` tool inventories to tools whose `_meta.connector_id`
  or `_meta.connectorId` matches. Selected servers with no matching tools
  still appear on the page (openai/codex#64527).

### Changed

- Re-snapshotted the Codex app-server schemas against `openai/codex@main`.

## [0.169.14] - 2026-11-25

### Added

- `AgentMessageModeration.prompt_wellbeing_results`
  (`promptWellbeingResults`, optional) and the new `PromptWellbeingResult`
  type (`inputItemId`, `scores`, `labels`): per-input wellbeing scores carried
  through answer moderation (openai/codex#63886). `scores` values are kept as
  `serde_json::Number` to mirror upstream and preserve `Eq`.

### Changed

- Re-snapshotted the Codex app-server schemas against `openai/codex@main`.
  `McpToolConfiguredHookHandler.additionalContextLimit` (openai/codex#63922)
  only appears under `ManagedHooksRequirements`, which the crate does not
  model, so it is snapshot-only; the `HookMetadata` change is doc text only.

## [0.169.13] - 2026-11-24

### Added

- `DynamicToolCallParams.supported_result_format` (`supportedResultFormat`,
  optional): the reply format the runtime serving an `item/tool/call` accepts,
  via the new `DynamicToolResultFormat` enum (`structuredContent`)
  (openai/codex#63766). Older servers omit it.
- `DynamicToolCallResult`: the full `item/tool/call` reply union — content
  items (`DynamicToolCallResponse`), `structuredContent` JSON, or an
  `errorMessage` with `success: false`. Deserialization mirrors upstream:
  exactly one result field must be present and unknown fields are ignored.

`AccountVoiceOption` (openai/codex#63810) is not modeled: it backs the
`#[experimental]` `account/voiceSettings/{read,write}` methods, whose
params/responses are stripped from the published schema.

Snapshot refreshed against `openai/codex@main` (`3f65e9f131`). Bundled model
catalog re-checked (`models-manager/models.json` @ `3f65e9f131`): no new
slugs, all 14 modeled.

## [0.169.12] - 2026-11-24

### Added

- `McpServerStatusUpdatedNotification.duration_ms` (`durationMs`, optional
  `u64`): elapsed startup time for a measured MCP server startup attempt
  (openai/codex#63613). Older servers omit it.

Snapshot refreshed against `openai/codex@main` (`20c7f26cd2`). Closes #591.
Bundled model catalog re-checked (`models-manager/models.json` @
`20c7f26cd2`): no new slugs, all modeled.

## [0.169.11] - 2026-11-23

Pin-only release: tested against Codex CLI **0.172.0**. No crate types
changed. The snapshot still matches `openai/codex@main` (`1985925638`).
The 0.172.0 release schema is a subset of that snapshot: its only
differences are shapes main has already moved past (`Config.client_search_provider`
and `WebSearchProvider` are still present; `GatewayOAuthLoginParams.target`
and `FsGetMetadataResponse.sizeBytes` are not yet there). Bundled model
catalog re-checked (`models-manager/models.json` @ `1985925638`): no new
slugs, all 14 modeled.

## [0.169.10] - 2026-11-20

Tracks `openai/codex@main` schema drift (snapshot pinned at `e3a398d3e4`).
Still tested against Codex CLI 0.171.0; none of these shapes are in the
0.171.0 release schema yet. Bundled model catalog re-checked
(`models-manager/models.json` @ `e3a398d3e4`): no new slugs, all 14 modeled.

### Added

- `GatewayOAuthTarget` (`kind`-tagged, currently only `configServer`) and
  `GatewayOAuthLoginParams.target`: an explicit service to authorize on the
  dedicated `codex app-server --startup-oauth` connection, mutually exclusive
  with `model_provider` (openai/codex#62859). **Breaking** for code
  constructing `GatewayOAuthLoginParams` with an exhaustive struct literal.
- `StartupGatewayOAuthChangedNotification` (`target`, `status`, `auth_url`;
  `Debug` redacts the URL): the browser handoff sent as
  `account/gatewayOAuth/changed` params on the `--startup-oauth` connection
  only. The regular app-server stream keeps `GatewayOAuthChangedNotification`
  for that method, so no `Notification` variant was added.
- `ThreadItemPayload::ImageGeneration.image_metadata` (wire `imageMetadata`):
  free-form per-image metadata from the image backend, omitted when empty
  (openai/codex#62871). **Breaking** for code constructing or exhaustively
  destructuring the variant without `..`.

## [0.169.9] - 2026-11-20

Tracks `openai/codex@main` schema drift (snapshot pinned at `df6064096a`).
Still tested against Codex CLI 0.171.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `df6064096a`): no new slugs, all 14 modeled.

### Removed

- `Config.client_search_provider` and the `WebSearchProvider` enum: upstream
  dropped model-selected Search MCP routing (openai/codex#62808). A server
  that still sends the key now lands in `Config.additional`. **Breaking**
  for code reading the field or naming the enum.

### Changed

- Schema snapshot only: `ConfiguredHookHandler` command and `mcp_tool`
  handlers gained an optional `onFailure` (`ConfiguredHookFailurePolicy`:
  `continue` | `block`) (openai/codex#62831). The crate does not model
  `ConfiguredHookHandler`, so no type changes.

## [0.169.8] - 2026-11-19

Tracks `openai/codex@main` schema drift (snapshot pinned at `a0a30c40e8`).
Now tested against Codex CLI 0.171.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `a0a30c40e8`): no new slugs.

### Added

- `FsGetMetadataResponse.size_bytes` (wire `sizeBytes`): `fs/getMetadata`
  now reports the size of regular files, `None` for directories, other
  non-regular paths, and older servers that omit it (openai/codex#62653).
  **Breaking** for code constructing `FsGetMetadataResponse` with a struct
  literal.

## [0.169.7] - 2026-11-19

Tracks `openai/codex@main` schema drift (snapshot pinned at `dabe0643a4`).
Still tested against Codex CLI 0.170.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `dabe0643a4`): no new slugs.

### Added

- `ModelAccessPrograms.daybreak_availability` (wire `daybreakAvailability`)
  and the `DaybreakAvailability` enum (`available`, `enrollmentRequired`,
  `unavailableForModel`, `default`): `model/list` now reports whether a
  caller must enroll in Daybreak or the model does not support it
  (openai/codex#62499). Missing or unrecognized values decode as
  `DaybreakAvailability::Default`, matching upstream. **Breaking** for code
  constructing `ModelAccessPrograms` with a struct literal.

## [0.169.6] - 2026-11-18

Tracks `openai/codex@main` schema drift (snapshot pinned at `333ea31947`).
Still tested against Codex CLI 0.170.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `333ea31947`): no new slugs.

### Added

- `CodexErrorInfo::ApiKeySpendLimitExceeded`, `ProjectSpendLimitExceeded`
  and `OrganizationSpendLimitExceeded` (wire `apiKeySpendLimitExceeded`,
  `projectSpendLimitExceeded`, `organizationSpendLimitExceeded`): API spend
  limit errors are now reported by scope (openai/codex#62329). These codes
  previously decoded as `CodexErrorInfo::Other`. **Breaking** for exhaustive
  matches on `CodexErrorInfo`.

### Notes

- Snapshot-only: `AppToolConfig.approvals_reviewer` (openai/codex#62360,
  per-tool approval reviewers for Codex apps). The crate does not model
  the app-tool config tree.

## [0.169.5] - 2026-11-18

Tracks `openai/codex@main` schema drift (snapshot pinned at `29cb67623c`).
Still tested against Codex CLI 0.170.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `6c0cee502d`): no new slugs.

### Added

- `ThreadRealtimeSessionInputReason` (`chunk` | `sessionEnd`), carried by
  the new `ThreadRealtimeItemDetail::SessionInputSaved` variant
  (openai/codex#62251).

### Changed

- **Breaking (experimental realtime API):**
  `ThreadRealtimeItemDetail::SessionEndInputSaved` (wire
  `sessionEndInputSaved`) is replaced by `SessionInputSaved` (wire
  `sessionInputSaved`) with a required `reason` field, matching upstream.
  Saved transcript chunks now produce this item too, not only input that was
  still pending at session end.

## [0.169.4] - 2026-11-18

Tracks `openai/codex@main` schema drift (snapshot pinned at `ca21fe65d1`).
Still tested against Codex CLI 0.170.0. Bundled model catalog re-checked
(`models-manager/models.json` @ `6c0cee502d`): no new slugs.

### Added

- `provider_id` (`Option<BedrockProviderId>`, wire `providerId`) on
  `LoginAccountParams::AmazonBedrock` and
  `LoginAccountParams::AmazonBedrockAccessKeys`, selecting Bedrock Runtime
  vs. Bedrock Mantle (the default when omitted) at login
  (openai/codex#62222). **Breaking** for code that constructs these
  variants with struct literals.

## [0.169.3] - 2026-11-17

Tracks `openai/codex@main` schema drift (snapshot pinned at `1b84166252`).
Re-pinned to Codex CLI **0.170.0** (from 0.169.0); the live integration
suite passes against it. The 0.170.0 release's `generate-json-schema` output
is a subset of the `main` snapshot (the only release-only field is the
already-removed `Project.position`).

### Added

- `Notification::ThreadSearchPartial` (`thread/search/partial`, experimental)
  with `ThreadSearchPartialNotification` and `ThreadSearchResult`, plus the
  `methods::THREAD_SEARCH_PARTIAL` constant: best-effort incremental result
  batches for `thread/search/stream`, matched by `requestId`
  (openai/codex#62132). The `thread/search/stream` and
  `thread/search/stream/cancel` client requests are `#[experimental]` and
  absent from the published schema, so they are not modeled.
  **Breaking** for exhaustive `match`es on `Notification`.
- `AccountUpdatedNotification::reason` (`Option<AccountUpdateReason>`) and
  the `AccountUpdateReason` enum (`workspaceRoutingReady`, with unknown
  values decoding to `Unknown`), set when initial workspace routing
  discovery completes (openai/codex#62145).
- `CodexErrorInfo::BioPolicy` (`bioPolicy`); previously decoded as
  `CodexErrorInfo::Other` (openai/codex#62176). **Breaking** for exhaustive
  `match`es on `CodexErrorInfo`.

## [0.169.2] - 2026-11-17

Tracks `openai/codex@main` schema drift (snapshot pinned at `8fca6ffb92`).
Still tested against Codex CLI 0.169.0.

### Added

- `OtelRequirements::headers_helper` (`Option<String>`) and
  `OtelRequirements::headers_helper_refresh_interval_ms`
  (`Option<NonZeroU64>`): managed OTLP HTTP header helpers set by local
  system/MDM requirements (openai/codex#62110).
- `CodexModel::Gpt62Sol` (`gpt-6.2-sol`) and `CodexModel::Gpt62Astra`
  (`gpt-6.2-astra`), from the bundled model catalog (openai/codex#62106).
  **Breaking** for exhaustive `match`es on `CodexModel`; these slugs
  previously decoded as `CodexModel::Custom`.

## [0.169.1] - 2026-11-16

Tracks `openai/codex@main` schema drift (snapshot pinned at `75fc67e8f4`).
Still tested against Codex CLI 0.169.0.

### Removed

- `Project::position`. Upstream no longer exposes numeric project positions;
  clients should use the order `project/list` returns, and
  `beforeProjectId` places a moved project before another (or appends it
  when omitted/null). `ProjectSortKey::Position` is unchanged
  (openai/codex#61771).

## [0.169.0] - 2026-11-14

Re-pin to Codex CLI **0.169.0** (from 0.167.2). The release's
`generate-json-schema` output is a subset of the `openai/codex@main` snapshot
the crate tracks, apart from the old flat `AgentMessageDisplay` fields that
main has since restructured (already modeled in the main shape). The 12
`models.json` slugs are the same at `rust-v0.169.0` and on main, and all are
modeled. The live suite passes against 0.169.0.

Tracks `openai/codex@main` schema drift (snapshot pinned at `05229d1874`).

### Added

- `methods::MODELPROVIDER_DEFAULT_SET` (`modelProvider/default/set`) and
  `ModelProviderDefaultSetParams { provider_id }`, which pick the configured
  provider used by new threads and unscoped model lists. The response is the
  existing `ConfigWriteResponse` (openai/codex#61397).
- `ThreadListParams::included_thread_ids` (wire `includedThreadIds`): restrict
  `thread/list` to up to 100 thread IDs before pagination; an empty list
  matches nothing (openai/codex#61446).
- `ThreadRealtimeItem::observed_at_ms` (wire `observedAtMs`), plus three new
  `ThreadRealtimeItemDetail` variants: `Frame { channels }`,
  `TurnInputAccepted { handoff_id, turn_id, mode, source_event_ids,
  input_item_id, input }`, and `SessionEndInputSaved { source_event_ids,
  input_item_id, input }`. New supporting types: `ThreadRealtimeFrameChannels`,
  `ThreadRealtimeVoiceTranscript`, `ThreadRealtimeHandoffMode`
  (openai/codex#61473).
- `ThreadRealtimeEntry`, `ThreadRealtimeOrder`, and `ThreadRealtimeCoverage`,
  the persisted realtime-history types from openai/codex#61480. Their
  `thread/realtime/list` method is `#[experimental]` upstream and absent from
  the stable schema, so it has no `methods` constant here.

### Notes

- The Codex CLI 0.169.0 release schema is a subset of this snapshot, except
  for the pre-#60904 flat `AgentMessageDisplay` fields it still emits. This
  crate already models `AgentMessageDisplay` in its `main` shape.

## [0.167.8] - 2026-11-13

Tracks `openai/codex@main` schema drift (snapshot pinned at `69231e119b`).
The tested pin stays at Codex CLI **0.167.2**.

### Added

- `environment_id: Option<String>` (wire `environmentId`), the MCP
  registration scope from openai/codex#61257, on `ListMcpServerStatusParams`,
  `McpResourceReadParams`, `McpServerOauthLoginParams`,
  `McpServerToolCallParams`, `McpServerStatus`,
  `McpServerStatusUpdatedNotification`, and the
  `ThreadItemPayload::McpToolCall` variant. Omitting it keeps the legacy
  name-only server selection.

### Notes

- The v1 `McpServerElicitationRequestParams` also gained `environmentId`.
  It isn't modeled because the crate's `mode`-tagged enum already leaves out
  the request's outer `serverName`/`threadId`/`turnId` fields.
- Model catalog: `codex-rs/models-manager/models.json` at `69231e119b`
  (fetched 2026-11-13) has no slugs missing from `CodexModel`.

## [0.167.7] - 2026-11-12

Re-pins to Codex CLI **0.167.2**. Its `generate-json-schema` output is
byte-identical to 0.167.1's, and the `models.json` catalog (12 slugs) is
unchanged, so there are no type changes.

### Changed

- Tested Codex CLI version: 0.167.1 → 0.167.2.

## [0.167.6] - 2026-11-11

Tracks `openai/codex@main` schema drift (snapshot pinned at `b75ec48a2c`).
The tested pin stays at Codex CLI **0.167.1**.

### Added

- `AgentMessageDisplayVersion` (wire value `1`; other versions are rejected),
  `AnswerAnnotation`, `HelplineSubject`, `TrustedContacts`,
  `AnswerReplacement`, and `BlockReason`: the typed pieces of the versioned
  answer-display contract (openai/codex#60904).

### Changed

- **Breaking:** `AgentMessageDisplay` is now an enum tagged by `mode`
  (`Show { version, annotation, trusted_contacts }`,
  `Hide { version, replacement }`, `Block { version, reason }`) instead of a
  struct with free-form `action`, `block_type`, `cyber_trusted_access`, and
  `check_trusted_contacts` fields, matching upstream's wire change. Map
  `action: "block"` + `block_type: "cyber"` + `cyber_trusted_access` to
  `Block { reason: BlockReason::Cyber { trusted_access } }`, and
  `check_trusted_contacts` to `Show { trusted_contacts: TrustedContacts::Check }`.

## [0.167.5] - 2026-11-11

Re-pins the tested Codex CLI to **0.167.1** (its app-server schema is
byte-identical to 0.167.0's) and tracks `openai/codex@main` schema drift
(snapshot pinned at `9018f3a3b0`).

### Added

- `AudioReference` (untagged `Inline { audio_url }` / `File { file_id }`):
  tool-output audio can now name a file uploaded to the Responses API
  instead of inlining the audio data (openai/codex#60735). Mirrors the
  existing `ImageReference`.

### Changed

- **Breaking:** `FunctionCallOutputContentItem::InputAudio` now holds a
  flattened `audio: AudioReference` instead of `audio_url: String`. The wire
  shape for inline audio is unchanged. Build `InputAudio { audio:
  AudioReference::Inline { audio_url } }` where you previously built
  `InputAudio { audio_url }`.

## [0.167.4] - 2026-11-09

Tracks `openai/codex@main` schema drift (snapshot pinned at
`0811df3976`). The tested pin stays at Codex CLI **0.167.0**.

### Added

- `CodexErrorInfo::InferenceHookDenied` (`inferenceHookDenied`): the
  workspace's inference hook explicitly denied the request, so the turn fails
  terminally (openai/codex#60511). It previously decoded as `Other`.
- Gateway OAuth device authorization (openai/codex#60486):
  - `GatewayOAuthReadResponse.supports_device_auth` (defaults to `false`).
  - `GatewayOAuthLoginParams.device_auth` (written only when `true`).
  - `GatewayOAuthLoginResponse.prompt: Option<GatewayOAuthPrompt>`, where the
    new `GatewayOAuthPrompt { login_id, user_code, verification_url }`
    redacts the code and URL from its `Debug` output, as upstream does.
  - `GatewayOAuthChangedNotification.login_id`, which identifies the completed
    device login.

### Breaking

- `GatewayOAuthLoginParams` gains a field, and `GatewayOAuthLoginResponse` is no
  longer an empty struct. Struct literals need `..Default::default()`. Exhaustive
  matches on `CodexErrorInfo` need the new arm.

## [0.167.3] - 2026-11-09

Client-side fixes; no schema change. The tested pin stays at Codex CLI
**0.167.0**.

### Added

- `Error::JsonRpc` now carries the server's structured `data` payload
  (`data: Option<Value>`) instead of dropping it, on both the sync and async
  clients. New helpers: `Error::jsonrpc_data()` for the raw value, and
  `Error::model_provider_error()`, which decodes a `ModelProviderError`
  (`modelProviderMismatch` / `modelProviderNotConfigured` /
  `modelProviderPolicyConflict`). The app-server attaches one when a thread's
  stored model provider can't be used, e.g. on `thread/resume`. Also adds
  `From<JsonRpcErrorData> for Error`.
- `AsyncClient::account_usage_read_with(&GetAccountTokenUsageParams)`: set
  `thread_id` to read one thread's estimated usage (`thread_usage`, including
  `native_usage_usd_micros`). `account_usage_read()` is unchanged and still
  sends `{}`.

### Breaking

- `Error::JsonRpc` gains a `data` field. Patterns that name its fields
  without `..`, and code that constructs it, need updating.

## [0.167.2] - 2026-11-07

Model the `openai/codex@main` (`202b590e84`) app-server schema drift. The
tested pin stays at Codex CLI **0.167.0**.

### Added

- `AgentMessageModeration.display: Option<AgentMessageDisplay>`
  (openai/codex#60172): a presentation instruction for Chat to apply when
  recovering a moderated answer from history. `AgentMessageDisplay` carries
  `action` (free-form; unknown actions are left to the producing client) plus
  optional `block_type`, `cyber_trusted_access` and `check_trusted_contacts`.

### Changed

- `AgentMessageModeration` no longer derives `Copy` (it now holds a
  `String`-bearing field). Struct literals need `display: None`.

## [0.167.1] - 2026-11-07

Model the `openai/codex@main` (`33b3f80a09`) app-server schema drift. The
tested pin stays at Codex CLI **0.167.0**.

### Added

- `account/securitySetup/read` client request (openai/codex#60082):
  `methods::ACCOUNT_SECURITYSETUP_READ` plus `GetAccountSecuritySetupResponse`
  (`notice: Option<AccountSecuritySetupNotice>`), `AccountSecuritySetupNotice`
  (`account_id`, `user_id`, `title`, `description`, `action`) and
  `AccountSecuritySetupAction` (`label`, `url`). The request takes no params.
  Unavailable or ineligible accounts get `notice: null`.

## [0.167.0] - 2026-11-06

Re-pin to Codex CLI **0.167.0** and model the `openai/codex@main`
(`358e464528`) app-server schema drift.

The 0.167.0 release schema is a strict subset of the tracked main snapshot.
Its additions over 0.166.0 (`thread/section/changed`, audio `UserInput` /
`ContentItem`, `InitializeCapabilities`, `OtelRequirements`) were already
modeled in 0.166.x, so the re-pin needs no further type work.

### Added

- `GetAccountResponse.user_id: Option<String>` (`userId`,
  openai/codex#60004): ChatGPT user ID returned by `account/read`, when
  available.

### Changed

- Snapshot refresh for openai/codex#60048: plugin starter prompts
  (`PluginInterface.defaultPrompt`) may now be up to 512 characters each
  (was 128). Description-only; no type change.

### Breaking

- `GetAccountResponse` gains a public field, so struct literals without
  `..` no longer compile. No such initializers exist in the workspace.

## [0.166.9] - 2026-11-06

Model the `openai/codex@main` (`6abffd442`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `AgentMessageModeration { moderated: bool }` (new type) and
  `ThreadItemPayload::AgentMessage.moderation: Option<AgentMessageModeration>`
  (openai/codex#59842): targeted moderation decisions carried on
  final-answer messages. Absent when the message was not moderated.
- `QueuedSubmission.responsesapi_client_metadata: Option<HashMap<String, String>>`
  (`responsesapiClientMetadata`, openai/codex#59826): ResponsesAPI client
  metadata retained with a queued input across reconnect and restoration.

### Breaking

- `QueuedSubmission` gains a public field and the `AgentMessage` variant
  gains a field, so struct literals / exhaustive variant patterns without
  `..` no longer compile. No such initializers exist in the workspace.

## [0.166.8] - 2026-11-05

Model the `openai/codex@main` (`aece55965`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `ModelListParams.model_provider: Option<String>` (`modelProvider`,
  openai/codex#59776): list models for a configured provider instead of the
  app-server default.
- `GatewayOAuthReadParams` and `GatewayOAuthLoginParams` (new types, each
  with `model_provider: Option<String>`, openai/codex#59819). These are the
  optional params for `account/gatewayOAuth/read` and
  `account/gatewayOAuth/login`, which used to take no params. They let a
  caller read readiness for, or authorize, a configured provider without
  changing the default or any thread's provider. When omitted, the current
  provider is used.

### Breaking

- `ModelListParams` gains a public field, so struct literals that build one
  without `..` no longer compile. No such initializers exist in the
  workspace.

## [0.166.7] - 2026-11-05

Model the `openai/codex@main` (`e7f32cf19`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `ThreadItemsListParams.defer_output: Option<ThreadItemOutputDeferral>`
  (`deferOutput`, openai/codex#59601): for a single turn, choose which saved
  outputs `thread/items/list` should omit so they can be fetched separately
  by item ID.
- `ThreadItemOutputDeferral` (new type). The stable schema shows it as an
  empty object. Its `command_execution: bool` field (defer nonempty output
  from successful commands) is experimental upstream and requires
  `experimentalApi`.
- `ThreadItemEntry.output_deferred: bool` (`outputDeferred`, experimental
  upstream): set when the page omitted saved command output. Fetch the full
  item with `thread/items/read`. Defaults to `false` and is not serialized
  when false.

### Breaking

- `ThreadItemEntry` gains a public field, so struct literals that build one
  without `..` no longer compile. No such initializers exist in the
  workspace.

## [0.166.6] - 2026-11-04

Model the `openai/codex@main` (`5c0b1ac71`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `McpResourceReadParams.meta: Option<serde_json::Map<String, Value>>`
  (`_meta`, openai/codex#59509): additional MCP request metadata that
  `mcpServer/resource/read` forwards to the server. Account and turn routing
  keys are reserved.

## [0.166.5] - 2026-11-02

Model the `openai/codex@main` (`16ddd538b`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `ItemCompletedNotification.content_token_count: Option<i64>`
  (`contentTokenCount`, openai/codex#59041): native content tokens for the
  completed assistant message, including a sampled footer. `None` when
  unavailable. This is completion telemetry and is not stored on the thread
  item.
- `Config.client_search_provider: Option<WebSearchProvider>` and the new
  `WebSearchProvider` enum (`standalone` | `search_mcp`, openai/codex#59033):
  the effective `tools.client_search_provider` hint. Model-selected
  providers take precedence. Previously this key landed in
  `Config.additional`.

## [0.166.4] - 2026-11-02

Model the `openai/codex@main` (`9da07658`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `ThreadListParams.current_account_only: Option<bool>` (`currentAccountOnly`):
  restrict `thread/list` to local history visible to the current ChatGPT
  account. Server default is `false`. Upstream also added the same field to
  the experimental `ThreadSearchParams`, which is not in the published schema
  and is not modelled.

## [0.166.3] - 2026-11-02

Model the `openai/codex@main` (`18c6dbe5`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `modelProvider/config/write` client request:
  `methods::MODELPROVIDER_CONFIG_WRITE`,
  `ModelProviderConfigWriteParams { settings: ProviderSettingsPatch }`, and
  `ModelProviderConfigWriteResponse { provider: ModelProviderSummary }`.
  `ProviderSettingsPatch` is `CustomGateway { provider_id, name, base_url,
  env_key }` | `Bedrock { provider_id: BedrockProviderId, profile, region }` |
  `Gcp { provider_id: GcpProviderId, project_id, location, credential_file }`.
  Nullable patch fields are `Option<Option<String>>`: `None` omits the field
  (preserve), `Some(None)` sends `null` (clear). `name` can be omitted but not
  nulled.

## [0.166.2] - 2026-11-02

Model the `openai/codex@main` (`3026a8e5`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `modelProvider/list` client request (openai/codex#58845):
  `methods::MODELPROVIDER_LIST`, `ModelProviderListParams` (empty), and
  `ModelProviderListResponse { data, default_provider_id,
  can_change_default }`. Each `ModelProviderSummary` carries `id`, `name`,
  `can_edit`, an optional `base_url`, and `settings: ProviderSettings`
  (`OpenAi` | `CustomGateway { auth: GatewayAuth }` |
  `Bedrock { profile, region }` |
  `Gcp { project_id, location, credential_file }`). `GatewayAuth` is
  `None` | `EnvironmentVariable { env_key }` |
  `ExternallyConfigured { env_key }`.

## [0.166.1] - 2026-10-30

Model the `openai/codex@main` (`2546265e3`) app-server schema drift. The
tested pin stays at Codex CLI **0.166.0**.

### Added

- `thread/section/changed` notification (openai/codex#58380):
  `methods::THREAD_SECTION_CHANGED`, `Notification::ThreadSectionChanged`,
  and `ThreadSectionChangedNotification { thread_id, section_id }`.
  `section_id` is always on the wire and `null` when the thread left its
  section. Broadcast to every connected client after a section move.
- `UserInputAudioReference` (`Inline { url }` | `File { fileId }`,
  untagged), flattened into `UserInput::Audio` (openai/codex#58430): audio
  input may now name a previously uploaded file instead of carrying a URL.

### Changed

- **Breaking:** `UserInput::Audio` replaces its `url: String` field with
  the flattened `audio` enum above. Construct with
  `UserInput::Audio { audio: UserInputAudioReference::Inline { url } }`.
  The wire shape for inline audio is unchanged. No in-workspace caller
  built this variant.
- Snapshot refresh. The Responses-API `ContentItem::InputAudio` also gained
  a `file_id` alternative to `audio_url`; `ContentItem` is not modeled by
  this crate, so that part is snapshot-only.

### Model catalog

`models-manager/models.json` on `openai/codex@main` has no slugs missing
from `CodexModel`.

## [0.166.0] - 2026-10-29

Re-pin to Codex CLI **0.166.0**. No type changes.

### Changed

- Tested against Codex CLI 0.166.0. Its `generate-json-schema` output
  is a strict subset of the committed `openai/codex@main` snapshot. The
  only differences are `CommandExecutionApprovalKind::HumanCommand`,
  `InitializeCapabilities::required_human_approval`, and
  `OtelRequirements::log_sse_deltas`, which are main-only and already
  modeled in 0.165.2.

### Model catalog

`models-manager/models.json` at `rust-v0.166.0` and on `openai/codex@main`
(12 slugs each) has no slugs missing from `CodexModel`.

## [0.165.2] - 2026-10-29

Model the `openai/codex@main` (`b75d1e896`) app-server schema drift
reported in #520. The tested pin stays at Codex CLI **0.165.0**.

### Added

- `CommandExecutionApprovalKind::HumanCommand` (openai/codex#58045): a
  managed checkpoint that needs a fresh human decision. Only `accept`,
  `decline`, and `cancel` are valid responses. Exhaustive matches on
  `CommandExecutionApprovalKind` need a new arm.
- `InitializeCapabilities::required_human_approval` (openai/codex#58045):
  opts into `humanCommand` approvals. Requires `experimentalApi`.
- `OtelRequirements::log_sse_deltas` (openai/codex#58034).

### Model catalog

`models-manager/models.json` on `openai/codex@main` (`b75d1e896`) has no
slugs missing from `CodexModel`. Claude (2.1.312), Muse, opencode, and
antigravity (0.1.23) show no drift.

## [0.165.1] - 2026-10-28

Model the `openai/codex@main` (`7ce5fa7bd`) app-server schema drift. The
tested pin stays at Codex CLI **0.165.0**.

### Added

- `ModelProviderError` (openai/codex#57840): structured JSON-RPC
  `error.data` returned when a thread's stored model provider blocks resume
  or new input. It's internally tagged on `type`, with three variants:
  `modelProviderMismatch`, `modelProviderNotConfigured`, and
  `modelProviderPolicyConflict`. No method references it, so callers decode it
  from `JsonRpcErrorData::data` and keep their usual fallback for other
  error payloads.

### Model catalog

`models-manager/models.json` is unchanged on `openai/codex@main`, so
`CodexModel` is still fully covered. Claude, Muse, opencode, and
antigravity show no drift.

## [0.165.0] - 2026-10-28

Re-pin to Codex CLI **0.165.0**. No type changes: the 0.165.0
`codex app-server generate-json-schema` output is a subset of the tracked
`openai/codex@main` snapshot, and every 0.164.0→0.165.0 addition was already
modeled. The release still lists `ReviewDelivery` `detached`, which main
removed and this crate dropped in 0.164.7. That value is client-sent only, so
the gap is harmless. The bundled model catalog (`models-manager/models.json`
at `rust-v0.165.0`) is unchanged and fully covered by `CodexModel`.

## [0.164.7] - 2026-10-28

Model the `openai/codex@main` (`26ad281fd`) app-server schema drift. The
tested pin stays at Codex CLI **0.164.0**.

### Added

- `ConfigRequirements.otel` (openai/codex#57658, #57654): managed
  OpenTelemetry settings, typed as the new `OtelRequirements`,
  `OtelExporter` (`none` / `statsig` / `otlp-http` / `otlp-grpc`),
  `OtelHttpProtocol`, `OtelTlsConfig`, and `OtelToolResultLogConfig`. Keys
  are snake_case on the wire (exporters and TLS fields kebab-case), mirroring
  upstream; header values arrive redacted. Optional, so existing payloads
  still deserialize; struct-literal construction of `ConfigRequirements`
  needs the new field.
- `ProcessExitedNotification.output_drain_timed_out` (`outputDrainTimedOut`,
  openai/codex#57569): whether output collection hit its post-exit deadline
  before EOF or the byte cap. Optional; older servers omit it.

### Removed

- **Breaking:** `ReviewDelivery::Detached` (openai/codex#57667). `review/start`
  now runs inline only; to review on a separate thread, start a thread first
  and pass its id. `ReviewStartResponse.review_thread_id` is now always the
  supplied thread id.

### Changed

- Schema snapshot refreshed to openai/codex@26ad281fd.

## [0.164.6] - 2026-10-27

Model the `openai/codex@main` (`33d306d45`) app-server schema drift. The
tested pin stays at Codex CLI **0.164.0**.

### Added

- `ThreadItemPayload::ImageGeneration.generation_id` (`generationId`): the
  image backend's generation identifier, when provided. Optional, so existing
  payloads still deserialize; struct-literal construction of the variant needs
  the new field.

### Changed

- Schema snapshot refreshed to openai/codex@33d306d45. The new
  `AccountSession`, `AccountSessionWorkspace`, and
  `AccountSessionWorkspaceKind` definitions back the `#[experimental]`
  `accountSession/list` and `accountSession/switch` methods, which are stripped
  from the published schema, so they are not modeled.

## [0.164.5] - 2026-10-27

Model the `openai/codex@main` (`6a6e2fb1f0`) app-server schema drift. The
tested pin stays at Codex CLI **0.164.0**.

### Added

- `CodexErrorInfo::PolicyCapacityUnavailable` (`policyCapacityUnavailable`):
  policy-restricted capacity is unavailable, now reported separately from
  `ServerOverloaded` (openai/codex#57452). **Breaking** for exhaustive matches
  on `CodexErrorInfo`, which need a new arm.

### Changed

- Schema snapshot refreshed to openai/codex@6a6e2fb1f0.

## [0.164.4] - 2026-10-27

Model the `openai/codex@main` (`6fe77fc12`) app-server schema drift. The
tested pin stays at Codex CLI **0.164.0**.

### Added

- `Account::Chatgpt.workspace_name` (`workspaceName`, optional): display name
  of the selected ChatGPT workspace (openai/codex#57366). Code that builds or
  destructures `Account::Chatgpt` without `..` must name the new field.
- `ThreadUsage.native_usage_usd_micros` (`nativeUsageUsdMicros`, optional):
  native dollar usage, independent of credit estimates; `None` means unknown,
  not zero (openai/codex#57251).
- `CodexModel::Gpt61Terra` for `gpt-6.1-terra` ("GPT-6.1 Terra"), from the
  bundled catalog at `openai/codex@126a0ee9` (openai/codex#57293). Exhaustive
  matches on `CodexModel` need a new arm.

### Changed

- Schema snapshot refreshed to openai/codex@6fe77fc12. `NetworkRequirements`
  changed only in field descriptions (openai/codex#57286).

## [0.164.3] - 2026-10-26

### Added

- `ThreadItem.started_at_ms` / `ThreadItem.completed_at_ms` (`startedAtMs` /
  `completedAtMs`, optional Unix milliseconds): recorded lifecycle times on
  every thread item, in live notifications and in turn history
  (openai/codex#57172). `ThreadItem::untimed(payload)` and
  `From<ThreadItemPayload>` build an item with neither set.

### Changed

- **Breaking:** `ThreadItem` is now a struct that wraps the item body in a
  flattened `payload: ThreadItemPayload` field, matching upstream. The old
  `ThreadItem` enum is renamed `ThreadItemPayload`. The JSON stays flat, so
  the wire format is unchanged. Match on `item.payload` with
  `ThreadItemPayload::…` instead of `ThreadItem::…`.
- Schema snapshot refreshed to openai/codex@8ebd272491. It also picks up the
  optional `AdditionalContextEntry.name` (openai/codex#57181), which the crate
  does not model.

## [0.164.2] - 2026-10-23

### Added

- `HookMetadata.environment_id` (`environmentId`, optional): the execution
  environment that owns a hook, when the hook came from that environment's
  requirements.
- `HooksListParams.thread_id` (`threadId`, optional): `hooks/list` can now list
  a loaded thread's hooks, including those from its selected environments.
  Omit `cwds` when you set it.

### Changed

- `HookRunSummary.source_path` is now `LegacyAppPathString` (was
  `AbsolutePathBuf`), matching upstream. Both wrap a `String`, so the wire
  format is unchanged, but code that names the field type must be updated.

## [0.164.1] - 2026-10-23

### Added

- `CodexErrorInfo::ModelNotFound` (`"modelNotFound"`): turns that fail because
  the provider reports an unknown model now end with this error code instead
  of being retried (openai/codex#56445). It previously decoded as
  `CodexErrorInfo::Other`. Exhaustive matches on `CodexErrorInfo` need a new
  arm.

## [0.164.0] - 2026-10-23

### Changed

- Tested against Codex CLI **0.164.0** (was 0.163.0). No type changes are
  needed. Compared with 0.163.0, the release adds `feedback/save`,
  `ImageGeneration.inputImages`, `McpServerStatus.toolListMeta`, the
  model-request hook events, and `PlanType` `sci`/`sci_plus`. All of these were
  already modeled in 0.163.0–0.163.4. It also adds the experimental
  `ApplicationStorageRequirements`, which is not modeled because it is
  reachable only from the unmodeled `ApplicationRequirements`. The release
  schema is a strict subset of the tracked `openai/codex@main` snapshot. Main
  is ahead only by `Account::Gcp` and `NetworkRequirements.reviewDomains`. The
  bundled `models.json` slug set is unchanged.

## [0.163.6] - 2026-10-22

### Added

- `Account::Gcp` (`{"type": "gcp"}`): `account/read` can now report a Google
  Cloud Vertex AI account with externally managed credentials, from the new
  built-in Vertex AI provider (openai/codex#56265). Exhaustive matches on
  `Account` need a new arm.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`3fd148a20`). Still
  tested against Codex CLI **0.163.0**. The bundled `models.json` slug set is
  unchanged.

## [0.163.5] - 2026-10-22

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`9a8a85bc5`). Upstream
  added `NetworkRequirements.reviewDomains` (host patterns routed to network
  approval before ordinary allow rules, openai/codex#56154). It lives under the
  experimental `ApplicationRequirements`, which is not reachable from a stable
  field, so it is not modeled. Still tested against Codex CLI **0.163.0**. The
  bundled `models.json` slug set is unchanged.

## [0.163.4] - 2026-10-21

### Added

- `feedback/save` client request (`methods::FEEDBACK_SAVE`) with
  `FeedbackSaveParams` (flattened `FeedbackUploadParams` + `save_path`) and
  `FeedbackSaveResponse`: writes the feedback/diagnostic bundle to a local ZIP
  instead of uploading it (openai/codex#55940).

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`57232f111`). Upstream
  also added `ApplicationStorageRequirements` under the experimental
  `ApplicationRequirements` (openai/codex#55965); it is not reachable from a
  stable field, so it is not modeled. Still tested against Codex CLI
  **0.163.0**. The bundled `models.json` slug set is unchanged.

## [0.163.3] - 2026-10-19

### Added

- `PlanType::Sci` / `PlanType::Sci_plus` (wire `sci` / `sci_plus`): Academic
  Researchers plans (openai/codex#55387). **Breaking** for exhaustive matches
  on `PlanType`.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`fea1d7f7d1`). Still
  tested against Codex CLI **0.163.0**. The bundled `models.json` slug set is
  unchanged.

## [0.163.2] - 2026-10-19

### Added

- `HookEventName::PreModelRequest` / `HookEventName::PostModelRequest` (wire
  `preModelRequest` / `postModelRequest`): observation-only hooks around each
  model request (openai/codex#55144). **Breaking** for exhaustive matches on
  `HookEventName`.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`89461ea683`), which also
  adds `PreModelRequest` / `PostModelRequest` matcher groups to
  `ManagedHooksRequirements` (not modeled by the crate). Still tested against
  Codex CLI **0.163.0**; the 0.163.0 release does not emit the new hook events.
  The bundled `models.json` slug set is unchanged.

## [0.163.1] - 2026-10-16

### Added

- `McpServerStatus.tool_list_meta: Option<Value>` (wire `toolListMeta`): the
  opaque `_meta` from the first page of the server's MCP tool catalog, `None`
  when unavailable (openai/codex#54686). **Breaking** for code that constructs
  `McpServerStatus` with a struct literal.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`0e67502123`). Still
  tested against Codex CLI **0.163.0**; the 0.163.0 release does not send
  `toolListMeta`. The bundled `models.json` slug set is unchanged.

## [0.163.0] - 2026-10-16

### Added

- `ThreadItem::ImageGeneration.input_images: Option<Vec<ImageGenerationInputImage>>`
  (wire `inputImages`) and the new `ImageGenerationInputImage { path, sha256 }`
  struct: the local image files read for a completed generation, absent on
  older items (openai/codex#54420). **Breaking** for code that constructs
  `ThreadItem::ImageGeneration` without `..`.

### Changed

- Tested against Codex CLI **0.163.0** (was 0.162.1). The 0.163.0 release
  schema adds the `thread/readState/changed` notification, `ThreadReadState*`
  types, `TurnToolOutput.retain`, `ThreadListParams.excludedThreadIds` and
  the output-token-replay fields (`ContentItem`/`ResponseItem`, new
  `RealtimeVoice` values; not modeled in this crate), all already in the main
  snapshot from 0.162.x. It is a strict subset of main: the release
  `imageGeneration` item still has a required inline `result` (no `fileId`,
  no `inputImages`), which `GeneratedImageRef::Inline` accepts.
- Refresh the schema snapshot to `openai/codex@main` (`e790ce2717`). The
  bundled `models.json` slug set is unchanged.

## [0.162.3] - 2026-10-15

### Changed

- `ThreadItem::ImageGeneration` replaces its required `result: String` with a
  flattened `image: GeneratedImageRef` (openai/codex#54398, generated images
  stored as attachment references). `GeneratedImageRef` is untagged:
  `File { file_id }` (wire `fileId`) or `Inline { result }`. `File` is tried
  first, so migration-era items carrying both an empty `result` and a
  `fileId` resolve to the file reference. **Breaking** for code that reads or
  constructs the `result` field.
- Refresh the schema snapshot to `openai/codex@main` (`aabf13307a`). Codex CLI
  release is still **0.162.1**; this is main-side drift only. The bundled
  `models.json` slug set is unchanged.

## [0.162.2] - 2026-10-10

### Added

- `TurnToolOutput.retain: bool` — requests retention of a pre-computed tool
  output in the thread's model history (openai/codex#52686). Defaults to
  `false` and is omitted from the wire when `false`. **Breaking** for struct
  literals of `TurnToolOutput`.

### Changed

- Tested against Codex CLI **0.162.1** (release schema byte-identical to
  0.162.0).
- Refresh the schema snapshot to `openai/codex@main` (`5ef96ab2`). It also
  picks up optional `encrypted_content`/`status` fields on `ResponseItem`
  variants and `annotations`/`logprobs` on `ContentItem::OutputText`
  (openai/codex#52742, opt-in output token replay). The crate does not model
  `ResponseItem`/`ContentItem`. The bundled `models.json` slug set is
  unchanged.
- Fix the stale "Current tested version" line in the crate docs.

## [0.162.1] - 2026-10-09

### Added

- `thread/readState/changed` notification
  (`Notification::ThreadReadStateChanged`, `methods::THREAD_READ_STATE_CHANGED`)
  with `ThreadReadStateChangedNotification`, `ThreadReadState`, and
  `ThreadUnreadPosition` (`threadStart` | `turn { turnId }`). This is a durable
  local read receipt, experimental upstream (openai/codex#52350, #52384,
  #52395). **Breaking** for exhaustive matches on `Notification`. The
  matching experimental `thread/readState/update` request,
  `ThreadReadStateOperation`, and the `readState`/`readStates` fields on
  `thread/read`/`thread/list` responses are stripped from the published
  schema and are not modeled.
- Refresh the schema snapshot to `openai/codex@main` (`2351d9e1`). It also
  picks up 17 new `RealtimeVoice` values and `RealtimeVoicesList.v3`
  (openai/codex#52363). The crate does not model those types. Still tested
  against Codex CLI **0.162.0**, the latest release. The bundled
  `models.json` slug set is unchanged.

## [0.162.0] - 2026-10-08

### Changed

- Tested against Codex CLI **0.162.0** (was 0.161.0). The release's
  `generate-json-schema` output is a strict subset of the tracked
  `openai/codex@main` snapshot. With descriptions stripped, the only
  difference is the main-only `ThreadListParams.excludedThreadIds`, already
  modeled in 0.160.7. No type changes needed. The bundled `models.json` slug
  set is unchanged.

## [0.161.0] - 2026-10-07

### Changed

- Tested against Codex CLI **0.161.0** (was 0.160.1). The release's
  `generate-json-schema` output is a strict subset of the tracked
  `openai/codex@main` snapshot: it lacks main-only additions and still
  carries `ModelProviderCapabilitiesReadResponse.namespaceTools` and the
  `AbsolutePathBuf` skill paths that main has since removed or retyped. No
  type changes needed. The bundled `models.json` slug set is unchanged.

## [0.160.7] - 2026-10-07

### Added

- `ThreadListParams::excluded_thread_ids` (`excludedThreadIds`): thread IDs
  to exclude before the result limit is applied, up to 100 entries
  (openai/codex#51595). **Breaking** for code that builds
  `ThreadListParams` with an explicit struct literal;
  `..Default::default()` callers are unaffected.
- Refresh the schema snapshot to `openai/codex@main` (`1fbe15c9`). Still
  tested against Codex CLI **0.160.1**, the latest release.

## [0.160.6] - 2026-10-06

### Changed

- `SkillMetadata::path` and `SkillSummary::path` are now
  `LegacyAppPathString` instead of `AbsolutePathBuf`, following upstream's
  move to `PathUri` skill identity (openai/codex#51482). Both are
  transparent `String` newtypes, so the wire format is unchanged.
  **Breaking** for code that constructs or matches on these fields.
- Refresh the schema snapshot to `openai/codex@main` (`18e28fe1`). Still
  tested against Codex CLI **0.160.1**, the latest release.

## [0.160.5] - 2026-10-06

### Added

- `Turn::root_turn_id` (`rootTurnId`): the first turn in the chain of work
  that led to this turn; null in older history (openai/codex#51415).
- `TurnStartParams::parent_turn_id` / `root_turn_id` (`parentTurnId` /
  `rootTurnId`): attribute a new turn to the turn that caused it and to the
  original root turn (openai/codex#51415). **Breaking** for code that builds
  `TurnStartParams` with an explicit struct literal; `..Default::default()`
  callers are unaffected.
- `ThreadItem::SubAgentActivity` gains optional `model` and
  `reasoning_effort` (`reasoningEffort`), resolved at sub-agent creation
  (openai/codex#51463). **Breaking** for exhaustive struct patterns on the
  variant.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`0b863c69`). Still
  tested against Codex CLI **0.160.1**, the latest release.

## [0.160.4] - 2026-10-06

### Added

- `ConfigRequirementsReadResponse::supports_independent_speed_modes`
  (`supportsIndependentSpeedModes`): whether Fast and Ultra Fast requirements
  are enforced independently; older servers omit it (openai/codex#51253).
- `CodexModel::Gpt6Sol` (`gpt-6-sol`) and `CodexModel::Gpt6Luna`
  (`gpt-6-luna`), listed in the bundled `models-manager/models.json` but
  missing from the enum. **Breaking** for exhaustive matches on `CodexModel`.

### Changed

- Refresh the schema snapshot to `openai/codex@main` (`7ac954ea`). Still
  tested against Codex CLI **0.160.1**, the latest release.

## [0.160.3] - 2026-10-05

### Added

- `BrowserUseRequirements::extension` with the new
  `BrowserUseExtensionRequirements { request_headers }` and `RequestHeader
  { name, value }` (openai/codex#51194).
- `MisalignmentErrorDetails::review_target`, an opaque server-issued block
  target (openai/codex#51217).
- `MessagePhase::PartialAnswer` (`partial_answer`): stable answer text that
  may be followed by more output or tools (openai/codex#51241). **Breaking**
  for exhaustive matches on `MessagePhase`.

### Changed

- Re-pin to Codex CLI **0.160.1** (from 0.160.0). The release's
  `codex app-server generate-json-schema` output is byte-identical to
  0.160.0, so no type changes were needed.
- Refresh the schema snapshot to `openai/codex@main` (`8b6bb1c7`).
  openai/codex#51157 adds an experimental `skills` field
  (`EnvironmentSkillsParams { required }`) on `environment/add` params. The
  field is stripped from the stable schema and this crate does not model
  `environment/add`, so this is a snapshot-only update.

## [0.160.2] - 2026-10-04

### Added

- `CodexModel::Gpt61Sol` for `gpt-6.1-sol`, including the known-model catalog,
  display label, string conversions, and serde support. Verified against the
  [official model documentation](https://developers.openai.com/api/docs/models/gpt-6.1-sol).
  The tested Codex CLI pin remains **0.160.0**.

## [0.160.1] - 2026-10-03

Model the `openai/codex@main` (`fd75aa116`) app-server schema drift. The
tested pin stays at Codex CLI **0.160.0** (still the latest release).

### Removed

- **Breaking:** `ModelProviderCapabilitiesReadResponse.namespace_tools`
  (`namespaceTools`), openai/codex#50447. Upstream dropped the provider
  capability gate for tool namespaces. The pinned 0.160.0 CLI still sends the
  key; it is now ignored on deserialize.

### Changed

- `tests/schemas/*.json` re-snapshotted against `openai/codex@main`
  `fd75aa116`. Besides the removal above, `ResponseItem` gained an
  `additional_tools` variant (`role`, `tools`, optional `id`),
  openai/codex#50435. The crate carries `ResponseItem` payloads as raw JSON,
  so no type work is needed.

## [0.160.0] - 2026-10-02

Re-baseline the tested pin to Codex CLI **0.160.0** (from 0.159.3) and model
the `openai/codex@main` (`2635431ed`) app-server schema drift. The 0.160.0
release's `codex app-server generate-json-schema` output is byte-identical to
0.159.3's and remains a strict subset of the tracked main snapshot, so the
re-pin itself needs no type work. Everything below is main-only and additive;
the pinned CLI does not serve the new request yet.

### Added

- `thread/attachmentOwner/list` client request
  (`methods::THREAD_ATTACHMENT_OWNER_LIST`) with
  `ThreadAttachmentOwnerListParams` (`attachmentType`, `identityKey`, optional
  `archived` filter, `cursor`, `limit`), `ThreadAttachmentOwnerListResponse`
  (`data`, `nextCursor`) and `ThreadAttachmentOwner` (`threadId`,
  `archived`), openai/codex#50094. Reverse lookup of the threads that own an
  attachment with a given identity within the server's store.

### Changed

- `tests/schemas/*.json` re-snapshotted against `openai/codex@main`
  `2635431ed`.

## [0.159.3] - 2026-10-01

Re-baseline the tested pin to Codex CLI **0.159.3** (from 0.159.2) and model
the `openai/codex@main` (`444da310e`) app-server schema drift reported in
#424. The 0.159.3 release's `codex app-server generate-json-schema` output
is structurally identical to 0.159.2's, so the re-pin itself needs no type
work. Everything below is main-only; the pinned CLI neither reads the new
field nor emits unknown error codes.

### Added

- `ThreadGoalMutationOrigin` (`user` | `automatic`) and an optional `origin`
  on `ThreadGoalSetParams` and `ThreadGoalClearParams`, openai/codex#49598.
  Tells the server whether a goal edit came from an explicit user action or
  an automatic lifecycle mutation; omitting it does not imply user
  authorization.

### Changed

- `CodexErrorInfo::Other` is now an untagged catch-all, openai/codex#49806.
  It still serializes as `"other"`, but deserializes from any unrecognized
  error string or object instead of failing typed decoding. A server newer
  than this crate can introduce an error code without breaking `error`
  notifications or `turn/completed` payloads. Numbers, booleans and `null`
  still fail. No change for callers matching on the typed variants.

## [0.159.2] - 2026-09-30

Re-baseline the tested pin to Codex CLI **0.159.2** (from 0.159.0) and model
the `openai/codex@main` (`90abcfac0`) app-server schema drift. The 0.159.2
release's `codex app-server generate-json-schema` output is byte-identical to
0.159.0's, so the re-pin itself needs no type work. Everything below is
main-only and additive on the wire; the pinned CLI neither emits the new
notification nor returns the new field.

### Added

- `Notification::ThreadPredictionUpdated` (wire `thread/prediction/updated`)
  with `ThreadPredictionUpdatedNotification` and the `ThreadPredictionResult`
  tagged enum (`completed` with an optional `text`, or `failed`),
  openai/codex#49480. Experimental upstream. The matching
  `thread/prediction/request` client request is `#[experimental]` and
  stripped from the published schema, so it is not modeled.
- `McpServerOauthLoginResponse.login_id` and
  `McpServerOauthLoginCompletedNotification.login_id` (wire `loginId`),
  openai/codex#49276. Identifies one login attempt across the response and
  its completion notification; older servers omit it.

### Changed

- `CyberAccessProgram` doc: the treatment now applies to any OpenAI model
  turn, not only ChatGPT-authenticated ones (openai/codex#49406). No wire
  change.

## [0.159.0] - 2026-09-29

### Changed

- Re-baseline the tested pin to Codex CLI **0.159.0** (from 0.158.0). No
  type work: the 0.159.0 release's app-server schema
  (`codex app-server generate-json-schema`) is structurally identical to the
  tracked `openai/codex@main` snapshot, which itself has not moved. The
  release's delta against 0.158.0 (`tooManyDenials`,
  `ListMcpServerStatusParams.serverName`, the `ThreadItemsListCursor` /
  `ThreadItemsListAnchor` cursor shape) was already modeled from main in
  0.157.1 and 0.158.0, so the pinned CLI now emits and accepts everything
  those releases added.

## [0.158.0] - 2026-09-28

Re-baseline the tested pin to Codex CLI **0.158.0** (from 0.157.1) and model
the `openai/codex@main` (`44fe510ce`) app-server schema drift. The 0.158.0
release's schema delta against 0.157.1 (`flexUnavailable`, the `promax` plan,
removal of the `PluginEntrypoint` / plugin-extension tree) was already
absorbed from main in earlier releases of this crate, so the re-pin itself
needs no type work. Both additions below are main-only and optional on the
wire; the pinned CLI neither emits the new error nor reads the new param.

### Added

- `CodexErrorInfo::TooManyDenials` (wire `tooManyDenials`), openai/codex#48796.
  Attached to `turn.error` when Guardian interrupts a turn at its denial
  limit and the server runs with `auto_review.circuit_break_action =
  "strict"`. `Turn.error` can therefore be populated on interrupted turns,
  not only failed ones.
- `ListMcpServerStatusParams.server_name` (wire `serverName`),
  openai/codex#48783. Limits MCP status discovery to one server; combined
  with `thread_id` it reuses that thread's MCP connection.

## [0.157.1] - 2026-09-26

Re-baseline the tested pin to Codex CLI **0.157.1** (from 0.157.0) and model
the `openai/codex@main` (`de9e78e3`) app-server schema drift. The 0.157.1
release's `codex app-server generate-json-schema` output is byte-identical to
0.157.0's, so the re-pin itself needs no type work. The change below is
main-only: the pinned CLI still accepts only the opaque string cursor, which
serializes exactly as before.

### Changed

- **Breaking:** `ThreadItemsListParams.cursor` is now
  `Option<ThreadItemsListCursor>` (was `Option<String>`), openai/codex#48151.
  The cursor is an untagged union of the opaque continuation string a previous
  page returned (`ThreadItemsListCursor::Opaque`) and an exclusive item anchor
  (`ThreadItemsListCursor::Anchor(ThreadItemsListAnchor::Item { item_id })`,
  wire `{"type": "item", "itemId": …}`). An anchor requires a non-empty
  `turn_id`; ascending (the default) returns items after it, descending
  returns items before it, and the response's string cursors continue from
  there. Callers that passed a `String` wrap it in
  `ThreadItemsListCursor::Opaque`.

### Added

- `ThreadItemsListCursor` and `ThreadItemsListAnchor` (see above).

## [0.157.0] - 2026-09-25

Re-baseline the tested pin to Codex CLI **0.157.0** (from 0.156.1) and model
the `openai/codex@main` (`4b1c0c30d`) app-server schema drift. The 0.157.0
release's `codex app-server generate-json-schema` output is definition-for-
definition identical to the main snapshot this crate tracked at 0.156.1
(its delta against 0.156.1 — `explicitGatewayOauth`, `McpResourceReadTarget`,
the `account/gatewayOAuth/*` requests — was modeled in 0.155.x/0.156.x), so
the re-pin itself needs no type work. The two additions and one removal below
are main-only; the pinned CLI does not emit the new enum values yet and never
emitted the removed field.

### Added

- `CodexErrorInfo::FlexUnavailable` (`flexUnavailable`, openai/codex#47967):
  a distinct terminal error when Flex-tier capacity is unavailable, emitted
  where `serverOverloaded` was previously the closest match.
- `PlanType::Promax` (`promax`, openai/codex#47971): the Pro Max plan tier
  in `account/read` and `account/rateLimits/read` responses.

### Removed

- `PluginSummary.extensions` and the `PluginExtensions` tree it carried
  (`PluginEntrypoint`, `PluginIcon`, `PluginQuickAction`,
  `PluginQuickActionTarget`, `PluginSearchProvider`,
  `PluginSearchProviderCall`, `PluginSettings`), added in 0.156.1 from
  openai/codex#47263 and deleted upstream three days later in
  openai/codex#48035 before any release shipped it. No released CLI ever
  emitted the field.

### Changed

- Re-snapshot `tests/schemas/*.json` from `openai/codex@main` `4b1c0c30d`.
  `codegen_protocol.py` preview on the new snapshot changes nothing beyond
  the enum bodies and the removed types above; `schema_coverage` stays at
  100%.

## [0.156.1] - 2026-09-23

Re-baseline the tested pin to Codex CLI **0.156.1** (from 0.155.1) and model
the `openai/codex@main` (`40eac3ce8`) app-server schema drift. The 0.156.1
release's `codex app-server generate-json-schema` output is a strict subset of
the main snapshot this crate already tracked: its delta against 0.155.1
(`AccountRoutingOverride`, `McpAppUi`/`McpAppDisplayMode`,
`ModelAccessPrograms`, `ToolExposureSurface`, `WindowsSandboxImplementation`,
`WorkspaceRouting`, the `thread/rollback` removal) was modeled in the
0.154.x/0.155.x releases, so the re-pin itself needs no type work. The two
additions below are main-only and the pinned CLI does not emit them yet.

### Added

- `McpResourceReadParams.target: Option<McpResourceReadTarget>` and the new
  `McpResourceReadTarget { connector_id, link_id: Option<String> }`
  (openai/codex#47248): an explicit hosted app/account for
  `mcpServer/resource/read`. Omit `target` to keep legacy resource discovery.
  `link_id` is required-but-nullable on the wire, so `None` serializes as
  `null` and explicitly requests no-auth access.
- `PluginSummary.extensions: Option<PluginExtensions>` (openai/codex#47263),
  the host-integration surface of a plugin's bundled MCP app:
  `PluginExtensions { entrypoints, settings_entrypoints, thread_entrypoints,
  file_handlers, settings, search_mention_providers }`, the `PluginEntrypoint`
  tagged enum (`global` with an optional `PluginQuickAction`, `settings` with
  `search_terms`, `thread`, `file` with `extensions`), `PluginIcon`,
  `PluginQuickActionTarget::Tool { name, arguments }`, `PluginSearchProvider`
  + `PluginSearchProviderCall { name, arguments, meta }` (wire `_meta`), and
  `PluginSettings { app_id, read_tool_name, update_tool_name }`.

### Changed

- Tested pin: Codex CLI 0.155.1 → **0.156.1**. Live suite passes unmodified.

## [0.155.2] - 2026-09-22

Tested pin stays at Codex CLI **0.155.1**; this release models the
`openai/codex@main` (`94174e44c`) app-server schema drift. The 0.155.1
release's `codex app-server generate-json-schema` output does not ship any
of these yet, so the new fields are optional and the new methods are inert
against the pinned CLI.

### Added

- Explicit gateway OAuth sign-in (openai/codex#47207):
  - `Notification::GatewayOAuthChanged` (`account/gatewayOAuth/changed`)
    carrying `GatewayOAuthChangedNotification { auth_url, provider_id,
    status, error }` and the `GatewayOAuthStatus` enum
    (`notReady | started | succeeded | failed`). `auth_url` is only sent to
    the connection that started the login.
  - Client request methods `account/gatewayOAuth/read`, `.../login` and
    `.../cancel` (`methods::ACCOUNT_GATEWAYOAUTH_{READ,LOGIN,CANCEL}`, no
    params) with response types `GatewayOAuthReadResponse`,
    `GatewayOAuthLoginResponse` and `GatewayOAuthCancelResponse`.
  - `InitializeCapabilities.explicit_gateway_oauth` (`explicitGatewayOauth`):
    opt into explicit gateway OAuth login instead of automatic browser
    authorization for this app-server's gateway runtime.
- `McpServerStatus.http_origin` (`httpOrigin`): HTTP origin of the effective
  configured endpoint, including plugin servers; `None` for non-HTTP
  transports.
- `ThreadItemEntry.started_at_ms` / `completed_at_ms` (`startedAtMs` /
  `completedAtMs`): producer-recorded item timestamps on thread reads.

## [0.155.1] - 2026-09-19

Re-pin to Codex CLI **0.155.1** plus the `openai/codex@main` (`78245b47a`)
app-server schema drift. The 0.155.1 release's
`codex app-server generate-json-schema` output is byte-identical to 0.155.0.

### Added

- `PluginDetail.onboarding_skill` (`onboardingSkill`): the plugin's declared
  onboarding `SkillSummary`, present when the plugin and the visible skill
  are enabled. Optional; the 0.155.1 release does not send it yet.

### Removed

- `ConfigRequirements.windows_sandbox_private_desktop`
  (`windowsSandboxPrivateDesktop`): upstream now always uses private desktops
  for legacy Windows sandboxes (openai/codex#46554) and dropped the
  requirement. The 0.155.1 release still emits the key; it is ignored on
  deserialize.

## [0.155.0] - 2026-09-18

### Changed

- Re-pin to Codex CLI **0.155.0**. Relative to 0.154.0 the release's
  `codex app-server generate-json-schema` output adds the
  `thread/attachment/{add,list,remove}` requests, the
  `thread/attachment/updated` notification with their `ThreadAttachment*`
  types, and `FeedbackUploadResponse.promptHash` — all already modeled from
  the `openai/codex@main` snapshot (0.154.3). The release still ships
  `thread/rollback`, which main removed and 0.154.2 dropped; everything else
  the snapshot carries beyond the release (`ToolExposureSurface`,
  `McpAppUi`, `ModelAccessPrograms`, `WorkspaceRouting`, the
  `WindowsSandboxImplementation` rename) is optional or unreferenced, so
  nothing moves. The live integration suite passes unchanged against
  0.155.0. Pin-only release.

## [0.154.4] - 2026-09-17

Snapshot-only release for the `openai/codex@main` (`b0659c538`) app-server
schema drift the nightly check reports. The 0.154.0 release schema has
neither addition, and no crate type changes.

### Changed

- Re-snapshot `tests/schemas/*.json` from `openai/codex@main`. The snapshot
  gains `ToolExposureSurface` (`code_mode` | `deferred` | `direct`, the
  model-facing surfaces a tool can be exposed on) and
  `AppConfig.omit_tools_from` (`Option<Vec<ToolExposureSurface>>`, extra
  surfaces omitted for a connector's tools). `AppConfig` is the app-server's
  internal connector config block and is not modeled here, so neither is the
  new field. `schema_coverage` stays at 193/193 against the new snapshot.

## [0.154.3] - 2026-09-16

Models the `openai/codex@main` (`50d77959b`) app-server schema drift the
nightly reported in #378. The 0.154.0 release emits none of the new fields
yet; every addition is optional or defaulted, so existing payloads
round-trip unchanged.

### Added

- `ImageReference` (`Inline { image_url }` | `File { file_id }`, untagged)
  flattened into `FunctionCallOutputContentItem::InputImage`, and
  `UserInputImageReference` (`Inline { url }` | `File { fileId }`) flattened
  into `UserInput::Image`: an image may now name a previously uploaded file
  instead of carrying a URL.
- `ThreadItem::McpToolCall::mcp_app_ui` (`McpAppUi { resource_uri,
  preferred_model_display_mode: McpAppDisplayMode }`) — presentation
  captured from the invoked tool descriptor. `mcp_app_resource_uri` is
  retained as the legacy compatibility field.
- `ConfigRequirements.allowed_login_methods` (`Option<Vec<ForcedLoginMethod>>`)
  — effective login methods after managed, forced-login, and workspace
  restrictions; an empty list permits none.
- `WindowsSandboxImplementation` (`elevated` | `unelevated` | `mxc`) and
  `ThreadResumeResponse.collaboration_mode` (`Option<CollaborationMode>`).

### Changed

- **Breaking:** `FunctionCallOutputContentItem::InputImage` and
  `UserInput::Image` replace their `image_url: String` / `url: String`
  fields with the flattened `image` enum above. Construct with
  `UserInput::Image { image: UserInputImageReference::Inline { url }, detail }`.
  No in-workspace caller built either variant.
- **Breaking:** `ConfigRequirements.allowed_windows_sandbox_implementations`
  is now `Option<Vec<WindowsSandboxImplementation>>` (was
  `Vec<WindowsSandboxSetupMode>`), matching the upstream rename.
- `Personality` and `Model.supports_personality` are documented as
  deprecated upstream: `friendly` and `pragmatic` no longer select a style
  and `supportsPersonality` is always `false`. Wire shapes are unchanged.
- Re-snapshot `tests/schemas/*.json` from `openai/codex@main`
  (`50d77959b`). The snapshot also gains `WorkspaceRouting` and
  `AccountRoutingOverride`, which back the `#[experimental]`
  `GetAccountResponse.workspaceRouting` field that the published schema
  strips; they are not modeled until the field is.

## [0.154.2] - 2026-09-12

### Added

- `ModelAccessPrograms` and `Model.available_access_programs` — the
  caller-specific explicit access programs (currently the `cyber` list of
  `CyberAccessProgram`) that model discovery advertises; `None` when the
  catalog carries no access-program metadata.
- `McpServerStatus.server_capabilities` — the capabilities the initialized
  MCP server advertised, kept as raw `Value`; `None` when unavailable.
- `disabled_plugin_ids` on `ThreadSettings`, `ThreadStartResponse`,
  `ThreadResumeResponse`, and `ThreadForkResponse` (saved list, defaults to
  empty; upstream says it does not yet filter plugin capabilities), and
  `TurnStartParams.disabled_plugin_ids` to replace the list on a turn
  (omitted preserves it, `[]` clears it).

  The 0.154.0 release emits none of these fields yet; every addition is
  optional or defaulted, so existing payloads round-trip unchanged.

### Removed

- `methods::THREAD_ROLLBACK`, `ThreadRollbackParams`, and
  `ThreadRollbackResponse`: upstream removed the deprecated `thread/rollback`
  request (`openai/codex#44915`) in favour of `thread/revert`. The
  `CodexErrorInfo::ThreadRollbackFailed` variant stays, matching upstream.

### Changed

- Re-snapshot `tests/schemas/*.json` from `openai/codex@main`
  (`c4017a87a`).

## [0.154.1] - 2026-09-11

### Added

- Thread attachments, from `openai/codex@main`: the
  `thread/attachment/updated` notification is modeled as
  `Notification::ThreadAttachmentUpdated(ThreadAttachmentUpdatedNotification)`,
  and the `thread/attachment/add`, `thread/attachment/list`, and
  `thread/attachment/remove` client requests get `methods` constants plus
  the `ThreadAttachment`, `ThreadAttachmentAddParams`/`Response`/`Outcome`,
  `ThreadAttachmentListParams`/`Response`,
  `ThreadAttachmentRemoveParams`/`Response`, and `ThreadAttachmentOperation`
  types. The 0.154.0 release does not emit any of these yet; they arrive
  with the next Codex CLI.
- `ConfigRequirements.model_provider` and `ConfigRequirements.model_providers`
  (managed-policy provider pinning). Both optional, so existing payloads
  round-trip unchanged.

### Changed

- Re-snapshot `tests/schemas/*.json` from `openai/codex@main`
  (`02a8f038b`).
- `examples/schema_coverage` now registers eleven notifications that were
  already modeled in `Notification` but missing from its scorecard
  (`autoApprovalReview/strictReviewRequired`, `mcpServer/event/stream/notification`,
  `modelProvider/authRecovery{Started,Completed}`, `project/changed`,
  `thread/project/updated`, `thread/queue/changed`, `thread/realtime/item/*`,
  `thread/reverted`), with matching sample payloads. The scorecard reads
  194/194 modeled and 194/194 with samples.

## [0.154.0] - 2026-09-10

### Changed

- Re-pin to Codex CLI **0.154.0**. The schema `codex app-server
  generate-json-schema` emits from 0.154.0 matches the committed snapshot
  except `FeedbackUploadResponse.promptHash`, which the snapshot carries
  from `openai/codex@main` but the 0.154.0 release does not emit yet; the
  field is already optional, so nothing moves. The live integration suite
  passes unchanged. Pin-only release.

## [0.153.5] - 2026-09-10

Resnapshots vs `openai/codex@main` (b348fc2, 2026-09-10).

### Added

- `FeedbackUploadResponse.prompt_hash`, the whitespace-normalized SHA-256 of
  the session base instructions that `feedback/upload` now returns alongside
  the thread id (upstream #44325). `None` when the reported rollout has no
  prompt metadata; omitted from the wire when `None`.

### Fixed

- Make `AsyncClient` inbound framing cancellation-safe. Cancelling
  `next_message()` or cancelling `request()` during a partial inbound frame now
  preserves the partial JSON line for the next read, without losing or
  duplicating frames.

## [0.153.4] - 2026-09-06

### Changed

- Re-baseline the tested pin to Codex CLI **0.153.4**: the full
  integration suite (27 capture-corpus + 14 live app-server tests,
  including the strict typed-message audit) and wirecheck's live tier
  pass unchanged. Crate version follows per the version-means-tested
  convention; no code changes beyond the pin.

## [0.151.5] - 2026-09-05

Resnapshots vs `openai/codex@main` (ddf04ad, 2026-09-05).

### Added

- `BrowserUseRequirements.allow_webmcp`, the managed WebMCP policy the app
  server now exposes (upstream #42823). Omitted when `None`.

### Changed

- `GuardianApprovalReviewAction::Command.cwd`, `::ApplyPatch.cwd`, and
  `::ApplyPatch.files` are now `LegacyAppPathString` instead of
  `AbsolutePathBuf`, mirroring upstream's "preserve executor paths in
  Guardian approval reviews" (#42838). `Execve.cwd` stays `AbsolutePathBuf`.

## [0.151.4] - 2026-09-04

### Added

- `CodexModel`: `Gpt6Astra` (`gpt-6-astra`, first GPT-6-family catalog
  entry, 272k context) and the cyber-access pair `DaybreakBlue` /
  `DaybreakRed` (`gpt-daybreak-{blue,red}-latest`; Red carries a 372k
  context) from `openai/codex@main`'s models-manager catalog.
  Live-probed: the backend recognizes `gpt-6-astra` but rejects it for
  ChatGPT-plan auth — server-side gated, noted on the variant.

## [0.151.3] - 2026-09-04

Resnapshots vs `openai/codex@main` (fixes #359).

### Added

- `GetAccountRateLimitsParams` (`supportsLunaReserve`,
  `excludeResetCreditDetails`), the client's usage-read capabilities for
  `account/rateLimits/read`. Both flags are omitted when `false`, so the
  default serializes as `{}`.
- `GetAccountRateLimitsResponse.ordinary_usage_allowed`, the backend's
  permission for ordinary included usage. `None` means unavailable.
- `RateLimitSnapshot.normal_model_slug`, the normal model whose display name
  and reasoning options describe a quota alias.
- `McpServerStatus.tools_error`, set when tool discovery failed and no catalog
  was returned.
- `Thread.originator`, the originator recorded when the thread was created,
  and `ThreadListParams.originators`, a hosted-backend-only originator
  allowlist.

### Changed

- **Breaking**: `AsyncClient::account_rate_limits_read` now takes a
  `GetAccountRateLimitsParams`; pass `Default::default()` for the previous
  behaviour.
- **Breaking**: `PermissionsRequestApprovalParams.cwd` is a
  `LegacyAppPathString` rather than an `AbsolutePathBuf`, mirroring
  upstream. Both are transparent `String` newtypes, so the wire shape is
  unchanged.

### Notes

- Upstream also added a `configuration_update` `ResponseItem` variant
  (`ConfigurationReasoning`) and the `ThreadEnvironment` /
  `ApplicationRequirements` definitions. The raw `ResponseItem` stream is not
  typed by this crate, and the two new definitions are unreachable from any
  published method in this schema revision (they back experimental
  `Thread.environments` / `Config.application` fields upstream), so none are
  modeled yet.
- `review/start` detached delivery is now deprecated upstream and emits a
  `deprecationNotice`; start a thread and run an inline review instead.

## [0.151.2] - 2026-09-02

Resnapshots vs `openai/codex@main`.

### Added

- `AsyncUserInputQuestion` and the optional `questions` field on
  `ThreadItem::AgentMessage` — questions the agent asks the user
  asynchronously alongside an agent message.
- `Thread.model` and `Thread.reasoning_effort`, the configured (or latest
  persisted) model and reasoning effort for a thread. Both optional; not
  per-turn execution telemetry.

### Notes

- Upstream also added per-account app-link approval settings
  (`AppLinkConfig`/`AppLinksConfig` and `AppConfig.links`). Our `Config`
  type intentionally does not model the `apps` subtree; those keys flow
  through its flattened `additional` map unchanged.

## [0.151.1] - 2026-09-01

Resnapshots vs `openai/codex@main`.

### Added

- The `plugin/reconcile` client request (`PluginReconcileParams`,
  `PluginReconcileResponse`, `PluginReconcileChangedPlugin`) and its
  `methods::PLUGIN_RECONCILE` constant.
- `ResponseUsageMetadata.metadata`, an optional free-form JSON value.

## [0.151.0] - 2026-08-31

### Changed

- Re-baseline the tested pin: the full integration suite (23 capture-corpus
  + 14 live app-server tests, including the strict typed-message audit)
  passes against Codex CLI **0.151.0**. `version::tested_cli_version()`,
  both README `Tested against:` lines, and the crate version move to
  0.151.0 per the version-means-tested convention. No code changes beyond
  the pin.

## [0.150.2] - 2026-08-31

Wire-surface work in this release landed via #339 (thanks @marmeladema);
this release also resnapshots vs `openai/codex@main` (fixes #337).

### Added

- Synchronous helpers for turn steering, paginated thread history, and thread
  revert, matching the asynchronous client.
- `GetAccountRateLimitsResponse.{accountId, rateLimitUpsell}` and the
  `openaiForm` MCP elicitation request mode (`OpenAiElicitationForm`).

### Fixed

- **Breaking**: `Config`, `AnalyticsConfig`, and `SandboxWorkspaceWrite` now
  serialize with Codex's canonical snake_case wire field names (they mirror
  config.toml, unlike the rest of app-server v2's camelCase). The previous
  camelCase serialization silently decoded every field to its default on the
  real wire.
- Unknown properties on `Config`/`AnalyticsConfig` (which upstream marks
  `additionalProperties: true`, e.g. `model_providers`) are preserved in
  flatten maps instead of dropped.

## [0.150.1] - 2026-08-29

### Changed

- Re-baseline the tested pin: the full integration suite (19 capture-corpus
  + 14 live app-server tests, including the strict typed-message audit)
  passes against Codex CLI **0.150.1**. `version::tested_cli_version()`
  and the README `Tested against:` lines move from 0.147.0 to 0.150.1;
  per the version-means-tested convention the crate version jumps to
  0.150.1 (no code changes beyond the pin — the wire surface was already
  current as of 0.147.5's resnapshot).

## [0.147.5] - 2026-08-28

### Added

- Resnapshot vs `openai/codex@main` (fixes #334): the misalignment-block
  continuation surface — `TurnError.misalignment` with
  `MisalignmentErrorDetails` (public explanation, open-ended `errorType`,
  and a `MisalignmentSteer` instruction to submit as the next turn's input);
  typed `modelProvider/authRecoveryStarted` / `authRecoveryCompleted`
  notifications (`AuthRecoveryNotification`); tool-output injection on
  turn start (`TurnStartParams.toolOutput` → `TurnToolOutput` with
  `FunctionCallOutputBody` / `FunctionCallOutputContentItem`, newly
  modeled) and the matching `ThreadItem::FunctionCallOutput` variant;
  `Project.recencyAt` + `ProjectSortKey`;
  `ThreadShellCommandParams.timeoutMs`; and `ResponseUsageMetadata`.

## [0.147.4] - 2026-08-26

### Added

- Resnapshot vs `openai/codex@main` (fixes #332): the experimental
  realtime-item timeline surface — `thread/realtime/item/{started,completed}`
  and `thread/realtime/item/transcript/delta` notifications with
  `ThreadRealtimeItem` (session-started / transcript-segment /
  bem-item-promoted / session-closed payloads), `ThreadTimelineEntry`,
  and three new paginated-history RPCs with typed `AsyncClient` helpers:
  `thread/items/list`, `thread/turns/list`, and `thread/revert`
  (plus `excludeTurns` on fork/resume params and backwards cursors on
  `ThreadResumeResponse`). Also mirrored: `AuthMode::BedrockAccessKeys` +
  `LoginAccountParams::AmazonBedrockAccessKeys`,
  `CodexErrorInfo::RateLimitExceeded`, four new `CollabAgentTool` verbs
  and an `interrupted` call status, `HookEventName::Interrupt`,
  `GuardianApprovalReviewAction::WriteStdin`, the v1
  `CommandExecutionApprovalKind` on command approvals,
  `SkillMetadata.pluginId`, `Thread.historyMode`,
  `TurnStartParams.{serviceTierForTurn,turnTrigger}`,
  `SubAgentActivityKind::Completed`, and the `CyberAccessProgram` enum.

## [0.147.3] - 2026-08-22

### Added

- Resnapshot vs `openai/codex@main` (fixes #330): the browser-use /
  computer-use policy surface — `AllowDenyRequirement`,
  per-origin `BrowserUseOriginPolicy{,Config}` with approval lifetimes,
  `ComputerUse{Macos,Windows}{Requirements,Config}` (bundle-id / AUMID /
  signed-exe allowlists), the matching field additions on
  `BrowserUseRequirements` / `ComputerUseRequirements` / `Config` /
  `ConfigRequirements.allowBrowserAndComputerUse`, and
  `McpServerStatus.runtimeStatus` (new typed
  `McpServerConnectionStatus`). Note the wire's own casing split:
  requirements types are camelCase, config types snake_case — mirrored
  exactly.

## [0.147.2] - 2026-08-21

### Added

- Resnapshot vs `openai/codex@main` (fixes #328): typed
  `mcpServer/event/stream/notification` (an MCP server's own
  notification stream relayed to subscribers —
  `McpServerEventStreamNotification` wrapping
  `McpServerEventNotification`), `InAppBrowserRequirements` with the
  matching `ConfigRequirements.inAppBrowser` +
  `additionalDeveloperInstructions` fields. `ResponseItem`'s
  function-call-output loosening is snapshot-only (that type is
  upstream-internal, never modeled here). `ExecEvent` needs no change:
  the new notification rides the slash passthrough by construction.

## [0.147.1] - 2026-08-19

### Changed

- **`ExecEvent` wire shape v2** (bend-before-freeze with the filing
  consumer, done hours after 0.147.0 published and before anything
  adopted it): lifecycle events now serialize FLAT like real exec JSONL
  (`thread.started` carries `thread_id`; `turn.completed` lifts
  `turn_id`/`status`/`duration_ms`, full typed payloads still ride
  along), and everything unmapped serializes as the proxy-forwarded
  shape `{"type": "<slash method>", "params": …}` instead of a `raw`
  tag — so passthrough renderers keyed on slash-form types work
  unchanged and the load-bearing dot/slash split is preserved. The
  invented `item.agentMessage.delta` / `thread.tokenUsage` dotted tags
  are gone; those notifications ride the slash passthrough as on the
  real proxy wire. Round-trip Deserialize handles the dynamic Raw tag.

## [0.147.0] - 2026-08-19

### Added

- **`version::tested_cli_version()`** — the tested-against CLI release,
  machine-readable from the published artifact. This also fixes the
  runtime version check, whose private const had gone stale at 0.146.0
  while the README said 0.147.0 — the exact drift the new CI lockstep
  clause now prevents.

- **`events` module** (fixes #213): `ExecEvent` — a stable, serializable
  exec-JSONL-style view over app-server notifications
  (`thread.started` / `turn.started|completed|failed` /
  `item.started|completed` / `item.agentMessage.delta` /
  `thread.tokenUsage`), with everything unmapped passing through as
  `ExecEvent::Raw { method, params }` so future notifications degrade to
  raw rather than disappearing. Removes downstream renderers' hand-rolled
  synthetic event structs.
- **`AsyncClient::turn_steer`** (with `thread_resume`, completes #202):
  the last app-server lifecycle call agent-portal still drove through
  raw `request::<>` + `methods::*`. A live test pins `thread_resume`
  reopening a persisted thread across an app-server restart with its
  typed response decoding.

- **Project surface** (upstream 0.147): `Project`/`ProjectRoot`/
  `ProjectChangeType` types, `Thread.project_id`, and typed notifications
  `project/changed` and `thread/project/updated`.
- **Queue + revert notifications**: `thread/queue/changed` (with
  `QueuedSubmission`) and `thread/reverted`, plus
  `autoApprovalReview/strictReviewRequired` — all five wired through
  `Notification` with method constants and `into_envelope` round trips.
- **Per-thread usage types** (stranded on main since the previous
  resnapshot at 0.146.4 — an already-published version, so this release
  finally ships them): `ThreadUsage`, `ThreadUsageBreakdownGroup`,
  `GetAccountTokenUsageParams`, `ImageGenerationFailure`,
  `McpServerOauthClientRegistration`.
- Field additions: `HookMetadata` mcpTool-hook fields (`server`, `tool`,
  `async`) with `HookHandlerType::McpTool`; `ConfigRequirements`
  `chatgptBaseUrl`/`cliAuthCredentialsStore`;
  `McpResourceReadParams`/`Response` `connectorId`/`originCallId`;
  `ModelUpgradeInfo.retirementAt`; `ThreadItem::AgentMessage.delivery`;
  `CodexErrorInfo::MisalignmentPolicyViolation`; `PlanType`
  `edu_plus`/`edu_pro`.

### Changed

- Schema snapshots re-pinned byte-identical to `openai/codex@main`
  (fixes the nightly drift report); crate version tracks the installed
  CLI 0.147.0, live-verified via wirecheck.

## [0.146.4] - 2026-08-05

### Added

- **`auth_local::auth_status_local()`** — best-effort, serde-shaped local
  auth snapshot from `$CODEX_HOME/auth.json` (default `~/.codex/auth.json`):
  `logged_in`, `auth_mode`, display-only `email` and `plan_type` decoded
  (unverified, by design) from the stored id_token's claims, `account_id`,
  `last_refresh`. Exists so status dashboards don't need an app-server
  connection just to render a label — and so the **private-contract risk
  lives in this crate**: the file layout is codex-internal, documented
  loudly as such, unit-tested against a captured fixture, and watched by a
  live integration test that parses the real file (a codex layout change
  becomes a crate patch, not a silent consumer break). Requested by
  agent-portal's login-matrix build; missing file = `Ok(logged_in: false)`;
  garbage JWT degrades to no-label, never an error.

## [0.146.3] - 2026-08-05

Re-snapshots the app-server schema from `openai/codex@main` (fixes #275)
and ships typed account/auth client helpers.

### Added

- **Account/auth client helpers** on `AsyncClient`: `account_read`,
  `account_login_start` (api-key / browser `chatgpt` / `chatgptDeviceCode`
  modes — browser and device flows complete via the
  `account/login/completed` notification), `account_login_cancel`,
  `account_logout`, `account_rate_limits_read`, `account_usage_read`.
  The protocol layer (method constants, params/response types,
  notification samples) already existed; these make it reachable without
  hand-rolling `request()` calls. Live-tested: `account/read` returns the
  active account; rate-limit/usage reads verified wire-correct (this
  environment's token is rejected by the usage backend — the typed
  JSON-RPC error path is exercised instead).

### Changed

- **`InitializeCapabilities`** gains `extensions` (v2) per the upstream
  schema refresh; v1 snapshot picks up `modelSpecialty` on its
  counterpart. (#275)

## [0.146.2] - 2026-08-03

Re-snapshots the app-server schema from `openai/codex@main`, fixing the
drift reported in #256 (which had grown since filing). Schema coverage is
175/175 (100%).

### Added

- **`threadSection/create` / `threadSection/update` / `threadSection/delete`**
  client requests, with generated
  `ThreadSectionCreateParams`/`Response`, `ThreadSectionUpdateParams`/`Response`,
  and `ThreadSectionDeleteParams`/`Response` types, method constants, and
  validated coverage samples — completing the thread-section family next to
  the existing `threadSection/list` and `thread/section/move`.
- **`PluginSearchResult` / `PluginSearchScope`** and
  **`DesktopOnboardingEntrypoint`** generated types (new upstream
  definitions; the latter landed upstream after #256 was filed).
- **`Default` is now derived for every generated struct whose fields are all
  serde-defaultable** (291 types) — any params type that deserializes from
  `{}` can be built with `Params::default()`. Emitted by the codegen itself,
  replacing the hand-written impls that covered only
  `ThreadStartParams` / `TurnStartParams` / `ThreadResumeParams` /
  `ThreadForkParams`. (#203)

### Changed

- **`AccountLoginCompletedNotification`** and `ClientRequest` bodies
  refreshed to the upstream shapes; `ToolRequestUserInputParams` updated in
  the v1 schema snapshot.

## [0.146.1] - 2026-07-31

### Changed

- **Re-snapshotted the Codex app-server schemas** against `openai/codex@main`
  (resolves the codex-schema-drift report, issue #248); both snapshots are
  byte-identical to upstream and schema coverage is 172/172 (100%).
  Purely additive generated-type changes, no new client-request methods:
  new `ExternalAgentDetectedConnectorCandidate` /
  `ExternalAgentDetectedConnectorSource` definitions and additive fields on
  `ExternalAgentConfigDetectResponse`, `CommandAction`, and `PlanType`.

## [0.146.0] - 2026-07-31

### Changed

- **Tested Codex CLI version** bumped to 0.146.0. Verified live: the full
  `codex-codes` integration suite passes against the installed binary with
  `--test-threads=1`.

### Contributors

- Thanks to @ozitrance for the Codex-side `RawAsyncClient` contribution and
  Windows `CREATE_NO_WINDOW` process-launch support that landed in this release
  train.

## [0.145.1] - 2026-07-30

### Added

- `RawAsyncClient` for newline-framed, undecoded access to the Codex app-server
  protocol.
- **`threadSection/list` and `thread/section/move` client requests** — new
  method constants with generated `ThreadSection`,
  `ThreadSectionListParams`/`Response`, and
  `ThreadSectionMoveParams`/`Response` types.
- **New generated definitions**: `PluginDisabledReason`, `ThreadSearchSortKey`,
  `ExternalAgentConfigImportHistoryRecordSuccessParams` /
  `RecordTypeResultParams`; additive fields across `Thread`,
  `ThreadListParams`, `ThreadMetadataUpdateParams`, `PlanType`, and the
  plugin/import types.

### Changed

- On Windows, Codex app-server launches and version checks now use
  `CREATE_NO_WINDOW` to avoid opening console windows.
- **Re-snapshotted the Codex app-server schemas** against `openai/codex@main`
  (resolves the codex-schema-drift report, issue #241); both snapshots are
  byte-identical to upstream and schema coverage is 172/172 (100%).

## [0.145.0] - 2026-07-27

Version jumps 0.143.6 → 0.145.0 to re-align with the tested Codex CLI
version, per the crate's versioning convention.

### Changed

- **Tested Codex CLI version** bumped to 0.145.0. Verified live: the full
  integration suite passes against the installed binary (protocol-level
  suite in one environment, model-turn tests under live auth in another;
  one startup flake observed under sandboxed parallel runs — run the live
  suite with `--test-threads=1`).

### Added

- `AppServerBuilder::env` and `envs` for configuring the app-server process
  environment.
- `AppServerBuilder::build_command` and `build_command_sync`, plus
  `AsyncClient::new` and `SyncClient::new`, for customizing and spawning the
  app-server separately from client construction.

### Changed

- Shared dependencies and lint policy moved to the workspace root: `serde`,
  `serde_json`, `thiserror`, `tokio`, `log`, `which`, and dev `env_logger` /
  `jsonschema` are now `{ workspace = true }`, and the crate opts into
  `[workspace.lints]` (`unsafe_code = "deny"`). No dependency version changes.

## [0.143.6] - 2026-07-25

Re-snapshot of the app-server schema from `openai/codex@main`, resolving the
nightly drift report (#232). Snapshots are byte-identical to upstream again
and schema coverage is 170/170 (100%).

### Added

- **`externalAgentConfig/import/recordHistory` client request** — new method
  constant (`methods::EXTERNALAGENTCONFIG_IMPORT_RECORDHISTORY`) with
  generated `ExternalAgentConfigImportHistoryRecordParams`/`Response` types.
- **`BrowserUseRequirements`** definition (carried on `ConfigRequirements`
  as the new optional `browser_use` field).
- Additive fields across `AppToolSummary`, `ConfigBatchWriteParams`,
  `ExternalAgentConfigImportHistory`, `ExternalAgentConfigImportParams`,
  `PlanType`, `PluginShareContext`, `PluginShareSaveResponse`,
  `SkillInterface`, and `ThreadItem`.

## [0.143.5] - 2026-07-22

Re-snapshot of the app-server schema from `openai/codex@main`, resolving the
nightly drift report (#199). Snapshots are byte-identical to upstream again
and schema coverage is back to 100%.

### Added

- **`app/read` and `app/installed` client requests** — new method constants
  (`methods::APP_READ`, `methods::APP_INSTALLED`) with generated
  `AppsReadParams`/`AppsReadResponse` and
  `AppsInstalledParams`/`AppsInstalledResponse` types, plus supporting
  `ConnectorMetadata`, `InstalledApp`, and `AppToolSummary` definitions.
- **New generated definitions**: `CodexResponseHandoffMode`,
  `FeedbackRequirements`, `PathUri`, `ThreadRealtimeInitialItem`.
- Additive fields across `Account`, `ConfigRequirements`,
  `ConfiguredHookHandler`, `ContentItem`, `HookEventName`, `HookMetadata`,
  `InputModality`, `ManagedHooksRequirements`, `PluginListParams`,
  `PluginSummary`, `UserInput`, and the external-agent-config params.

### Changed

- **Breaking**: `ReviewDecision::Denied` is now a struct variant carrying a
  required `rejection: String` (wire shape
  `{"decision":{"denied":{"rejection":...}}}`). The
  `ExecCommandApprovalResponse::denied()` and
  `ApplyPatchApprovalResponse::denied()` constructors now take the rejection
  message as an argument.

### Removed

- **Breaking**: `AmazonBedrockCredentialSource` — removed upstream.

## [0.143.4] - 2026-07-16

Combines the `agent-portal` audit ergonomics (originally staged as an
unreleased 0.143.3) with a fresh upstream schema re-snapshot.

### Added

- **`ServerMessage::from_json_str` / `from_value`** — parse a raw app-server
  frame into a typed [`ServerMessage`] without a live client, reusing the same
  dispatch the client runs. Server-initiated notifications and requests decode
  to their typed variants (unknown methods route to `Unknown`); a JSON-RPC
  response/error frame returns `Error::Protocol`. Unblocks replay, recovery,
  and fixture-based tests downstream. (#209)
- **`Notification::turn_id() -> Option<&str>`** — read the turn id a
  notification is scoped to straight from its typed fields (`turn.id` for the
  turn-lifecycle notifications, the flat `turnId` for the streaming ones),
  instead of round-tripping through `into_envelope()` and poking
  `serde_json::Value`. This is the id `turn/interrupt` needs. (#205)
- **`Notification::thread_item() -> Option<&ThreadItem>`** — typed access to the
  item carried by `item/started` / `item/completed`, so event adapters don't
  reserialize items back into JSON. (#213)
- **`Default` for `ThreadStartParams`, `TurnStartParams`, `ThreadResumeParams`,
  and `ThreadForkParams`** — construct empty request params with
  `Params::default()` instead of spelling out every `None` field. (#206)
- **`accept()` / `decline()` / `cancel()` / `approved()` / `denied()` /
  `abort()` constructors** on the approval-response payloads
  (`FileChangeRequestApprovalResponse`,
  `CommandExecutionRequestApprovalResponse`, `ExecCommandApprovalResponse`,
  `ApplyPatchApprovalResponse`), so callers respond to approval requests
  without hand-rolling `serde_json` `decision` objects. (#212)
- **`Notification::ThreadEnvironmentConnected` / `ThreadEnvironmentDisconnected`**
  — typed variants for the new `thread/environment/connected` and
  `thread/environment/disconnected` server notifications (both carry
  `EnvironmentConnectionNotification`). Schema coverage back to 100%.

### Changed

- **Re-snapshotted the Codex app-server schemas** against `openai/codex@main`;
  both `codex_app_server_protocol{,.v2}.schemas.json` are byte-identical to
  upstream again and the typed structs/samples were regenerated. Pulls in 6 new
  definitions (`EnvironmentConnectionNotification`, `ScheduledTaskSummary` /
  `ScheduledTaskSchedule` / `ScheduledTaskWeekday`,
  `ExternalAgentImportedConnectorCandidate` / `ExternalAgentImportedConnectorSource`),
  additive token/memory fields (e.g. `cacheWriteInputTokens` on
  `TokenUsageBreakdown`, `memory` / `scheduledTasks` / `spendControlReached`),
  and drops the upstream-removed `templateId` from `McpToolCallAppContext`.

## [0.143.2] - 2026-07-11

### Added

- **`CodexModel`** — convenience enum for the Codex model catalog, keyed by
  human-friendly names (`Gpt56Sol`, `Gpt56Terra`, `Gpt56Luna`, `Gpt55`,
  `Gpt54`, `Gpt54Mini`, `Gpt52`, `CodexAutoReview`), taken from
  `openai/codex@main`'s bundled `models-manager/models.json` (2026-07-11).
  `cli_arg()` returns the slug for `codex -m` / `ThreadStartParams.model`,
  `display_name()` the catalog's display name, and `Custom(String)` passes
  unknown slugs through. Re-exported at the crate root.

## [0.143.1] - 2026-07-10

### Changed

- **Re-snapshotted the Codex app-server schemas** against `openai/codex@main`
  (resolves #195). `LoginAccountParams` and `LoginAccountResponse` gained an
  `amazonBedrock` account variant (`apiKey` + `region` on params). Regenerated
  `protocol_generated/{mod,types,samples}.rs`; schema coverage remains 165/165
  (100%) and the drift check reports byte-identical.

## [0.143.0] - 2026-06-27

### Added

- **`McpServerStartupFailureReason`** enum (`reauthenticationRequired`) and a new
  `failure_reason` field on `McpServerStatusUpdatedNotification`, distinguishing
  why an MCP server failed to start.
- **`ModelsRequirements`** / **`NewThreadModelDefaults`** types and a `models`
  field on `ConfigRequirements`, carrying default model / reasoning-effort /
  service-tier for new threads.
- **`PluginSource::Npm`** variant (`package`, optional `registry` / `version`)
  for npm-sourced plugins.
- New optional fields on existing types: `thread_id` on
  `McpServerOauthLoginCompletedNotification` and `McpServerOauthLoginParams`;
  `action_name`, `app_name`, and `template_id` on `McpToolCallAppContext`;
  `last_turn_id` on `ThreadForkParams`.

### Changed

- Re-snapshotted `codex_app_server_protocol{,.v2}.schemas.json` from
  `openai/codex@main` (commit `6509f314`, 2026-06-26), regenerating the typed
  structs (resolves the codex-schema-drift report, issue #172). Schema coverage
  remains 165/165 (100%).
- Bumped tested Codex CLI version to `0.143.0`.
- Enriched the crate description, `keywords`, and `categories` for crates.io
  discoverability (agent / Codex / OpenAI / async terms).

## [0.142.0] - 2026-06-24

### Added

- **`Notification::ExternalAgentConfigImportProgress`** — typed variant for the
  new `externalAgentConfig/import/progress` server notification, reporting
  per-item-type successes and failures while an external-agent config import
  runs.
- **`Notification::ModelSafetyBufferingUpdated`** — typed variant for the new
  `model/safetyBuffering/updated` server notification (transient, not persisted
  to rollout history; carries `showBufferingUi` and an optional `fasterModel`).
- **`account/rateLimitResetCredit/consume` request** — `ConsumeAccountRateLimitResetCreditParams`
  / `ConsumeAccountRateLimitResetCreditResponse` for redeeming an earned
  rate-limit reset credit (idempotency-key based; refetch `account/rateLimits/read`
  afterward).
- **`account/workspaceMessages/read` request** — `GetWorkspaceMessagesResponse`
  / `WorkspaceMessage` for fetching active ChatGPT workspace messages.
- **`externalAgentConfig/import/readHistories` request** —
  `ExternalAgentConfigImportHistoriesReadResponse` for reading prior
  external-agent config import histories.

### Changed

- Re-snapshotted `codex_app_server_protocol{,.v2}.schemas.json` from
  `openai/codex@main` (commit `134646ef`, 2026-06-24), regenerating the typed
  structs (resolves the codex-schema-drift report, issue #166). This pulls in
  25 new definitions and 36 changed ones across the v2 bundle, including richer
  external-agent config import progress/history reporting (per-type
  success/failure), workspace messages, transient model safety-buffering
  notifications, remote-control and multi-agent type additions, and expanded
  rate-limit reset-credit support. Schema coverage is back to 165/165 (100%).
- Bumped tested Codex CLI version to `0.142.0`.

## [0.137.4] - 2026-06-11

### Added

- **`thread/delete` request** — `thread_delete()` on both `AsyncClient` and
  `SyncClient`, with `ThreadDeleteParams` / `ThreadDeleteResponse`.
- **`Notification::ThreadDeleted`** — typed variant for the new
  `thread/deleted` server notification.
- **`ThreadItem::SubAgentActivity`** item variant and the
  `SubAgentActivityKind` enum (started / interacted / interrupted).
- **`AuthMode::BedrockApiKey`** auth-mode variant.

### Changed (breaking)

- **`ThreadSource`** is now an open transparent newtype `ThreadSource(pub
  String)` instead of a closed enum, matching upstream's move to a free-form
  string. Consumers matching on the old `User`/`Subagent` variants should
  compare against the string value instead.
- Re-snapshotted `codex_app_server_protocol{,.v2}.schemas.json` from
  `openai/codex@main` (commit `f4278010`, 2026-06-11), regenerating the typed
  structs (resolves the codex-schema-drift report). This is a strict superset
  of the rust-v0.139.0 release schema — everything in CLI 0.139.0 is modeled,
  plus the not-yet-released thread/delete, SubAgentActivity, ThreadSource,
  and BedrockApiKey changes. Schema coverage is back to 160/160 (100%).

## [0.137.3] - 2026-06-08

### Changed

- Release/version bump to publish alongside `claude-codes`; no library or
  schema changes since 0.137.2.

## [0.137.2] - 2026-06-08

### Changed

Re-snapshotted the Codex app-server schema from `openai/codex@main`; both
snapshots are byte-identical to upstream again. The only wire change:
`McpServerStatusUpdatedNotification` gains an optional
`thread_id: Option<String>` field. Schema coverage stays at 100%.

## [0.137.1] - 2026-06-08

### Added

Typed client helpers mirroring `thread_start`, so callers no longer need to
drop down to the low-level `request::<P, R>` primitive:

- `AsyncClient::thread_resume` / `SyncClient::thread_resume` (`thread/resume`)
- `AsyncClient::thread_fork` / `SyncClient::thread_fork` (`thread/fork`)

## [0.137.0] - 2026-06-07

### Changed (breaking)

Re-snapshotted the Codex app-server schema from `openai/codex@main` (Codex
CLI 0.137.0) and regenerated every wire type. The snapshot is now
byte-identical to upstream. 31 definitions were added, 4 removed
(`PermissionProfile`, `PermissionProfileFileSystemPermissions`,
`PermissionProfileNetworkPermissions`, `ProfileV2`), and 40 definition
bodies changed.

- `TurnStartParams` gains a `client_user_message_id: Option<String>` field;
  struct-literal construction must supply it.

### Added

Modeled the new protocol methods so schema coverage stays at 100%:

- Client requests: `account/usage/read`, `permissionProfile/list`,
  `plugin/installed`, `skills/extraRoots/set`, `thread/goal/get`,
  `thread/goal/set`, `thread/goal/clear`.
- Notifications: `thread/settings/updated` (`Notification::ThreadSettingsUpdated`)
  and `turn/moderationMetadata` (`Notification::TurnModerationMetadata`).

## [0.129.3] - 2026-05-17

### Changed (breaking)

The schema-driven codegen now owns every wire type. The hand-written
shadows in `protocol.rs` that pre-dated the codegen are gone, and the
allowlist mechanism that exempted them is gone with them. Names that
diverged from upstream now match what the schema defines, and consumers
move to those names. Notable renames:

- `CommandExecutionApprovalParams`/`Response` → `CommandExecutionRequestApprovalParams`/`Response`
- `FileChangeApprovalParams`/`Response`       → `FileChangeRequestApprovalParams`/`Response`
- `CommandApprovalDecision`                   → `CommandExecutionApprovalDecision`
- `CmdOutputDeltaNotification`                → `CommandExecutionOutputDeltaNotification`
- `ReasoningDeltaNotification`                → `ReasoningSummaryTextDeltaNotification`
- `McpServerStartupStatusUpdatedNotification` → `McpServerStatusUpdatedNotification`
- `RateLimits`                                → `RateLimitSnapshot`
- `TokenUsage`                                → `ThreadTokenUsage`
- `TokenCounts`                               → `TokenUsageBreakdown`

Field renames worth flagging:

- Approval-params id field `call_id`              → `item_id`
- `TurnStartParams.reasoning_effort`              → `effort`
- Several params types gained additional optional fields that exist
  upstream (`started_at_ms`, `grant_root`, `request_attestation`,
  `command_actions`, `proposed_execpolicy_amendment`, etc.).

`ThreadStartParams::default()` no longer exists; construct an empty
params payload via `serde_json::from_value(serde_json::json!({}))?` (or
list every `Option<…>` field explicitly).

`ThreadStartResponse::thread_id()` removed; access `.thread.id` directly.

`ThreadItem` now uses upstream's inline struct-variant shape
(`ThreadItem::CommandExecution { command, .. }`) rather than the
tuple-variant shape (`ThreadItem::CommandExecution(item)`). The
exec-protocol JSONL parser still uses the original tuple-variant layout
via `codex_codes::io::items::ThreadItem` (the `io` module is now
`pub mod`).

### Added

- **Codegen handles every schema shape** — extended `scripts/codegen_protocol.py`
  with handlers for bare-string newtypes, `oneOf` of pure string enums
  (single- or multi-value), `oneOf` mixing string enums with single-key
  object wrappers, `oneOf` of objects discriminated on a non-`type`
  key (e.g. `kind`), and top-level `anyOf` (untagged Rust enums). The
  number of opaque `pub struct Foo(pub Value)` fallback stubs in the
  generated output dropped from 28 to 0.
- **Schema-required fields tolerate missing wire payloads** — required
  fields whose Rust type already implements `Default` (`String`, `i64`,
  `bool`, `Vec`, `Option`, `Value`, `BTreeMap`) gain `#[serde(default)]`
  so codex's omit-when-empty behavior round-trips without losing types.
  Required fields whose type isn't `Default`-able stay strict.
- **`test_async_client_writes_compilable_quicksort`** — live integration
  test that drives the agent through writing `quicksort.rs`, handling
  every approval request, then verifying the produced source compiles
  with `rustc --edition 2021`.

### Removed

- The `HAND_WRITTEN` allowlist in `scripts/codegen_protocol.py` is gone.
  Any type that appears in the upstream schema is emitted by the codegen;
  any type that doesn't lives in `crate::io` or `crate::jsonrpc`.
- All hand-written wire-type definitions in `protocol.rs`. The module is
  now a re-export shim plus the JSON-RPC method-name constants.
- One stale unit test (`parse_error_carries_method_and_params_for_server_request_with_missing_field`)
  whose premise (missing required field is a deserialization error) no
  longer matches the codegen's permissive treatment of schema-required
  fields.

## [0.129.2] - 2026-05-16

### Added

- **`AppServerBuilder::config_override(key, value)`** — repeatable; appends a `-c key=value` *global* codex flag (placed before `app-server` since `-c` is parsed as a global option, not a subcommand arg). Closes [#135](https://github.com/meawoppl/rust-code-agent-sdks/issues/135). Unblocks consumers like agent-portal that need to pass e.g. `("sandbox_mode", "workspace-write")` or `("approval_policy", "on-request")` at spawn time — previously the only way to do this was to fork the crate or shell out around it.
- **`AppServerBuilder::extra_args(args)`** — appends raw additional args *after* `--listen stdio://` so they land as `app-server` subcommand args. The seam for any flag the SDK doesn't model yet (`--strict-config`, future `--session-source app-server`, etc.).

Both follow the existing `ClaudeCliBuilder` patterns in the sibling crate: `key: K, value: V` with `K: Into<String>`, `V: Into<String>` for the keyed variant; `<I, S: Into<String>>` for the iterable variant.

Values are passed to codex unparsed — codex tries TOML, falls back to raw string. Caller is responsible for any quoting/escaping (e.g. arrays: `r#"["disk-full-read-access"]"#`).

## [0.129.1] - 2026-05-15

### Added

- **Schema-driven codegen pipeline** — `scripts/codegen_protocol.py` reads the upstream JSON Schema bundles (`codex_app_server_protocol{,.v2}.schemas.json`), walks every reachable definition from `ServerNotification.oneOf`, `ClientRequest.oneOf`, and `ServerRequest.oneOf`, and emits fully-typed Rust structs / enums + a per-method sample registry into `src/protocol_generated/`.
- **`src/protocol_generated/types.rs`** — ~4.5k lines, hundreds of typed structs/enums for every wire type reachable from any modeled method. Re-exported as part of `codex_codes::protocol`.
- **`src/protocol_generated/samples.rs`** — one minimal-valid JSON sample per JSON-RPC method, used by the scorecard to assert each typed struct matches the schema's params definition.
- **ServerRequest dispatch expanded to all 10 approval-flow methods** — adds `ToolRequestUserInput`, `McpServerElicitationRequest`, `PermissionsRequestApproval`, `ItemToolCall`, `ChatgptAuthTokensRefresh`, `AttestationGenerate`, `ApplyPatchApproval`, `ExecCommandApproval` variants alongside the existing `CmdExecApproval` and `FileChangeApproval`.
- **Scorecard now tracks the ServerRequest envelope** in addition to ServerNotification and ClientRequest.

### Changed

- **`PatchChangeKind`** — Switched from a bare string enum to the internally-tagged shape codex actually emits: `{"type":"add"}`, `{"type":"delete"}`, `{"type":"update","move_path":...}`. Fixes [issue #128](https://github.com/meawoppl/rust-code-agent-sdks/issues/128)'s `unknown variant 'type'` reports. Test fixtures regenerated.
- **`FileUpdateChange`** — Added the required `diff: String` field that upstream sends. Defaulted to empty string for back-compat when parsing older payloads.
- **The 29 previously-`Value`-stub notification types** (`AccountUpdatedNotification`, `AppListUpdatedNotification`, `CommandExecOutputDeltaNotification`, the `thread/realtime/*` family, etc.) are now fully field-typed via the codegen output.

### Coverage scorecard

```
modeled:        149/149 (100%) — every server notification + client request + server request method
with sample:    149/149 (100%) — every modeled method's sample validates against the schema
```

## [0.129.0] - 2026-05-15

### Added

- **100% method coverage** of the Codex app-server v2 JSON Schema. Every method enumerated in `ServerNotification.oneOf` (63) and `ClientRequest.oneOf` (76) is now modeled — 139/139.
- **`cargo run --example schema_coverage`** scorecard tool that walks the upstream JSON Schema bundle, cross-references against the crate's typed surface, and reports `✓` (modeled + sample validates) / `◐` (modeled, no sample yet) / `⚠` (drift) / `✗` (missing) per method. Override the schema path with `CODEX_SCHEMA_PATH=/path/to/freshly-generated.json` to validate against a fresh schema.
- **Typed notification variants** for the 48 previously-unmodeled methods: `item/fileChange/patchUpdated`, `item/plan/delta`, `turn/plan/updated`, `turn/diff/updated`, `item/reasoning/summaryPartAdded`, `item/reasoning/textDelta`, `mcpServer/oauthLogin/completed`, `account/login/completed`, `account/updated`, `app/list/updated`, `command/exec/outputDelta`, `configWarning`, `deprecationNotice`, `externalAgentConfig/import/completed`, `fs/changed`, `fuzzyFileSearch/session{Completed,Updated}`, `guardianWarning`, `hook/{started,completed}`, `item/autoApprovalReview/{started,completed}`, `item/commandExecution/terminalInteraction`, `item/mcpToolCall/progress`, `model/{rerouted,verification}`, `process/{exited,outputDelta}`, `serverRequest/resolved`, `skills/changed`, `thread/{archived,closed,unarchived,compacted,goal/{updated,cleared},name/updated}`, the `thread/realtime/*` family (8 variants), `warning`, `windows/worldWritableWarning`, `windowsSandbox/setupCompleted`. All wired through `Notification::from_envelope()`, `into_envelope()`, and the strict typed-message audit.
- **Method-name constants** for all 70 previously-unmodeled client → server requests under `protocol::methods` (e.g. `THREAD_LIST`, `FS_WRITEFILE`, `COMMAND_EXEC`, `MCPSERVER_TOOL_CALL`, the `plugin/*`, `marketplace/*`, `experimentalFeature/*`, and `account/*` families).
- **`jsonschema` dev-dependency** powering the scorecard's wire-shape validation.
- **Workspace snapshot** of the upstream `codex_app_server_protocol.v2.schemas.json` at `codex-codes/tests/schemas/` so the scorecard runs offline.

### Changed

- Many new notification stubs use `#[serde(transparent)] pub struct Foo(pub Value)` so the wire shape is preserved end-to-end while field-level typing is deferred. Upgrade path is mechanical: replace the `Value` payload with named fields when callers need them; the dispatch surface doesn't change.

### Notes

- **Drift findings surfaced by the scorecard but not fixed here**:
  - `PatchChangeKind` in `io/items.rs` is still a bare string enum; upstream moved to an internally-tagged object enum with `{"type":"update","move_path":...}`. Fixing requires regenerating the test fixtures against a live Codex CLI. Root cause of [issue #128](https://github.com/meawoppl/rust-code-agent-sdks/issues/128)'s `unknown variant 'type'` reports.
  - `FileUpdateChange` is missing the required `diff: String` field upstream now sends.
- The scorecard reports `1/139 (1%)` with validating samples — only `error`. Sample registry is open to grow in follow-ups; each new sample drift-checks one more method end-to-end.

## [0.128.1] - 2026-05-15

### Added

- **`ParseError` struct** — Carries `raw_line`, `raw_json`, `error_message`, and an optional `method` for parsing failures, mirroring [`claude_codes::ParseError`](https://docs.rs/claude-codes/latest/claude_codes/struct.ParseError.html). Two constructors:
  - `ParseError::from_line(line, error)` — for bare-JSON / envelope-shape failures; populates `raw_json` if the line was valid JSON.
  - `ParseError::from_envelope(method, params, error)` — for typed-decode failures whose envelope parsed but whose `params` did not match; preserves the JSON-RPC `method` and `params`, and reconstructs a wire-equivalent `raw_line` for bug reports.
- **Regression tests in `tests/integration_tests.rs`** — three new tests that pin the exact code path used by `next_message`, including one reproducing the `missing field "callId"` failure mode from issue #128.

### Changed

- **`Error::Deserialization`** is now `Error::Deserialization(ParseError)` (was `Error::Deserialization(String)`). Code that matched the previous string payload should read `pe.error_message` / `pe.raw_line` / `pe.method` instead. Shipped as a patch — pre-1.0 crate, only this workspace's `cc-proxy` is a known downstream consumer.
- **`AsyncClient::next_message` / `SyncClient::next_message`** — On typed-decode failures (`Notification::from_envelope` / `ServerRequest::from_envelope`), the error now carries the original `method` and `params` via `Error::Deserialization(ParseError)` instead of dropping them in an opaque `Error::Json(serde_json::Error)`. Consumers can render the offending frame for bug reports without snooping `DEBUG`-level tracing for the raw line (fixes #128).

## [0.128.0] - 2026-05-14

Version jumps from 0.101.x into the 0.1xx range that tracks the Codex CLI it
targets (same convention as the sibling `claude-codes` crate, which mirrors
the Claude Code CLI version). Released as `0.128.0` rather than `0.130.0`
intentionally — the bindings have only been validated against a single live
turn so far and the underlying behavior is still evolving; sitting a couple
of patch numbers behind the CLI leaves room to bump in lockstep once the
typed surface is more battle-tested.


### Added

- **Typed message dispatch** — New module [`crate::messages`] introduces closed enums [`Notification`] and [`ServerRequest`] that wrap the per-method param structs. The clients now return the typed [`ServerMessage`] from `next_message()`/`events()` instead of the loose `{ method, params }` shape. Mirrors the [`ContentBlock`]-style dispatch in the sibling `claude-codes` crate: hand-written `Serialize`/`Deserialize` impls inspect the `method` discriminant, route known cases through their typed struct, and route unknown methods to an `Unknown { method, params }` fallback for forward compatibility. Known methods whose payload doesn't fit error loudly — the typing contract is enforced.
- **New typed notifications** — `AccountRateLimitsUpdatedNotification` (`account/rateLimits/updated`), `McpServerStartupStatusUpdatedNotification` (`mcpServer/startupStatus/updated`), `RemoteControlStatusChangedNotification` (`remoteControl/status/changed`). The app-server emits all three during normal operation; previously they fell through to the raw fallback.
- **`RateLimits` / `RateLimitWindow` / `TokenCounts`** — Supporting structs for the above and for the new nested `TokenUsage` shape.
- **`UserMessageItem` / `UserMessageContent`** — Added `ThreadItem::UserMessage` variant for the user-prompt item the app-server emits at the start of each turn (the exec JSONL protocol doesn't typically emit this).
- **Strict typed-message audit test** — `tests/live_client_tests.rs::test_typed_message_audit_strict` runs a real turn and asserts that every notification and server request resolves to a typed variant (no `Unknown`).

### Fixed

- **`ThreadStartedNotification`** — Was `{ thread_id: String }`; the wire actually sends `{ thread: ThreadInfo }` with the full info object.
- **`TurnStartedNotification` / `TurnCompletedNotification`** — Had a top-level `turn_id` field that doesn't exist on the wire (the id lives inside `turn.id`). Both now carry `{ thread_id, turn: Turn }`.
- **`ThreadStatusChangedNotification` / `ThreadStatus`** — Status was modeled as a bare string enum; the wire actually sends an internally-tagged enum (`{"type":"idle"}`, `{"type":"active","activeFlags":[]}`). `ThreadStatus` is now `#[serde(tag = "type")]` with the `Active` variant carrying `active_flags`.
- **`ThreadTokenUsageUpdatedNotification`** — Field was named `usage` but the wire sends `tokenUsage`. The notification also carries `turn_id` which wasn't modeled. Plus the inner `TokenUsage` is actually a wrapper of `{last, total, modelContextWindow}` over a `TokenCounts` struct with `inputTokens`, `outputTokens`, `cachedInputTokens`, `reasoningOutputTokens`, `totalTokens` — restructured accordingly.
- **`ItemStartedNotification` / `ItemCompletedNotification`** — Now include `started_at_ms` / `completed_at_ms` from the wire.
- **`CommandExecutionItem`** — Was snake_case-only (`aggregated_output`, `exit_code`); the app-server protocol uses camelCase. Now carries `#[serde(rename_all = "camelCase")]` with snake_case aliases so both protocols deserialize cleanly. `aggregated_output` is now `Option<String>` since the app-server sends `null` while a command is still in progress.

### Changed (breaking)

- **`ServerMessage` shape** — `ServerMessage::Notification { method, params }` is now `ServerMessage::Notification(Notification)`; `ServerMessage::Request { id, method, params }` is now `ServerMessage::Request { id, request: ServerRequest }`. Update call sites to match on the typed enum variants instead of method-string comparisons.
- **`CommandExecutionItem.aggregated_output`** — Type changed from `String` to `Option<String>` (see above).
- **`TokenUsage`** — Restructured from a flat counts struct to `{last, total, modelContextWindow}` over `TokenCounts`. Old direct field access (`usage.input_tokens`) becomes `usage.last.input_tokens` or `usage.total.input_tokens`.
- **`ThreadStatus`** — Now a `#[serde(tag = "type")]` enum; the `Active` variant has an `active_flags: Vec<Value>` field. Pattern matches need updating.

## [0.101.2] - 2026-05-14

### Fixed

- **Stderr pipe deadlock** — `AsyncClient` and `SyncClient` now drain the app-server's stderr in a background task/thread instead of leaving it pinned to an unread `BufReader`. The Codex CLI emits ~200 KB/s of tracing to stderr, which would fill the ~64 KB kernel pipe within a fraction of a second and block the child process — manifesting as the client hanging on the first non-trivial request. Drained lines are forwarded through the `log` crate at the level encoded in the line (`error!`/`warn!`/`debug!`/`trace!`), with ANSI color codes stripped. INFO tracing (the vast majority of volume) is routed to `trace!` so `RUST_LOG=info` stays quiet by default while WARN/ERROR remain visible.

### Removed

- **`AsyncClient::take_stderr()`** — Replaced by automatic background draining; the method is incompatible with the new design and is removed without a deprecation cycle (no known external callers).

## [0.101.1] - 2026-03-17

### Added

- **Binary path resolution via `which`** — `AppServerBuilder::spawn()` and `spawn_sync()` now resolve non-absolute binary paths using `which` at spawn time, producing a clear `BinaryNotFound` error instead of an opaque OS "file not found" (#102)
- **`Error::BinaryNotFound`** — New error variant for when the CLI binary isn't found on PATH

### Changed

- **`spawn_sync()` return type** — Now returns `crate::error::Result<Child>` instead of `std::io::Result<Child>` for consistent error handling

## [0.101.0] - 2026-02-23

### Added

- **`initialize` handshake** — `AsyncClient::start()` and `SyncClient::start()` now send the required `initialize` request followed by an `initialized` notification before returning, fixing compatibility with Codex CLI 0.104.0+ which requires this handshake before accepting other methods (#87)
- **`InitializeParams`, `InitializeResponse`, `ClientInfo`, `InitializeCapabilities`** — New protocol types for the initialization handshake
- **`AsyncClient::spawn()` / `SyncClient::spawn()`** — Low-level constructors that skip automatic initialization, for callers that need custom `InitializeParams`
- **`AsyncClient::initialize()` / `SyncClient::initialize()`** — Explicit initialization method for use with `spawn()`
- **`methods::INITIALIZE` / `methods::INITIALIZED`** — Method name constants for the initialization handshake
- **`ThreadInfo`** — New struct for thread metadata returned inside `ThreadStartResponse`
- **Integration tests** — Live client tests against a real Codex app-server process (behind `integration-tests` feature flag)

### Changed

- **`ThreadStartResponse`** — Updated to match the actual app-server wire format: now contains a `thread: ThreadInfo` field with the thread ID and metadata, plus optional `model` field. Use `response.thread_id()` to get the thread ID.

### Breaking

- `ThreadStartResponse.thread_id` field replaced by `ThreadStartResponse.thread_id()` method

## [0.100.1] - 2026-02-21

### Changed

- **Replaced `codex exec` with `codex app-server` JSON-RPC protocol** — The crate now wraps `codex app-server --listen stdio://` instead of the one-shot `codex exec --json -`. This enables multi-turn conversations, approval flows, and streaming notifications.

### Added

- **`jsonrpc` module** — JSON-RPC message types (`JsonRpcMessage`, `JsonRpcRequest`, `JsonRpcResponse`, `JsonRpcError`, `JsonRpcNotification`, `RequestId`) matching the app-server wire format (no `"jsonrpc":"2.0"` field)
- **`protocol` module** — App-server v2 protocol types including thread/turn lifecycle params, server notifications, approval flow types, and method name constants
- **`AppServerBuilder`** — Replaces `CodexCliBuilder` for spawning the long-lived app-server process
- **Multi-turn `AsyncClient`** — JSON-RPC client with `thread_start`, `turn_start`, `turn_interrupt`, `thread_archive`, `respond`, and `next_message` methods
- **Multi-turn `SyncClient`** — Blocking counterpart with the same API surface
- **Approval flow support** — `CommandExecutionApprovalParams/Response` and `FileChangeApprovalParams/Response` for handling server-to-client approval requests
- **Streaming delta notifications** — `AgentMessageDeltaNotification`, `CmdOutputDeltaNotification`, `FileChangeOutputDeltaNotification`, `ReasoningDeltaNotification`
- **camelCase serde aliases** on `ThreadItem` variants and status enums for app-server compatibility (snake_case exec format still supported)
- **`Declined` variant** on `CommandExecutionStatus` for commands rejected via approval flow
- **Comprehensive documentation** — Module-level docs with examples, lifecycle guides, error conditions, notification reference tables, and rustdoc examples across all public modules

### Removed

- `CodexCliBuilder` (replaced by `AppServerBuilder`)
- One-shot exec client API

## [0.100.0] - 2026-02-17

### Added

- Initial release of `codex-codes` crate
- Typed Rust bindings for the OpenAI Codex CLI JSON protocol
- `ThreadEvent` and `ThreadItem` types for parsing exec-format JSONL events
- `ThreadOptions` configuration types (`ApprovalMode`, `SandboxMode`, `WebSearchMode`)
- Sync and async clients wrapping `codex exec --json -`
- Feature flags: `types` (WASM-compatible), `sync-client`, `async-client`
- Integration tests with captured protocol message test cases
- Version compatibility checking against installed Codex CLI
