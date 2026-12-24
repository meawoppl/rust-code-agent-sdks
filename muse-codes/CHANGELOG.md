# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.5.5] - 2026-12-24

Re-pin to Muse Code **1.5.5** (`1.5.5-R11585.1`, from 1.5.4-R11531.1). No
API changes and no journal wire drift: the stream fingerprint matches the
snapshot, and the live suite passed against 1.5.5.
`muse exec --list-models` lists the same five Meta models, all in
`MuseModel`. The MSP (`muse serve`) schema gained three optional
experimental fields, which are unmodeled here:
`InitializeResult.logFormatGeneration`, `Item.localTrim` and
`Item.statusOperation`.

## [1.5.4] - 2026-12-22

Re-pin to Muse Code **1.5.4** (`1.5.4-R11531.1`, from 1.5.1-R11278.1).

### Added

- `RunUsage::children`: `run.usage` now carries a `children` key (subagent
  usage rollup). Every observed run sends `null`, including a meta run that
  spawned a native subagent, so the value is kept as an opaque
  `Option<Value>`: `None` when the key is absent (pre-1.5.4), `Some(Null)`
  for a wire `null`, so both shapes round-trip.
- `test_cases/echo_basic_1_5_4.jsonl` echo-provider capture.

No other journal drift: the stream fingerprint differs only in this key.
`muse exec --list-models` lists the same five Meta models, all in
`MuseModel`. The MSP (`muse serve`) schema changes are additive and
unmodeled here: `WorkflowChild.totalTokens` plus description text. The
`--trust-workspace` help text now notes that it also starts MCP servers.

## [1.5.1] - 2026-12-18

Re-pin to Muse Code **1.5.1** (`1.5.1-R11278.1`, from 1.5.0-R11039.1).
No journal wire drift: the stream fingerprint matches the snapshot, a live
`muse-spark-1.3` turn emits the same record kinds and payload keys, the
live suite passes and `wirecheck run muse` passes 17/17. `muse exec
--list-models` lists the same five Meta models, all in `MuseModel`. The MSP
(`muse serve`) schema changes are additive and unmodeled here:
`session/list` `sort` / `appliedSort` (`SessionListSort`: `updated`,
`created`) and `otherWorkspacesHaveSessions`, `reportedModelId` on
session token-usage params, the `mxp` extension entry removed, and
`compatibilityEpoch` 1 → 2.

### Changed

- `MuseExecBuilder::preset` docs: Muse Code 1.5.1 no longer ships the
  `openai-apply-patch` preset. Presets still pass through verbatim
  (regression test `preset_passes_through_verbatim`).
- `MuseExecBuilder::reasoning_effort` docs: when unset, 1.5.1 prefers a
  tier saved in `settings.json` over the Meta model's own default.

## [1.5.0] - 2026-12-16

Re-pin to Muse Code **1.5.0** (`1.5.0-R11039.1`, from 1.4.28-R10562.1).
No wire drift. `muse --help`, `muse exec --help` and `muse schema --help`
are byte-identical to 1.4.28. The stream fingerprint matches the snapshot.
An echo run with the same prompt emits the same 19 records, with the same
payload types and payload key sets, as 1.4.28. The MSP (`muse serve`)
schema changes are additive only: `finishReason` and `refusal` on
`TurnCompleted` / `LastTurn`, `Item.summarizerUsage`, a `journalError`
session-close reason, a nullable `reasoningEffort` on the session
reasoning-effort params, and `compatibilityEpoch` 0 → 1. The crate does
not model MSP.

### Added

- `MuseModel::Ember11` (`muse-ember-1.1`, released 2026-10-08). It is a
  new visible row in the meta provider catalog shipped with Muse Code
  1.5.0, with the same 1,007,997-token context window and 128,000 output
  tokens as `muse-ember-1.0`. Verified live: a `--model muse-ember-1.1`
  turn completes and reports the id in `run.model.configured` and
  `run.usage`.

## [1.4.28] - 2026-12-08

Re-pin to Muse Code **1.4.28** (`1.4.28-R10562.1`, from 1.4.25-R9361.1).
No wire drift. The stream fingerprint matches the snapshot, and an echo
run with the same prompt emits the same 19 records, with the same payload
types and payload key sets, as 1.4.25. The meta model catalog
(`--list-models`) is unchanged and matches `MuseModel::known()`.
Top-level `muse --help` drops the `mxp` subcommand, which the crate never
wrapped. `--reasoning-effort` now defaults to `high` on Anthropic models
that take effort (other providers still default to `none`). The crate
passes the flag only when set, so it needs no change. The MSP
(`muse serve`) schema gained `ReleaseCause`, `toolCall.releaseCause`,
`outputRef` on image entries, `ResumedPrunedSubagent` and a `package`
install arm. The crate does not model MSP.

## [1.4.25] - 2026-11-21

Re-pin to Muse Code **1.4.25** (`1.4.25-R9361.1`, from 1.4.24-R9131.1).
No wire drift. Top-level `muse --help` and `muse exec --help` are
byte-identical. The stream fingerprint matches the snapshot. An echo run
with the same prompt emits the same 19 records, with the same payload
types and payload key sets, as 1.4.24. The meta model catalog is unchanged
and matches `MuseModel::known()`. The MSP (`muse serve`) schema gained a
`PrunedSubagent` definition (`subagentId`, `parentSubagentId`). The crate
does not model MSP, so it needs no change. The live suite and the wirecheck
pass against 1.4.25.

