# Changelog

All notable changes to `antigravity-codes` are documented here.

The version tracks the `google-antigravity` release whose harness the crate was
generated from and tested against.

## [0.1.26] - 2026-12-28

Crate-side release; still tested against `google-antigravity` 0.1.24.

### Added

- `AntigravityModel::GeminiHelium` (`gemini-helium`) and
  `AntigravityModel::Gemini4Helium` (`gemini-4-helium`), the Gemini 4
  family's low-cost worker model. Both ids appear in the Gemini API
  `models.list` as of 2026-12-28. Neither is a floating alias.

## [0.1.25] - 2026-11-30

Crate-side release; still tested against `google-antigravity` 0.1.24.

### Added

- `AntigravityModel`: a Gemini model catalog for Antigravity sessions, matching
  `ClaudeModel` / `CodexModel` / `MuseModel`. It has `cli_arg()`,
  `display_name()`, `is_alias()`, `catalog_default()` (`gemini-flash-latest`)
  and `known()`, plus serde as a plain id string. Unknown and retired ids
  round-trip through `Custom`, and `From<&str>` also accepts the API's
  `models/<id>` form. The table is the Gemini API `models.list` as of
  2026-11-30, filtered to `generateContent` text models: the three
  `*-latest` aliases, Gemini 4 Neon / Hydrogen / Carbon / Argon, 3.8 and 3.6
  Flash, 3.5 and 3.1 Flash-Lite, 3.1 Pro Preview and 3 Flash Preview. It
  leaves out the retired `gemini-2.5-pro` / `gemini-2.5-flash` (new users get
  a 404; shutdown 2026-12-01) and other routed or superseded ids, each listed
  with its reason in `tests/schemas/gemini_model_exclusions.txt`.
- Nightly `gemini-model-catalog.yml` workflow and
  `scripts/check_gemini_model_catalog.py`. They compare `models.list` (using the
  `GEMINI_API_KEY` repo secret) with `AntigravityModel` and open a
  `model-catalog-drift` issue when a model is added, dropped or renamed.

## [0.1.24] - 2026-11-19

Re-baseline against `google-antigravity` 0.1.24: types regenerated from the
0.1.24 wheel's descriptors (191 messages, 38 enums). Regen against the
committed 0.1.23 descriptors was verified as a byte-identical no-op first.
This release removes one field, so it is a breaking change for code that sets
`InputConfig.use_interactions_api`. The new fields are public, so code that
builds the touched structs with exhaustive struct literals (no
`..Default::default()`) has to add them.

### Added

- `SubagentsConfig.disable_manage_subagents_tool: Option<bool>`.
- `AudioContent`: `processing_type: Option<AudioContentProcessing>` and
  `processing_config: Option<AudioContentMediaProcessing>` (a oneof, viewed
  through `AudioContentProcessingOneof`). New types:
  `AudioContentMediaProcessing` and `AudioContentStaticMediaProcessing`
  (`start_offset`, `end_offset`).
- `DocumentContent`: `resolution: Option<MediaResolution>`,
  `processing_type: Option<DocumentContentProcessing>` and
  `processing_config: Option<DocumentContentMediaProcessing>` (a oneof, viewed
  through `DocumentContentProcessingOneof`). New types:
  `DocumentContentMediaProcessing`, `DocumentContentStaticMediaProcessing`
  (page or spreadsheet options), `DocumentContentPageProcessingOptions` and
  `DocumentContentSpreadsheetProcessingOptions`.
- `DocumentContentMimeType`: `TypePptx`, `TypePpt`, `TypeOdp`, `TypeDocx`,
  `TypeDoc`, `TypeDotx`, `TypeOdt`, `TypeXlsx`, `TypeXls` and `TypeOds` (wire
  values 3–12).
- `VideoContentStaticMediaProcessing.content_layers:
  Vec<VideoContentStaticMediaProcessingContentLayer>` (`Frames` / `Audio` /
  `Transcript`).
- Content-layer enums for page (`PageImage` / `PageText`) and spreadsheet
  (`Visual` / `Data` / `Formulas`) processing options.

The upstream `localharness.ThinkingEffort` enum is new in 0.1.24, but no
harness message refers to it yet, so codegen does not emit it.

### Removed

- `InputConfig.use_interactions_api` (dropped upstream).

## [0.1.23] - 2026-10-28