## [1.4.24] - 2026-11-19

Re-pin to Muse Code **1.4.24** (`1.4.24-R9131.1`, from 1.4.23-R8977.1).
Top-level `muse --help` and the MSP schema are unchanged. `muse exec
--help` adds `--list-models`, which prints the selected provider's model
ids and exits without running a turn, so it isn't part of the `exec --json`
stream. Its meta output matches `MuseModel::known()`. The live suite and
the wirecheck pass against 1.4.24.

### Changed

- Muse Code 1.4.24 (`1.4.24-R9131.1`) emits real time-ordered UUIDv7
  record `id`s, unique across sessions. Builds up to 1.4.23 emitted
  UUID-shaped per-session counters (`018f0000-…-00000000c350`, …) that
  repeated byte-identically in every session. The README's record-identity
  section and the `MuseExecBuilder::session_id` docs now describe both. The
  composite `(stream.id, id)` key is still the recommended handle because
  journals recorded by older builds still collide on `id`. The live test is
  now `record_ids_are_unique_uuidv7_across_sessions`, and wirecheck's
  `id_counter_trap` check is now `id_uniqueness`. Both assert the new
  behavior.
- The echo provider's run now schedules two tasks instead of four (31
  records to 19), with the same set of payload types, so the stream
  fingerprint is unchanged. The live test's "full journal" floor dropped
  from 20 records to 15.

## [1.4.23] - 2026-11-17

Re-pin to Muse Code **1.4.23** (`1.4.23-R8977.1`, from 1.4.20-R8619.1).
`muse exec --help` only rewords `--reasoning-effort` (the default is now
Meta's top served tier, up to `max`). The MSP schema changes are additive
and `muse exec --json` doesn't use them. The provider model catalog is
unchanged. The live suite and the wirecheck pass against 1.4.23.

### Changed

- Stream fingerprint refreshed for Muse Code 1.4.23 (`1.4.23-R8977.1`):
  the echo `native-basic` run no longer emits `task.lifecycle.scheduled`.
  This is a behavior change, not a wire change. The 1.4.20 binary still
  emits four `scheduled` events for the same run, and 1.4.23 still lists
  the payload type, so `TaskLifecycleEvent::Scheduled` stays.
  `side_effect_intent` now arrives before `started`. The
  `TaskLifecycleEvent` docs describe both orderings.

## [1.4.20] - 2026-11-14

Re-pin to Muse Code **1.4.20** (`1.4.20-R8619.1`, from 1.4.15-R8339.1).
`muse exec --help` and the stream fingerprint are unchanged, and so is the
provider model catalog. 1.4.18 added a top-level `acp` subcommand (Agent
Client Protocol over stdio); 1.4.20's MSP schema adds `session/start.clear`
plus experimental built-in-tool restriction fields. `muse exec --json` uses
neither. The live suite and the wirecheck pass against 1.4.20.

## [1.4.15] - 2026-11-10

### Added

- `MuseModel::Ember10` (`muse-ember-1.0`, released 2026-10-01), which
  first appeared in the provider catalog with Muse Code 1.4.15 (build
  `1.4.15-R8339.1`). Catalog limits are 1,007,997 context / 128,000
  output tokens. Verified live: a `--model muse-ember-1.0` turn reaches
  terminal with no new payload types. The other catalog change is a
  new `supports_3d_generation: false` flag on every row (not modeled).

### Changed

- Re-pinned to Muse Code 1.4.15 (`1.4.15-R8339.1`). The live suite and
  the muse wirecheck pass unmodified.
- Re-snapshotted the stream fingerprint. With Muse Code 1.4.15, the
  echo-provider `--preset native-basic` capture no longer emits
  `task.lifecycle.failed`: reminder tasks that used to fail with
  "provider does not support base instructions" now complete. The
  `failed` event shape is unchanged and remains modeled and covered by
  the committed corpus. `exec --help` is byte-identical to 1.4.14.
  Top-level `--help` adds `mxp`, `attach` and `sessions`, and describes
  `mcp` as "Manage MCP servers and OAuth login". None of these are
  modeled.
- MSP schema (not modeled) changed additively: 32 new definitions
  (`model/complete`, `model/completed`, `model/cancel`,
  `session/declareExternalWait`, `session/clearExternalWait`,
  `subagent/list`, `turn/modelAttemptStarted`, notice and peer-message
  item fields, `prunedSubagents`, `deliveredInputs`, `monitorInbox`).
  No definitions were removed.

## [1.4.14] - 2026-10-28

### Changed

- Re-pinned to Muse Code 1.4.14 (`1.4.14-R7309.1`). No crate-visible
  wire change: the stream fingerprint matches the snapshot, `exec --help`
  and top-level `--help` are byte-identical to 1.4.13, the live suite
  passes unmodified, and the model catalog is unchanged after a live turn.
- MSP schema (not modeled) changed additively: new `EarlierHistory` /
  `EarlierHistoryMessage` (and the `earlierHistory` item kind), `HeldFor`
  with `held` / `heldFor` on tool-call items, `RuntimeWorktree*`,
  `SessionSpawnedBy`, `reviewerReason` on approval requests,
  `requestDenied` on turn errors, and new optional session/read, resume,
  start and `view/page` parameters. No methods or notifications were added
  or removed.
- New env names: `MUSE_PARENT_SESSION_ID`, `MUSE_PARENT_SESSION_PROJECT`,
  `MUSE_PARENT_SESSION_THREAD`.

## [1.4.13] - 2026-10-24

### Changed

- Re-pinned to Muse Code 1.4.13 (`1.4.13-R6996.1`). No crate-visible
  wire change: the stream fingerprint matches the snapshot, the live
  suite and `wirecheck run muse` pass unmodified, and the model catalog
  (ids, limits, default, effort tiers) is unchanged.
- `MuseExecBuilder::yolo` docs: `--yolo` no longer withholds
  `request_user_input` (the top-level help now says it enables async
  questions). Pair it with `disable_request_user_input` to keep the old
  behavior.
- Top-level `--help` gained a `usage` subcommand (subscription
  allowance); not modeled.
- MSP schema (not modeled) changed: new `ApprovalCuaDataFact`,
  `ApprovalCuaMask`, `QueuedInput` and `ReplayHint` definitions,
  `queuedInputs` on the session read response, and `replayHint` /
  `terminalRowAfterItemId` / `workId` on items. No methods or
  notifications were added or removed.
- New env names: `MUSE_DAEMON_LANE`, `MUSE_EXPERIMENTAL_CUA_SHIFT_DIFF`,
  `MUSE_EXPERIMENTAL_CUA_FOLD_OFFSCREEN`,
  `MUSE_EXPERIMENTAL_CUA_RANKED_VIEW`,
  `MUSE_EXPERIMENTAL_CUA_LEAN_SCREENSHOTS`.

## [1.4.12] - 2026-10-22

### Changed

- Re-pinned to Muse Code 1.4.12 (`1.4.12-R6909.1`). No crate-visible
  wire change: the stream fingerprint matches the snapshot, top-level
  `--help` and `exec --help` are byte-identical to 1.4.11-R6667.1, the
  live suite and `wirecheck run muse` pass unmodified, and the model
  catalog (ids, limits, default, effort tiers) is unchanged.
- MSP schema (not modeled) changed: new `ApprovalCua*`,
  `BackgroundTerminalCompletion`, `BlockedPrompt`, `CheckpointBoundary`
  and `TaskExecutionMode` definitions, plus field changes on the
  approval, session, item and recap types. No methods or notifications
  were added or removed.
- New env names: `MUSE_FLAGS`, `MUSE_WEB_SEARCH_MODE`,
  `MUSE_EXPERIMENTAL_CODE_TO_VIDEO`,
  `MUSE_EXPERIMENTAL_HOOK_CONTEXT_IN_HISTORY`,
  `MUSE_EXPERIMENTAL_RULES_REFRESH_AT_COMPACTION`.

## [1.4.11] - 2026-10-19

### Added

- `MusePayload::RunUsage` / `RunUsage` for the new `run.usage` record
  (Muse Code 1.4.11): per-run call counts (`calls`, `completed_calls`,
  `failed_calls`, `cancelled_calls`), `children_included`, a per-model
  token breakdown (`RunUsageModel`: input/cached/output/reasoning
  tokens), and an `allowance` snapshot (`RunUsageAllowance`, `null` on
  every observed run; fields taken from the binary's serde names).
- `StreamKind::ExecUsage` (`exec.usage`): `run.usage` arrives on its own
  one-record stream, as an ephemeral `status` record just before
  `run.terminal.*`. That stream reuses the **session id** with `sequence`
  restarting at 1, so per-stream state must be keyed by `(kind, id)`.
- 1.4.11 echo capture `test_cases/echo_basic_1_4_11.jsonl`.

### Changed

- **Breaking (wire)**: on Muse Code 1.4.11, older crate versions fail to
  parse the `run.usage` record's envelope (`exec.usage` is not a known
  `StreamKind`), so every 1.4.11 stream errors once per run.
- **Breaking**: `MuseModel::catalog_default()` is now
  `Spark13Contributor`. The server catalog moved its `is_default` flag
  from `muse-spark-1.3` to `muse-spark-1.3-contributor` (the same with
  `--contributor-mode off`). The catalog also gained a hidden
  image-generation row, `muse-image-1.0`, which stays `MuseModel::Custom`.
- Re-baseline the tested pin to Muse Code **1.4.11 (1.4.11-R6667.1)**
  (from 1.4.10-R6427.1). Top-level and `exec --help` are byte-identical.
  The MSP schema (not modeled) added `session/leave`, a `damagedRange`
  item kind (`DamagedRange`), `scheduledFire` fields (`jobId`,
  `deliveryNumber`, `scheduledFireAtMs`, `nextFireAtMs`), goal
  `createdAtMs`/`updatedAtMs` and `recoveryObservation`. New env names:
  `MUSE_EXPERIMENTAL_SUBAGENT_WAIT_RELEASE`,
  `MUSE_EXPERIMENTAL_REQUEST_GZIP`, `MUSE_SERVE_*`.
- wirecheck's muse envelope check now keys sequence monotonicity by
  `(kind, id)`, and the continuity check computes the per-turn
  sequence-restart minimum over session-stream records only.

## [1.4.10] - 2026-10-16

### Changed

- Re-baseline the tested pin to Muse Code **1.4.10 (1.4.10-R6427.1)** (from
  1.4.9-R6297.1). Pin-only: top-level `muse --help`, every subcommand's
  `--help` (including `exec --help`), and the exported MSP schema
  (`muse schema generate-json-schema`, same manifest fingerprint) are
  byte-identical to 1.4.9. The echo stream fingerprint is unchanged, and
  a live meta turn on the old and new builds produced the same payload
  types and key paths.
- Model catalog refreshed: same model ids, limits and labels, and
  `muse-spark-1.3` is still the default, so `MuseModel` is unchanged.

## [1.4.9] - 2026-10-15

### Added

- `MuseExecBuilder::disable_request_user_input(bool)` for the new
  `muse exec --disable-request-user-input` flag (withholds the
  `request_user_input` tool for the run; the echo provider accepts it).

### Changed

- Re-baseline the tested pin to Muse Code **1.4.9 (1.4.9-R6297.1)** (from
  1.4.8-R6256.1). The stream fingerprint is unchanged and a live meta turn
  produced no new payload types.
- `MuseExecBuilder::yolo` docs: `--yolo` now also withholds
  `request_user_input`, in addition to disabling approval and the sandbox
  and trusting the workspace.
- Model catalog refreshed: same model ids and limits, `muse-spark-1.3` is
  still the default, so `MuseModel` is unchanged. Catalog rows gained a
  populated `background_agent_model` (`muse-spark-1.3`); the crate does not
  read it.
- Upstream surface the crate does not model: MSP (`muse serve`)
  additions — a new `approval/reviewing` notification
  (an approval held by the native reviewer, `ApprovalRequestParams`) and
  `Item.displayLabel` (`ToolDisplayLabel` with `active`/`done`/`neutral`
  phrasings for a tool call).

## [1.4.8] - 2026-10-14

### Changed

- Re-baseline the tested pin to Muse Code **1.4.8 (1.4.8-R6256.1)** (from
  1.4.6-R6000.1; `muse-stable` skipped straight past 1.4.7-R6101.1). The
  stream fingerprint is unchanged and a live meta turn produced no new
  payload types. The crate version catches up to the CLI's number (the
  1.4.7 crate-side offset is absorbed), so crate == tested again.