Re-baseline against `google-antigravity` 0.1.23: types regenerated from the
0.1.23 wheel's descriptors (33 enums, up from 31; no new structs). Regen
against the committed 0.1.22 descriptors was verified as a byte-identical
no-op first. The change is purely additive, with no renames or removals. The
new fields are public, so code that builds the touched structs with exhaustive
struct literals (no `..Default::default()`) has to add them. Some existing
fields also moved within their structs because the descriptors list them in
a new order. That changes nothing on the wire.

### Added

- `CompactionConfig.include_last_user_message: Option<bool>`.
- `CustomSystemInstructionsPart.title: Option<String>`.
- `SkillsConfig`: `skill_versions: HashMap<String, String>`,
  `presentation_mode: Option<SkillsConfigPresentationMode>`
  (`Tool` / `FileSystem`), `materialized_skills_dir: Option<String>` and
  `preactivate_skills: Vec<String>`.
- `SubagentsConfig.disable_define_subagent_tool: Option<bool>`.
- `SystemInstructions.section_header_format:
  Option<SystemInstructionsSectionHeaderFormat>` (`Xml` / `None`).
- `Tool.tool_output_truncation: Option<ToolOutputTruncation>` (the type
  already existed; `Tool` now refers to it).
- `FunctionResultSubcontent.video: Option<VideoContent>`, plus a matching
  `FunctionResultSubcontentType::Video` arm on the oneof view enum.
- `Skill`: `version: Option<String>` and `channels: Vec<String>`.
- `CodeExecutionCallContentCodeExecutionCallArgumentsLanguage::Bash` (wire
  value `2`).

## [0.1.22] - 2026-10-14

Re-baseline against `google-antigravity` 0.1.22: types regenerated from the
0.1.22 wheel's descriptors (184 messages, 31 enums, up from 177/31). Regen
against the committed 0.1.21 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. The harness descriptor
now imports a new `skill.proto` (package `genai.skills`), so codegen and the
drift check snapshot a third descriptor,
`tests/schemas/skill.descriptor.bin`, alongside `content` and `localharness`.
There are no renames or removals. The new fields are public, so code that
builds the touched structs with exhaustive struct literals (no
`..Default::default()`) has to add them. Nothing in this workspace does that.
The wheel's Python side dropped 20 unused `proto/*_pb2.py` modules (`agents`,
`events`, `hooks`, `tools`, ...) and gained a `workflows` module. None of that
reaches the harness descriptors this crate is generated from.

### Added

- `genai.skills` types: `Skill` (with a `resources` oneof:
  `inline_resources: SkillInlineResources` or `zipped_resources: SkillFile`),
  `SkillFile` (`content` oneof: `text` or base64 `data`, plus `mime_type`) and
  `SkillInlineResources`. Each oneof has a generated view enum
  (`SkillResources`, `SkillFileContent`).
- `SkillSource.skill: Option<Skill>` (proto field 1). `skill` and the existing
  `directory_path` now form the `source` oneof, which has the view enum
  `SkillSourceSource` and the helpers `into_source`/`has_source`.
- `SubagentSkillsConfigOverrideConfig.skill_sources: Vec<SkillSource>` (proto
  field 2, wire `skillSources`).
- A workflow tool. `HarnessSideTools.run_workflow: Option<RunWorkflowToolConfig>`
  (proto field 20) enables it, and `StepUpdate.run_workflow:
  Option<ActionRunWorkflow>` (proto field 38) reports it (`script_path`,
  `description`, `output`, `script`). `HarnessSideTools::all()` does not turn
  it on.
- `TrajectoryStateUpdateState::WaitingForSubagents` (`STATE_WAITING_FOR_SUBAGENTS`
  = 5). The turn loop treats it as non-terminal, the same as `WaitingForTasks`.
- `CompactionConfig.use_model_reported_token_count: Option<bool>` (proto
  field 5).
- `GeminiModelOptions.max_output_tokens: Option<i32>` (proto field 3).
- `HarnessConfig.mcp_max_output_bytes: Option<i32>` (proto field 29).
- `McpServerConfig.force_all_tools_eager: Option<bool>` (proto field 10).

### Changed

- **Breaking:** `FileCitation.custom_metadata` changed from `Option<Struct>`
  to `Option<serde_json::Value>`. Upstream retyped the field from
  `genai.Struct` to `google.protobuf.Struct`, and that well-known type maps to
  free-form JSON. The wire shape (a JSON object) is the same.