- `MuseExecBuilder::preset` docs list the two new built-in presets, `empty`
  and `ac_orch` (the only `muse --help` / `muse exec --help` change). The
  preset is passed through as a string, so no API change was needed; the
  echo provider accepts both.
- Model catalog refreshed: unchanged rows, `muse-spark-1.3` is still the
  default, so `MuseModel::catalog_default()` stays `Spark13`. The hidden
  `muse-image-1.0` row (no context/output limits) is still not modeled; it
  round-trips via `MuseModel::Custom`.
- Upstream surface the crate does not model: MSP (`muse serve`) additions —
  new `computerUseSetup/check` method; new `turn/modelRetryScheduled`
  notification (`TurnModelRetryScheduledParams`); `computerUseHostSetup`
  and `sessionRename` grants (`computerUseSetup/*` `sessionId` is now
  optional for host-level setup); a per-app Computer Use settings list
  (`ComputerUseApp*`, `ComputerUseInstalledApp`); `agentMessage`
  `messagePhase`/`cutOff`, `monitorFeed` `monitorId`/`monitorDescription`;
  session `generatedName`/`nameOrigin` (`SessionNameOrigin`); startup
  `sandboxAvailability`/`sandboxUnavailableReason`; a launch
  `permissionProfile`; and skill `title`.

## [1.4.7] - 2026-10-12

### Added

- `MuseModel::Wonder10` (`muse-wonder-1.0`, released 2026-10-12), with
  catalog limits of 1,007,997 context / 128,000 output tokens. Verified
  live: a `--model muse-wonder-1.0` turn configures it and reaches
  terminal with no new payload types.

### Changed

- `MuseModel::catalog_default()` now returns `Spark13`: the refreshed
  provider catalog marks `muse-spark-1.3` as the default (it was
  `muse-spark-1.3-contributor` as of 1.0.2).
- Still tested against Muse Code 1.4.6 (`1.4.6-R6000.1`). Model-only
  release.

## [1.4.6] - 2026-10-12

### Added

- `MuseExecBuilder::contributor_mode(bool)` for the new
  `muse exec --contributor-mode on|off` flag (per-run override of the
  `contributor_mode_enabled` setting; never persisted).

### Changed

- Re-baseline the tested pin to Muse Code **1.4.6 (1.4.6-R6000.1)** (from
  1.4.4-R5419.1). The stream fingerprint is unchanged. `--contributor-mode`
  is the only `muse exec --help` change; the top-level and `muse serve`
  help gained the same flag.
- Upstream surface the crate does not model: MSP (`muse serve`) additions —
  new `computerUseSetup/read`, `computerUseSetup/start`, `plugin/install`,
  `plugin/marketplaceAdd`, `plugin/marketplaceRemove`,
  `plugin/marketplaceUpdate`, `recap/request`, `recap/cancel`,
  `skill/import`, `task/list` and `workflow/resume` methods;
  `computerUseSetup/changed`, `plugin/changed`, `plugin/marketplaceChanged`
  and `recap/completed` notifications; and new `LimitKind`, `QuotaDetail`,
  `RetractOutcome` and `TurnUserShell` definitions.

## [1.4.5] - 2026-10-08

### Added

- `MuseExecBuilder::config(key, value)` for the new repeatable
  `muse exec -c/--config KEY=VALUE` flag (per-run setting overrides;
  values are JSON, unknown keys make the CLI refuse the run).

### Changed

- Re-baseline the tested pin to Muse Code **1.4.4 (1.4.4-R5419.1)** (from
  1.4.3-R5018.1). The stream fingerprint is unchanged. Besides `--config`,
  `muse exec --help` gained a `--effort` alias for `--reasoning-effort`.
- Upstream surface the crate does not model: MSP (`muse serve`) additions —
  new `computerUseSettings/read`, `computerUseSettings/update`,
  `media/upload`, `session/sideChat`, `skill/setActivation` and
  `workflow/pause` methods, Code Mode receipts (`CodeModeReceipt`, new
  `execute`/`wait` tool-receipt operations and outcomes), a `sideChat` item
  kind, a `video` turn-input part, a `toolUseStart` hook event, and
  `computerUseUnavailable` / `uploadNotFound` error kinds.

## [1.4.4] - 2026-10-05

### Added

- `MuseCommand::disable_reminders(bool)` for the new `muse exec
  --disable-reminders` flag (disables reminder agents for the run).

### Changed

- Re-baseline the tested pin to Muse Code **1.4.3 (1.4.3-R5018.1)** (from
  1.4.2-R4684.1). The stream fingerprint is unchanged. `muse exec --help`
  gained `--disable-reminders` and a third built-in preset,
  `openai-apply-patch`; the `preset` builder doc now lists it.
- Upstream surface the crate does not model: a new top-level
  `muse plugins` subcommand, and MSP (`muse serve`) changes — new
  `hook/list`, `plugin/list` and `userInput/interrupt` methods, new
  `turn/foregroundCompleted` and `userInput/engaged` notifications,
  `decidedAt` on `approval/resolved`, and removal of `session/delete` /
  `session/deleteCompleted`.

## [1.4.3] - 2026-10-01

### Changed

- Re-baseline the tested pin to Muse Code **1.4.2 (1.4.2-R4684.1)** (from
  1.4.1-R4503.1). The stream fingerprint is unchanged, `muse exec --help` is
  byte-identical and the live suite passes unmodified — pin-only release.
- Upstream surface the crate does not model: a new top-level
  `muse model-profile` subcommand (shows what a model resolves to per knob
  and effort tier), and MSP (`muse serve`) additions — a `feedback/submit`
  method with `FeedbackClassification`, plus `cacheReadTokens`,
  `cacheWriteTokens` and a server-computed `cost` on cumulative token usage.

## [1.4.2] - 2026-09-29

### Changed

- Re-baseline the tested pin to Muse Code **1.4.1 (1.4.1-R4503.1)** (from
  1.4.0-R4302.1). No wire drift: the echo-provider stream fingerprint
  matches the committed snapshot, `muse exec --help`, `muse auth --help`
  and `muse resume --help` are byte-identical, and the live suite passes
  unmodified. The CLI gained a `muse voice transcribe` subcommand (audio
  clip to text), which is outside the `exec --json` stream this crate
  drives and is not modeled. The MSP schema
  (`muse schema generate-json-schema`, served by `muse serve`) gained
  `workspaceRoots` on `session/start` and `turn/start` and
  `defaultReasoningEffort` / `reasoningEffortVariants` on `model/list`
  rows; this crate does not model MSP.

## [1.4.1] - 2026-09-27

### Added

- `Provider::Local` — passes `--provider local`, which Muse Code build
  1.4.0-R4302.1 added (`muse --help` now lists `echo, meta, or local`;
  R4161.1 rejected it as an unsupported provider). The provider is gated
  behind the `local_models` experiment: with it off, `muse exec` exits at
  startup with `Local models are disabled`.

### Changed

- Re-baseline the tested pin to Muse Code build **1.4.0-R4302.1** (from
  1.4.0-R4161.1). No wire drift: the echo-provider stream fingerprint
  matches the committed snapshot, `muse exec --help` and `muse auth --help`
  are byte-identical, and the live suite passes unmodified. The MSP schema
  (`muse schema generate-json-schema`, served by `muse serve`) gained a
  `session/delete` method and a `session/deleteCompleted` notification;
  this crate models the `exec --json` stream, not MSP, so neither is
  modeled.

## [1.4.0] - 2026-09-25

### Added

- `auth::CREDENTIAL_BACKEND_ENV` (`TBH_CREDENTIAL_BACKEND`): Muse Code
  1.4.0 stores `muse auth set` keys in the OS keychain by default and fails
  outright where none is reachable (`keychain write failed (internal error
  -2147483648)` — a container, a CI runner, a sandboxed `HOME`). Setting it
  to `file` on the child's environment keeps the pre-1.4.0 plain
  `auth.json` store, which is also the only store `credentials_present`
  inspects. `auth_set`/`logout` still inherit the caller's environment
  unchanged; the live auth round-trip test now sets it.