## [0.1.21] - 2026-10-07

Re-baseline against `google-antigravity` 0.1.21: types regenerated from the
0.1.21 wheel's descriptors (177 messages, 31 enums, up from 176/31). Regen
against the committed 0.1.20 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. No renames, removals,
or `oneof` changes. The new fields are public, so code that builds these three
structs with exhaustive struct literals (no `..Default::default()`) has to add
them. Nothing in this workspace does that. The wheel's Python side also gained
a `beta` package and `connections/local/interactions_*` modules and dropped
`proto/live_config_pb2.py`; none of that reaches the harness descriptors this
crate is generated from.

### Added

- `TemplateOverride` message (`title`, `text`, `remove`, `si_template:
  Vec<SystemInstructionTemplate>`), for overriding or removing individual
  system-instruction template sections.
- `SystemInstructions.overrides: Vec<TemplateOverride>` (proto field 3).
- `CompactionConfig.summary_prompt_override: Option<String>` (proto field 4,
  wire `summaryPromptOverride`).
- `ToolOutputTruncationTruncateStrategy.save_full_output: Option<bool>` (proto
  field 2, wire `saveFullOutput`).

## [0.1.20] - 2026-09-28

Re-baseline against `google-antigravity` 0.1.20: types regenerated from the
0.1.20 wheel's descriptors (176 messages, 31 enums — unchanged counts). Regen
against the committed 0.1.19 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. Purely additive.

### Added

- `TrajectoryStateUpdate.error_code: Option<String>` (proto field 8, wire
  `errorCode`), a machine-readable companion to the existing free-text
  `error`.

## [0.1.19] - 2026-09-26

Re-baseline against `google-antigravity` 0.1.19: types regenerated from the
0.1.19 wheel's descriptors (176 messages, 31 enums — up from 172/30). Regen
against the committed 0.1.18 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. This re-baseline is
purely additive: no renames, no removals, no `oneof` arm changes to existing
fields. The 0.1.19 wheel also drops most of the SDK's Python sub-packages
(`connections`, `conversation`, `hooks`, `policy`, `proto`, `tools`,
`triggers`, `utils`); the harness binary and the descriptors this crate is
generated from are unaffected.

### Added

- Skills: `SkillsConfig { enabled, skills: Vec<SkillSource> }` on
  `HarnessConfig.skills_config`, with `SkillSource { directory_path }`.
- `ActionSkillLookup { operation, requested_skill_names, resolved_skill_names,
  error_message }` on `StepUpdate.skill_lookup`, with
  `ActionSkillLookupOperation::{Unspecified, ListSkills, LookupSkills,
  GetSkillResources}` (`OPERATION_*`, open-set via `Unknown`).
- `SpeechAnnotation { speaker, style }` on
  `TextContent.Annotation.speech_metadata`, surfaced as the
  `TextContentAnnotationType::SpeechMetadata` arm.

## [0.1.18] - 2026-09-23

Re-baseline against `google-antigravity` 0.1.18: types regenerated from the
0.1.18 wheel's descriptors (172 messages, 30 enums — up from 170/29). Regen
against the committed 0.1.17 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. Unlike the previous
two re-baselines this one carries a type rename and a field removal; see
below.

### Added

- `RulesConfig { filenames }` on `HarnessConfig.rules_config`.
- `AutoPolicyConfig { enabled, model }` on `PolicyConfig.auto_config`.
- `PolicyDecisionRequest.reason`.
- `CustomAgent.model: Option<ModelConfig>`.
- `CustomSystemInstructions.Part.builtin_section` as a third `oneof` arm:
  `CustomSystemInstructionsPartPart::BuiltinSection(String)`.
- `RunCommandToolConfig.execution_mode` with
  `ToolExecutionMode::{Unspecified, Sync, Async}` (`TOOL_EXECUTION_MODE_*`,
  open-set via `Unknown`).

### Changed

- **Breaking:** upstream hoisted the system-instruction template out of
  `CustomSystemInstructions`, so
  `CustomSystemInstructionsSystemInstructionTemplate{,Arg}` are now
  `SystemInstructionTemplate{,Arg}` and the template's `template_name`
  field is now `name` (wire `name`, previously `templateName`).
  `CustomSystemInstructions.Part.template` and the
  `CustomSystemInstructionsPartPart::Template` arm carry the new type.

### Removed