### Changed

- Re-baseline the tested pin to Muse Code **1.4.0 (1.4.0-R4161.1)** (from
  1.3.0-R3401.1). No wire drift: the echo-provider stream fingerprint
  matches the committed snapshot, `muse --help`, `muse auth --help` and
  `muse exec --help` are byte-identical to 1.3.0, and a live Muse Spark
  `exec --json` run parses end to end. The on-disk model catalog is
  unchanged (same `MuseModel` ids, default, limits, and reasoning-effort
  tiers). The crate version follows the tested release per the
  version == tested convention.

## [1.3.1] - 2026-09-18

### Added

- `MuseExecBuilder::output_schema` — passes `--output-schema <FILE>`, which
  Muse Code build 1.3.0-R3401.1 added to `muse exec` (Meta-provider-only;
  the echo provider rejects it at startup). The conforming JSON document
  arrives as the `text` of the existing `run.terminal.completed` record —
  no new record or payload types, verified with a live Muse Spark run.

### Changed

- Re-baseline the tested build to Muse Code **1.3.0 (1.3.0-R3401.1)**
  (`muse-stable` rolled the build under the same 1.3.0 release). The echo
  fingerprint matches the snapshot, `muse --help` is byte-identical, and
  `muse exec --help` differs only by the new flag above. The on-disk model
  catalog is unchanged (same `MuseModel` ids, default, and limits).

## [1.3.0] - 2026-09-16

### Changed

- Re-baseline the tested pin to Muse Code **1.3.0 (1.3.0-R3057.1)**
  (`muse-stable` channel rolled from 1.2.1). The echo fingerprint matches
  the snapshot, `muse --help` and `muse exec --help` are byte-identical to
  1.2.1, and the on-disk model catalog is unchanged (same `MuseModel` ids,
  default, and context/output limits). Pin-only release.

## [1.2.1] - 2026-09-13

### Changed

- Re-baseline the tested pin to Muse Code **1.2.1 (1.2.1-R2847.1)**
  (`muse-stable` channel rolled from 1.1.1): echo fingerprint identical to
  the snapshot, the on-disk model catalog unchanged (same four `MuseModel`
  ids, same default, same context/output limits), and the full cargo tier
  (14 unit + 4 corpus + 8 live echo integration) passes unchanged.
  Pin-only release.
- `MuseCommand::reasoning_effort` docs now list `max`, which the 1.2.1 CLI
  advertises for `--reasoning-effort` and the catalog exposes on
  `muse-spark-1.3`. The value was always passed through verbatim.

## [1.1.1] - 2026-09-10

### Changed

- Re-baseline the tested pin to Muse Code **1.1.1 (1.1.1-R2514.1)**
  (hosts auto-rolled from 1.0.3): echo fingerprint identical to the
  snapshot, model catalog unchanged (the four `MuseModel` ids), and the
  full cargo tier (14 unit + 4 corpus + 8 live echo integration) passes
  unchanged. Pin-only release.

## [1.0.3] - 2026-09-06

### Changed

- Re-baseline the tested pin to Muse Code **1.0.3 (1.0.3-R2198.1)**
  (hosts auto-rolled from 1.0.2): echo fingerprint identical to the
  snapshot and the full cargo tier (14 unit + 4 corpus + 8 live echo
  integration) passes unchanged. Pin-only release.

## [1.0.2] - 2026-09-02

### Added

- **`MuseModel`** — model-id enum matching the ClaudeModel/CodexModel
  pattern: `Spark13`/`Spark13Contributor` (released 2026-09-02;
  contributor build is the new catalog default) and
  `Spark12`/`Spark12Contributor`, with `Custom` passthrough,
  `cli_arg()`, `catalog_default()`, and catalog metadata accessors
  `context_limit()` / `output_limit()` (1,007,997 / 128,000 for all
  four). `muse-spark-1.3-contributor` verified live: a real turn
  configures it and reaches terminal.

### Changed

- Re-baseline the tested pin to Muse Code **1.0.2 (1.0.2-R2040.1)**
  (hosts auto-rolled from 1.0.1): drift script clean (echo fingerprint
  identical), full cargo tier green, and the 17-check wirecheck live
  suite — including the typed meta audit and the conformance tier —
  passes unchanged.

## [1.0.1] - 2026-09-01

### Changed

- Re-baseline the tested pin: the full suite (unit + corpus + 8 live
  echo-provider integration tests) plus wirecheck's live meta tier
  (typed audit — 18/18 payload types, tool correlation, conformance
  hello/read/write/bash) passes against Muse Code **1.0.1
  (1.0.1-R2006.1)**. `TESTED_MUSE_VERSION`/`TESTED_MUSE_BUILD`, both
  READMEs, and the crate version move to 1.0.1 per the
  version-means-tested convention. The 0.1.0/0.2.1 captures remain
  committed and still parse.

### Added

- Corpus capture `meta_tool_use_1_0_1.jsonl` (106 records): file tools
  + shell tool on the live 1.0.1 Meta provider, reaching terminal.