- **Breaking:** `PreToolResult.modified_arguments_json`. Upstream dropped the
  JSON-string field in favour of the typed `modified_args` `Struct` added in
  0.1.17.

## [0.1.17] - 2026-09-17

Re-baseline against `google-antigravity` 0.1.17: types regenerated from the
0.1.17 wheel's descriptors (170 messages, 29 enums — up from 168/28). Regen
against the committed 0.1.16 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered. All additions are
optional fields or new messages; existing payloads round-trip unchanged.

### Added

- `CompactionConfig { token_threshold, checkpoint_interval_tokens,
  max_context_tokens }` on `HarnessConfig.compaction_config`.
- `SandboxStatus { available, unavailable_reason }` on
  `InitializeConversationResponse.sandbox_status`.
- `BudgetConfig.scope` with `BudgetConfigBudgetScope::{Unspecified,
  Lifetime, ForwardLooking}` (`BUDGET_SCOPE_*`, open-set via `Unknown`).
- `InputConfig.use_interactions_api`.
- `PreToolResult.modified_args` (`Struct`), a typed sibling of the existing
  `modified_arguments_json`.
- `ToolCall.trajectory_id`.

## [0.1.16] - 2026-09-06

Re-baseline against `google-antigravity` 0.1.16: types regenerated from the
0.1.16 wheel's descriptors (168 messages, 28 enums — up from 165/27). Regen
against the committed 0.1.15 descriptors was verified as a byte-identical
no-op first, so nothing hand-maintained was clobbered.

### Added

- `LIFECYCLE_HOOK_STOP` lifecycle hook: `LifecycleHook::Stop`, its
  `StopArgs` payload (`response_text`, `trajectory_id`, `continuation_count`,
  `stop_reason`, `error_message`) on `CallHookRequest.stop_args`, and the
  `StopResult { decision, reason }` reply on `CallHookResponse.stop_result`
  with `StopResultDecision::{AllowStop, Continue}`. Both `oneof` view enums
  gained the matching variant.
- `CallHookRequest.client_id`.
- `AgentBehavior::Minimal` (`AGENT_BEHAVIOR_MINIMAL`).
- `RunCommandToolConfig.enable_sandbox`.
- `genai.Function` (`name`, `description`, `parameters`, `response`,
  `defer_loading`, `short_description`) and `Value.function_value` /
  `ValueKind::FunctionValue`.
- `VideoContent.name`, `AudioContentMimeType::TypeWebm`.

### Removed

- **Breaking (wire-mandated)**: `GoogleSearchSearchType::EnterpriseWebSearch`
  — upstream dropped `SEARCH_TYPE_ENTERPRISE_WEB_SEARCH`. A harness that still
  sends it decodes as `GoogleSearchSearchType::Unknown`.
- Upstream also removed the `genai.FunctionContent` message; it was never
  reachable from the harness surface, so no generated type changes.

## [0.1.15] - 2026-09-01

Re-baseline against `google-antigravity` 0.1.15: types regenerated from the
0.1.15 wheel's descriptors (165 messages, 27 enums — up from 154/22), and the
full live integration suite passes against its bundled harness, including a
real model turn.

### Changed

- **Breaking (wire-mandated)**: `InputEvent.user_input` is now a structured
  `UserInput` message (text / media / slash-command parts) instead of a bare
  string — upstream removed the string field and renamed `complexUserInput` to
  `userInput`. `InputEvent::user(text)` still takes a string and wraps it in a
  single text part.
- `AudioContent` / `DocumentContent` / `ImageContent` / `VideoContent` gained
  `mime_type_string`; the old `mime_type` enums now serialize under upstream's
  `legacy_mime_type_enum` wire name.
- A protobuf nested type and a `oneof` on the same message can now flatten to
  the same Rust name (`VideoContent.Processing` vs the new `processing`
  oneof); the generated `oneof` view enum takes an `Oneof` suffix when that
  happens (`VideoContentProcessingOneof`).

### Added

- New config surface: `BudgetConfig`, `ManageTaskToolConfig`,
  `ScheduleToolConfig`, `SubagentSkillsConfig`, `AgentBehavior`, and
  `PolicyConfig.workspace_containment`; `RunCommandToolConfig` gains
  `max_timeout_ms` + `enable_daemon_commands`, `SubagentsConfig` gains
  `max_nesting_depth` + `allowed_subagents`.