## [0.2.2] - 2026-09-01

### Fixed

- `ModelConfigured.profile_id` is now `Option<String>`: Muse Code 1.0.1
  sends an explicit `null` on `run.model.configured` when no profile
  applies (0.2.1 always sent a string). Serialized as `null`, not
  omitted, to round-trip the 1.0.1 wire. Surfaced by wirecheck's live
  `meta_typed_audit` after hosts auto-rolled 0.2.1 → 1.0.1.

### Added

- Corpus capture `meta_hello_1_0_1.jsonl` from Muse Code 1.0.1
  (`1.0.1-R2006.1`) pinning the null `profile_id` and the 1.0.1 hello
  vocabulary. Note the 1.0.1 TUI dropped the bare `-p` flag; `muse exec
  --json` (what this crate drives) is unchanged. Tested pin stays 0.2.1
  until a full 1.0.1 re-baseline.

## [0.2.1] - 2026-08-19

### Changed

- **Tested pin moves to Muse Code 0.2.1 (`0.2.1-R1215.1`)** — surfaced by
  a live drift report from agent-portal (host running 0.2.1 against
  models captured from 0.1.0), the direction nobody was watching: the
  HOST ahead of the SDK. The crate version jumps to match, per the
  version-means-tested convention. Verified live: 12/13 wirecheck checks
  green unchanged (identity counter trap, kind-match correlation,
  envelope invariants all hold on 0.2.1); the echo fingerprint is
  byte-identical.