- Subagent attribution: `trajectory_id` / `step_index` on the hook arg
  messages, `parent_trajectory_id` + `depth` + `stop_reason` on trajectory
  updates, and the `on_compaction` lifecycle hook (`OnCompactionArgs`).
- Per-modality token detail on `UsageMetadata` (`ModalityTokenCount`),
  `ActionViewFile.content_offset`, `ActionGenerateImage.output_path`,
  `VideoContent` processing config, and `VertexEndpoint.api_key`.

## [0.1.10] - 2026-08-08

Initial release. Tested against `google-antigravity` 0.1.10.

### Added

- **Wire types** — 154 messages and 22 enums generated from the
  `FileDescriptorProto` embedded in the shipped `localharness_pb2.py`, covering
  everything reachable from `InputEvent`, `OutputEvent`, and the handshake
  messages. Generated by `scripts/codegen_antigravity.py`, a stdlib-only
  descriptor reader (upstream uses protobuf edition 2024, which `protoc` < v31
  cannot parse and `prost` does not support).
- **`handshake`** — encoder and decoder for the length-prefixed binary protobuf
  exchange over stdio, locked against bytes captured from a live harness.
- **`process`** — binary discovery (`$ANTIGRAVITY_HARNESS_PATH`, then `PATH`),
  process launch, stderr retention, and a `HarnessOptions` builder for both the
  `InputConfig` and the `HarnessConfig`.
- **`RawClient`** — handshake, WebSocket connect with backoff over both loopback
  spellings, initialize exchange, and frame codec.
- **`Client` / `Turn`** — step assembly from delta frames, turn completion from
  trajectory state, usage accounting, and replies to the harness's tool, hook,
  policy, question, and tool-confirmation requests.
- **`handlers`** — registration for those five callbacks, with defaults chosen
  to keep a turn moving rather than deadlock it.
- Corpus tests over frames captured from a live 0.1.10 harness, asserting that
  decoding loses no field, plus synthetic fixtures for the callback paths.
- Integration tests that drive a real harness; most need no API key.
- `scripts/check_antigravity_schema_drift.py`, which diffs the committed
  descriptor snapshot against the latest wheel on PyPI.

### Verified against a live model

The corpus and the client-obligation paths were exercised against a real Gemini
endpoint, not just the descriptor:

- Two captured sessions of a successful turn — one plain, one agentic
  (`listDirectory` → `viewFile` → answer) — decode with no field loss.
- `examples/custom_tool.rs` completes the full round trip: a
  `LIFECYCLE_HOOK_PRE_TOOL` hook request, a client-side `ToolCall`, the
  `ToolResponse` this crate sends back, and the model's answer built from it.

Two defaults were corrected as a result:

- `HarnessOptions` now defaults to `HarnessSideTools::read_only()`. Previously
  it enabled nothing, and the agent would explain that it had no tools rather
  than read the workspace. This matches the reference Python SDK's default.
- Examples and tests use `gemini-flash-latest`, taking `ANTIGRAVITY_MODEL` as an
  override. The `pro` models have zero free-tier quota and return
  `429 … limit: 0`.

### Corpus and recorder

- `RawClient::next_frame` returns the frame text alongside the decoded event,
  and `RawClient::initialize_frame` retains the one frame `launch` consumes.
  Without these a capture can only be written back out through the crate's own
  types, which makes the no-field-loss test tautological — it would agree with
  itself and never notice a field the types are missing.
- `examples/capture_frames` records verbatim, and takes `ANTIGRAVITY_TOOLS`,
  `ANTIGRAVITY_SUBAGENTS`, and `ANTIGRAVITY_POLICY` to widen what a session
  exercises.
- Added a captured `policyDecisionRequest` session. It confirms the synthetic
  fixture written blind from the descriptor was right, and documents that the
  harness blocks a turn indefinitely until a policy request is answered.
- `tests/step_assembly_tests.rs` replays whole sessions through `StepAssembler`,
  asserting accumulated text never regresses, settled steps stay final, and
  concurrent trajectories do not collide. The unit tests in `steps.rs` prove the
  arithmetic; these prove it matches how a harness actually streams.

### Notes

- Unknown enum values and unknown `oneof` arms decode rather than fail. The
  harness is versioned independently of this crate and has no version handshake
  of its own, so forward compatibility is absorbed at the type level.
- The harness binary is not vendored. It ships only in the platform wheels on
  PyPI; see the README for how to extract it.