- **New committed capture `meta_tool_use_0_2_1.jsonl`** pinning the two
  observed 0.2.1 behaviors: `task.lifecycle.failed` in the live
  vocabulary (already typed, never before captured), and
  `correlation_facts` ABSENT on tool results the binary rejects before
  execution (the model's stringified-scalar bug tripping strict serde).
  Known-wire-gaps documents the absence: such results cannot be
  kind-matched and need the running-task fallback.

## [0.1.8] - 2026-08-19

### Added

- **`version::tested_cli_version()` / `tested_cli_build()`** — the
  workspace-uniform accessors over the existing `TESTED_MUSE_VERSION` /
  `TESTED_MUSE_BUILD` pins, so every crate answers the same question the
  same way.

### Changed

- **`ToolResult.correlation_facts` is typed** (`ToolCorrelationFacts
  { tool_name, outcome, extra }`, fixes #310): the two fields consumers
  key on — `tool_name` drives the `tool.<name>`-task attribution match,
  `outcome` classifies the result — are now fields instead of `Value`
  pokes, with `ToolResult::outcome()` / `tool_name()` accessors. Unknown
  keys round-trip through a flattened `extra`, pinned by the corpus
  byte-faithful round-trip tests. Filed by agent-portal to replace its
  `correlation_facts.get("outcome")` poke.

## [0.1.7] - 2026-08-11

### Added

- **`CommandResult` typed binding for `tool.result` bash/command output** (fixes #294) — `ToolResult.text` for the `bash` tool is a JSON string; new `CommandResult { chunk_id, command, description, exit_code, terminal_status, output, original_output_bytes, original_output_tokens, truncated, extra }` plus `ToolResult::is_command_tool()`, `command_result() -> Option<CommandResult>` and `try_command_result() -> Result<CommandResult, _>`. Docs note the dual emission (`tool.result` + `task.lifecycle.output` chunk) and that `tool.result` is authoritative for de-dupe.

## [0.1.6] - 2026-08-11

### Fixed

- **`tool.result` tolerates missing `correlation_facts`** — the live wire now
  omits `correlation_facts` on some tool results (compact `bash` results
  like `{"items":5,"ok":true,"revision":4}` from `3035c77c-efca...`).
  `ToolResult.correlation_facts` is now `Option<Value>` with `#[serde(default)]`
  so `typed_payload()` no longer errors with `missing field correlation_facts`
  (fixes #293, #297, #298, #299). Existing captures still round-trip with
  `Some({outcome, tool_name})`.

## [0.1.5] - 2026-08-06

### Added

- **Full `muse exec` flag parity** — `MuseExecBuilder` now covers the
  entire flag surface of Muse Code 0.1.0, verified flag-by-flag against
  the real binary: `prompt_file`, `api_key_stdin`, `parallel_tool_calls`,
  `agents`, `image` (repeatable), `workspace`, `worktree` (typed
  `WorktreeMode`) with `worktree_base`/`worktree_existing`, the context
  compaction trio, `max_model_steps`, `max_tool_output_bytes`,
  `allow_workspace_switch`, `user_input_auto_resolve`,
  `subagent_worktree_isolation`, `disable_web_tools`,
  `no_foreign_personal_context`, `no_session_log`, and the safety group
  (`yolo`, `trust_workspace`, `disable_approval`, `disable_sandbox`,
  `sandbox_network`, `disable_write`, `disable_shell`,
  `enable_shell_tool`).
- **Measured CLI constraints documented on the methods and pinned by live
  tests**: `--parallel-tool-calls`/`--api-key-stdin`/`--image` are
  meta-provider-only (echo rejects at startup);
  `--allow-workspace-switch` requires `--session-id`; `--no-session-log`
  conflicts with `--session-id` ("a session id needs retained logging") —
  so multi-turn continuity requires the session log. `--agents` is
  accepted by `exec` despite appearing only in the top-level help.

### Changed

- `MuseExecBuilder` implements `Default` (binary `muse` from `PATH`,
  empty prompt); `--api-key-stdin` pipes the child's stdin so the caller
  can write the key.

## [0.1.4] - 2026-08-06

### Added

- **`MuseExecBuilder::session_id`** — run under a caller-supplied
  `--session-id`, the basis of multi-turn continuity: each turn is its own
  process, and reusing the id continues the session. The id is adopted
  verbatim as `stream.id` on every record, which is also what makes the
  `(stream.id, id)` identity composite trustworthy.
- **`ExecRun::pid`** — the child's OS process id, for supervisors that
  signal the process group directly.
- **Live tests pinning two measured behaviors** that consumers must not get
  wrong: `sequence` restarts per turn (never key across turns on it), record
  ids do **not** repeat within a session but **do** repeat across sessions
  (UUID-shaped counters — only `(stream.id, id)` is unique), and a run
  SIGKILLed mid-flight leaves the session store usable for the next turn.

## [0.1.3] - 2026-08-05

### Changed

- **`DeviceCode` now derives Serialize/Deserialize** — the verification
  URL + code presentable is relay-shaped for remote UIs. No behavior
  change.

## [0.1.2] - 2026-08-05

Extends the corpus and models with the **live-provider vocabulary**,
captured from real Muse Spark runs (basic, tool-use, and multi-subagent)
now that credentials exist. Echo remains the CI capture path; the meta
captures are committed corpus.

### Added

- **`run.model.configured`** (`ModelConfigured`): resolved model /
  display label / profile / provider / source for the run.
- **`tool.result`** (`ToolResult`): per-invocation outcome — `call_id`,
  result `text`, open-shaped `correlation_facts` (`{outcome, tool_name}`
  observed) and `edit_facts` for file-editing tools.
- **Four new `task.lifecycle` event kinds**: `status` (message + faceted
  `details`, e.g. model stream attempts), `output` (streamed chunk),
  `cancelled` (`reason`), `rejected` (`reason`); `started` gains an
  optional `span_id` (live providers attach one).
- Three live-capture corpus files (`meta_basic`, `meta_tool_use`,
  `meta_subagents`) — 20 payload types now round-trip in tests.

## [0.1.1] - 2026-08-05

### Added

- **Login support tooling** (`auth` module, feature `async-client`). Muse's
  auth surface needs no PTY: `auth_set` wraps
  `muse auth set --api-key-stdin` (secret over stdin, never argv);
  `DeviceLoginFlow` wraps the plain-stdout `muse login` OAuth device-code
  flow (`device_code()` extracts the verification URL + code from captured
  wire shapes, `wait_approved()`/`cancel()` manage the poll);
  `logout()`; `credentials_present()` (checks `META_API_KEY` then the
  saved file's providers map — `muse logout` empties the map but keeps
  the file); typed `AuthFile`/`ProviderCredential` models of
  `~/.config/muse/auth.json` (schema_version 1, observed). Live-tested:
  real device flow yields URL+code then cancels; auth_set/logout
  round-trip in a sandboxed HOME.

## [0.1.0] - 2026-08-05

Initial release, tracking Muse Code 0.1.0 (`0.1.0-R708.1`) — released by
Meta today; this crate models its headless `muse exec --json` stream from
captured real output (Muse publishes no schema or SDK).

### Added

- **Journal envelope model** (`MuseRecord`): `schema_version`, UUIDv7-style
  `id`, `stream` refs (session/run/task), strictly-increasing `sequence`,
  microsecond `recorded_at`, `record_type`
  (reconciliation/event/status), `durability` (durable/ephemeral),
  `causation_id`, and a raw payload lifted on demand — byte-faithful
  round-trips by construction.
- **Typed payloads** for the full observed headless vocabulary (14 types):
  command intake, session/run linking, user turn input, run lifecycle and
  output deltas, `run.terminal.*`, task stream linking, and the
  `task.lifecycle.*` state machine (`proposed → accepted → started →
  scheduled → side_effect_intent → completed | failed`) with a kind-tagged
  event enum. Unobserved payload types (approvals, edits, subagent
  lifecycle under a live provider) surface as `MusePayload::Unknown`
  rather than failing.
- **`ExecRun` / `MuseExecBuilder`** (feature `async-client`): spawn
  headless runs (provider, preset, model, reasoning effort, base URL),
  stream typed records, `wait_terminal` with per-record callback, stderr
  collected for error context.
- **Committed capture corpus** (`test_cases/`) from credential-free
  echo-provider runs, with corpus tests enforcing parse/type/round-trip
  and envelope invariants; live integration test drives a real run
  end-to-end.
- **Drift automation**: nightly workflow installs the current Muse Code
  CLI, re-captures echo runs, fingerprints `payload_type → field set`
  (plus per-lifecycle-event sub-fingerprints), and files an issue on any
  divergence from `tests/schemas/muse_stream_fingerprint.txt`.
- **`types` feature is `wasm32-unknown-unknown` compatible**, matching the
  workspace's WASM division.
