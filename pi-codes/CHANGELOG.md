# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.12.0] - 2027-01-01

Re-pin to pi **1.12.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/*.d.ts`, `dist/core/{messages,bash-executor}.d.ts`, the packaged
docs, `pi --help`, and pi-ai `dist/types.d.ts` are identical to 1.11.0. No
wire changes; the live suite passes unmodified.

- pi's `bash` tool now counts the elapsed time in its timeout message from
  when the shell was spawned.
- pi's other changes cover sign-in wording, a `semver` security update, and
  provider model data. Model ids stay plain strings here, so nothing needs
  modeling.

## [1.11.0] - 2026-12-22

Re-pin to pi **1.11.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/*.d.ts`, `dist/core/{messages,bash-executor}.d.ts`, the packaged
RPC and JSON docs, and pi-ai `dist/types.d.ts` are identical to 1.10.0. No
wire changes; the live suite passes unmodified.

- pi-agent-core only adds the in-process `missingToolError` hook, which does
  not reach the wire.
- pi's other changes cover `models.json` decision and image models, provider
  model data (`claude-opus-5-6`, `claude-sonnet-5-6`, `gemini-helium`),
  Radius defaults and billing labels, and the TUI. Model ids stay plain
  strings here, so nothing needs modeling.
- pi's file tools now use paths as given: a leading `@` and Unicode spaces
  are kept.

## [1.10.0] - 2026-12-12

Re-pin to pi **1.10.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/{args,agent-dir-arg}.d.ts`, `dist/core/{messages,bash-executor}.d.ts`,
pi-ai `dist/types.d.ts` and pi-agent-core are identical to 1.9.1. No wire
changes; the live suite passes unmodified.

- pi's changes are confined to the extension API
  (`pi.registerPendingNamespace()` / `getPendingNamespaces()`), the `codemode`
  tool, the TUI renderer, llama.cpp thinking levels, and provider model data
  (`gpt-6.3-astra` on `openai` / `openai-codex`). Model ids stay plain
  strings here, so nothing needs modeling.
- pi fixed the system prompt's `model` section naming the previous model after
  a model switch.

## [1.9.1] - 2026-12-11

Re-pin to pi **1.9.1**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/{args,agent-dir-arg}.d.ts`, `dist/core/{messages,bash-executor}.d.ts`,
the packaged docs and pi-agent-core are identical to 1.9.0. No wire changes;
the live suite passes unmodified.

- The system prompt gained a `model` section, a string body such as
  `<model>You are powered by the model GPT-4.1 mini (id: gpt-4.1-mini,
  provider: openai).</model>`, that follows model switches (confirmed in a
  live RPC capture). It arrives through the open `PiMessage::System::sections`
  map; the field docs now list it.
- Radius memberships shipped; Radius defaults to `deepseek-v4.1-flash`.

## [1.9.0] - 2026-12-10

Re-pin to pi **1.9.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/{args,agent-dir-arg}.d.ts`, `dist/core/{messages,bash-executor}.d.ts`,
`docs/{rpc,rpc-commands,json,message-types,session-format,sdk}.md` and
`pi --help` are identical to 1.8.0. No wire changes; the live suite passes
unmodified.

- Codemode scripts gained an `api(...)` lookup, and the tools they can call
  moved into a `codemode` system-prompt section (`codemode.inlineBudget`
  now defaults to 0). This is prompt-side only.
- Models can carry `rank` and `label`, which `/model` and `--list-models`
  use for ordering. A fuzzy `--model` pattern picks the lowest rank first.
- New `/login google-ai-ultra` subscription sign-in.

## [1.8.0] - 2026-12-03

Re-pin to pi **1.8.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/cli/{args,agent-dir-arg}.d.ts`, `dist/core/{messages,bash-executor}.d.ts`,
`docs/{rpc,rpc-commands,json,message-types}.md`, pi-agent-core and `pi --help`
are identical to 1.7.0. No wire changes.

- pi-ai's `KnownImageApi` gained `openrouter-chat-images` (OpenRouter's
  chat-completions image API, renamed from `openrouter-images`, which now
  means the `POST /images` endpoint). Model `api` is a plain string in this
  crate, so nothing changes here.
- `SessionManager.open(path)` without a session directory now creates new
  sessions (`/new`, `/fork`, `/clone`) in the default directory for the
  session's cwd, not next to the opened file. Pass
  `PiCliBuilder::session_dir` to choose the folder.
- `pi.appendUsage()` lets extensions write `usage` session-file entries.
  This crate does not model session-file entries.

## [1.7.0] - 2026-11-27

Re-pin to pi **1.7.0**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*`,
`dist/core/{messages,bash-executor}.d.ts` and `docs/{rpc,rpc-commands,json,message-types}.md`
are identical to 1.6.1.

- **Added:** `PiCliBuilder::agent_dir` emits `--agent-dir <dir>`, pi 1.7.0's
  command-line form of `PI_CODING_AGENT_DIR` (config directory for settings,
  auth, models and resources; overrides the env var).
- pi-ai's `Usage` gained an optional `imageOutput` token count (a subset of
  `output`, like `reasoning`). It rides `Usage::extra` alongside the other
  optional breakdowns.
- Upstream removed install telemetry (`enableInstallTelemetry`,
  `PI_TELEMETRY`); nothing in this crate referenced it.

## [1.6.1] - 2026-11-25

Re-pin to pi **1.6.1**. `dist/modes/json-event.d.ts`, `dist/modes/rpc/*.d.ts`,
`dist/cli/args.d.ts` and pi-ai's `dist/types.d.ts` are byte-identical to 1.6.0.

- **Breaking (struct field):** the `bash` RPC result and `bashExecution`
  messages now carry `fullOutputError` when truncated output could not be
  saved to a temp file (full, over-quota or unwritable temp dir). Modeled as
  `BashResult::full_output_error` and
  `PiMessage::BashExecution::full_output_error`. Previously pi crashed in
  that case; now it keeps the truncated output and reports the reason here.
- RPC JSONL reading no longer rescans incomplete lines per chunk (large
  lines such as image messages are now linear-time upstream); framing is
  unchanged.
- Ending RPC mode while a `bash` command runs now kills it on Windows too.

## [1.6.0] - 2026-11-20

Re-pin to pi **1.6.0**. No RPC wire changes: `dist/modes/json-event.d.ts`,
`dist/modes/rpc/*.d.ts`, `dist/cli/args.d.ts` and pi-ai's `dist/types.d.ts`
are byte-identical to 1.5.2.

- Upstream now subscribes the RPC event stream before binding extensions, so
  events emitted by extension `session_start` handlers (such as
  `entry_appended`) now reach RPC clients, and `new_session`,
  `switch_session`, `fork` and `clone` no longer run those handlers twice.
  These arrive as ordinary `PiEvent`s.
- Session-replacement diagnostics (extension load failures, unmatched
  `enabledModels` patterns, `Could not restore model`) are now written to
  stderr in RPC mode; stdout stays protocol-only.
- New upstream `gpt-6.2-astra` and `gpt-6.2-sol` models (`gpt-6.2-sol` is the
  new default for `openai`, `azure` and `openai-codex`). The crate passes
  provider and model ids through as strings, so no type changes are needed.
- `pi --help` only renames the Qwen Token Plan env vars
  (`QWEN_TOKEN_PLAN_TEAM_*` / `QWEN_TOKEN_PLAN_INDIVIDUAL_*`).

## [1.5.2] - 2026-11-11

Re-pin to pi **1.5.2**. No RPC wire changes: `dist/modes/json-event.d.ts`,
`dist/modes/rpc/*.d.ts`, `dist/cli/args.d.ts`, `pi --help` and pi-ai's
`dist/types.d.ts` are byte-identical to 1.5.1.

- Upstream added a `Fork` choice when resuming a session whose working
  directory no longer exists (interactive mode, `/resume`, `/import`). This
  only affects the interactive path, not RPC mode.

## [1.5.1] - 2026-11-09

Re-pin to pi **1.5.1**. No RPC wire changes: `dist/modes/json-event.d.ts`
and `dist/modes/rpc/rpc-types.d.ts` are byte-identical to 1.5.0.

- Upstream changed RPC shutdown: on stdin EOF, pi now waits for pending work
  before it exits, and SIGTERM/SIGHUP start the same orderly shutdown (a second
  signal exits immediately). `PiRpcClient::shutdown()` still kills the child, so
  its behaviour is unchanged.
- New upstream `qwen-token-plan-individual-cn` provider and `claude-fable-5-2`
  model. The crate passes provider and model ids through as strings, so no
  type changes are needed.

## [1.5.0] - 2026-11-02

### Added

- `UsageCost::total_from_provider` — pi 1.5.0's new optional
  `usage.cost.totalFromProvider`. It is `true` when `total` is the cost
  billed by the provider and not the catalog estimate. Absent means
  `false`. Previously the field was silently dropped.

### Changed

- Re-baseline the tested pin to pi **1.5.0** (from 1.4.0). `dist/modes/rpc/`,
  `json-event.d.ts`, `cli/args.d.ts`, `docs/rpc.md` and `docs/json.md` are
  identical. `pi --help` changes are wording only, plus an optional
  `[output]` argument on `--export`. `docs/message-types.md` now says the
  assistant `responseModel` (kept in `PiMessage::Assistant::extra`) may
  equal the requested model. The tool-parameter move from TypeBox to
  `pi-schema` only changes the extension API, not the wire.

## [1.4.0] - 2026-10-21

### Changed

- Re-baseline the tested pin to pi **1.4.0** (from 1.3.0). No wire changes:
  `dist/modes/rpc/`, `json-event.d.ts`, `docs/rpc*.md`, `docs/json.md` and
  `pi --help` are identical, and the exact-version `pi-ai` /
  `pi-agent-core` `.d.ts` diffs touch only request options (client
  identity, telemetry span, System One compat), not messages, events or
  content blocks.

## [1.3.0] - 2026-10-15

### Added

- `ContentBlock::ToolCall::arguments_error` — pi 1.3.0's new optional
  `argumentsError` on assistant `toolCall` blocks. It is set when the
  model's full arguments text was not a valid JSON object; `arguments` is
  then `{}` and the call fails tool argument validation instead of running
  with a partial parse.

### Changed

- **Breaking:** `ContentBlock::ToolCall` has a new field, so struct-literal
  construction and patterns that list every field without `..` need
  updating.
- Re-baseline the tested pin to pi **1.3.0** (from 1.2.0). The RPC wire
  surface is otherwise unchanged: `dist/modes/rpc/`, `json-event.d.ts`,
  `dist/cli/args.d.ts`, `docs/rpc*.md`, `docs/json.md` and `pi --help` are
  byte-identical to 1.2.0, and `pi-agent-core` types are unchanged. The
  live suite passes unmodified. Behavioural changes now documented on the
  builder: `--model` matching several providers prefers the one with
  credentials and otherwise asks for `--provider` (previously catalog
  order), and `--tools +name`/`-name` on a resumed session applies on top
  of the session's active tools.

## [1.2.0] - 2026-10-14

### Changed

- Re-baseline the tested pin to pi **1.2.0** (from 1.1.0). The RPC wire
  surface is unchanged: `dist/modes/rpc/`, `json-event.d.ts`,
  `docs/rpc.md`, `docs/json.md` and `pi --help` are byte-identical to
  1.1.0, `pi-agent-core` types are unchanged, and the `pi-ai` type
  changes are a refactor (model/compat types moved into schema modules
  with the same shapes). The live suite passes unmodified. `--print` now
  exits nonzero when the final response is cut off at the output token
  limit (`length` stop reason), still printing the partial text; the
  `print` docs say so.

## [1.1.0] - 2026-10-08

### Changed

- Re-baseline the tested pin to pi **1.1.0** (from 1.0.4). The RPC wire
  surface is unchanged: `dist/modes/rpc/` and `json-event.d.ts` are
  byte-identical to 1.0.4, and the live suite passes unmodified. The
  `agent_settled` event now carries `aborted: bool`; the crate does not
  model `agent_settled`, so it still arrives as `PiEvent::Unknown` with
  the field in `payload`. `pi --help` documents `+name` / `-name` entries
  for `--tools`, which adjust the default tool selection instead of
  replacing it. The `tools` docs say so.

## [1.0.4] - 2026-10-05

### Added

- `PiCliBuilder::no_mcp` — the new `--no-mcp` flag (pi 1.0.4+): disable the
  built-in MCP support for the run, so no servers connect and there are no
  MCP tools.

### Changed

- Re-baseline the tested pin to pi **1.0.4** (from 1.0.3). The RPC wire
  surface is unchanged: `dist/modes/rpc/` and `json-event.d.ts` are
  byte-identical to 1.0.3, and the live suite passes unmodified. `pi --help`
  adds `--no-mcp`, and `--tools` / `--exclude-tools` now take `*` patterns
  (an allowlist keeps MCP tools unless an entry starts with `mcp__`; the
  denylist applies to MCP tools too). The `tools` / `exclude_tools` docs say
  so.

## [1.0.3] - 2026-10-05

### Changed

- Re-baseline the tested pin to pi **1.0.3** (from 1.0.2). The RPC wire
  surface is unchanged: `dist/modes/rpc/` and `json-event.d.ts` are
  byte-identical to 1.0.2, `pi --help` is byte-identical, and the live
  suite passes unmodified. Upstream 1.0.3 renames the Azure provider
  `azure-openai-responses` → `azure` (pass `--provider azure` now), adds
  Azure Foundry Chat Completions, and makes codemode `image()` save each
  image to a temp file.

## [1.0.2] - 2026-10-04

### Changed

- Re-baseline the tested pin to pi **1.0.2** (from 1.0.0; 1.0.1 was skipped).
  The RPC wire surface is unchanged: `dist/modes/rpc/` and `json-event.d.ts`
  are byte-identical to 1.0.0, `pi --help` is byte-identical, and the live
  suite passes unmodified. Upstream 1.0.1/1.0.2 touch MCP config/OAuth,
  model config and provider composition, the extension runner, and docs.

## [1.0.0] - 2026-10-02

### Changed

- Re-baseline the tested pin to pi **1.0.0** (from 0.99.2). The RPC wire
  surface is unchanged: `dist/modes/rpc/rpc-types.d.ts`, `json-event.d.ts`
  and the packaged `rpc.md`/`json.md`/`message-types.md` docs are
  byte-identical to 0.99.2, and the live suite passes unmodified. Upstream
  1.0.0 is a TUI/login/codemode release (fullscreen by default, Radius
  `/login`, `models.generateImages()`, MCP OAuth hardening).
- pi 1.0.0 rejects `--provider` without `--model` (`Error: --provider
  requires --model`, exit 1) instead of silently running the default model
  from another provider (earendil-works/pi#10236). `PiCliBuilder::provider`
  now documents that it must be paired with `PiCliBuilder::model`; the crate
  passes both flags through unchanged, so a builder that set only
  `provider` fails at spawn with pi's own error.

## [0.99.2] - 2026-10-01

### Changed

- Re-baseline the tested pin to pi **0.99.2** (from 0.99.1). `pi --help` and
  the RPC docs are unchanged (doc edits cover codemode deferred tools,
  `pi mcp add --oauth-client-name/--description`, `/reload` of
  `defaultTools`, and Anthropic workload identity federation); the live
  suite passes unmodified — pin-only release.

## [0.99.1] - 2026-09-30

Re-baseline the tested pin to pi **0.99.1** (from 0.87.1; upstream jumped
0.87.1 → 0.99.0 → 0.99.1 with no releases in between) and model the RPC
wire drift. The RPC command set (`dist/modes/rpc/rpc-types.d.ts`) and the
event name set in the packaged docs are unchanged; everything below is
additive on the wire. The unmodified 0.87.1 crate still passes its live
tier against 0.99.1.

### Added

- `InputDisposition` (`handled` / `queued` / `started`, open set) and
  `RpcResponse::disposition()`. pi 0.99.0 acknowledges a successful
  `prompt`, `steer` or `follow_up` with `data.disposition`
  (earendil-works/pi#9098, #9803): `started` when the prompt began a run,
  `queued` when pi held the input during a run, `handled` when an
  extension command or input handler consumed it — in which case no run
  started and there is no `agent_settled` to wait for. Earlier CLIs sent a
  bare success envelope, for which the accessor returns `None`.
- `PiMessage::Assistant::thinking_level` (wire `thinkingLevel`): the pi
  thinking level the agent loop requested for the response. Previously the
  key would have landed in `extra`.
- A fresh RPC tool-use corpus captured against 0.99.1
  (`test_cases/rpc_tool_use_0_99_1.jsonl`); the corpus tests run over all
  three captures and pin the prompt disposition, the typed thinking level
  and the `structuredContent` twin on built-in `bash` results.

### Changed

- **Breaking:** `PiEvent::ToolExecutionStart`, `::ToolExecutionUpdate` and
  `::ToolExecutionEnd` gain `parent_tool_call_id: Option<String>` (wire
  `parentToolCallId`). pi 0.99.0 lets a tool run other tools
  (`ctx.executeTool()`, used by the new `codemode` tool and MCP calls made
  from its scripts); those nested calls emit tool-execution events with
  the calling tool's id as parent and a `<parent id>/<n>` `toolCallId`,
  and never appear as tool calls or tool results in the transcript.
  Patterns that list every field need a `..`.

### Not modeled

- The new `pi mcp add|remove|list|login|logout` management subcommand, the
  `-e builtin:<name>` extension form and `--no-extensions` now also
  disabling built-in extensions: `PiCliBuilder` has no extension flags;
  pass them through `extra_args`.
- `nestedCalls` on a calling tool's `toolResult` message and the new
  `type` discriminator (`chat` / `image` / `classifier`) on catalog models
  stay reachable through the `extra` maps.
- `docs/session-format.md` additions (`thinkingLevel` on stored assistant
  messages, `pi.virtual-model-state` custom entries): this crate does not
  parse session files.

## [0.87.1] - 2026-09-23

### Changed

- Re-baseline the tested pin to pi **0.87.1** (from 0.87.0). No wire
  changes on the RPC surface: `pi --help` is byte-identical between the
  two releases, the RPC command set in the packaged docs is unchanged,
  and the full live tier passes unmodified. Upstream's 0.87.1 changes are
  model-catalog additions (Claude Opus 5.5, GPT-6 Sol/Luna, Grok 4.7 as
  the xAI default) and bug fixes. The packaged docs were reorganized in
  this release (`rpc.md` split into `rpc-commands.md`,
  `rpc-extension-ui.md` and `message-types.md`; `json.md` rewritten as
  the canonical event reference), so the byte-diff signal this changelog
  usually cites is noisy from here on; compare command and event name
  sets instead.

## [0.87.0] - 2026-09-22

### Changed

- Re-baseline the tested pin to pi **0.87.0** (from 0.86.1). No wire
  changes on the RPC surface: the packaged `docs/{json,rpc}.md` and the
  `pi --help` output are byte-identical between the two releases, and
  the full live tier passes unmodified. Upstream's 0.87.0 changes are
  SDK-side (`finishTurn` replaces `shouldStopAfterTurn`, canonical
  `SessionManager` context, `context_with_system` and
  `agent_before_settle` extension events, per-model image input limits)
  plus a new append-only `context_edit` session entry in
  `docs/session-format.md`. This crate does not parse session files, so
  the new entry type needs no modeling.

## [0.86.1] - 2026-09-21

### Changed

- Re-baseline the tested pin to pi **0.86.1** (from 0.86.0). No wire
  changes: the packaged `docs/{json,rpc,session-format,sdk}.md` are
  byte-identical between the two releases, and the full live tier
  passes unmodified. Upstream's only user-visible addition is a `meta`
  provider (Muse Spark models via `/login meta` or `META_API_KEY`);
  the crate passes provider names through as strings, so
  `.provider("meta")` works with no type changes.

## [0.86.0] - 2026-09-20

### Added

- `PiMessage::System` — pi 0.86.0 moved the system prompt and tool
  loadout into the transcript (earendil-works/pi#9548). Every turn now
  opens with a `role: "system"` message (`message_start` /
  `message_end` before the user message, and first in `agent_end`'s
  `messages`) carrying named prompt `sections`, `toolsAdded`
  declarations, and `toolsRemoved` references. Without this variant the
  stream failed at the first frame of every model turn with
  `unknown variant "system"`.
- A fresh RPC tool-use capture, `test_cases/rpc_tool_use_0_86_0.jsonl`,
  alongside the 0.84.4 one; the corpus tests now run over both, and a
  new test pins the leading system message's sections and tool set.

### Changed

- Re-baseline the tested pin to pi **0.86.0** (from 0.85.1). The full
  live tier passes against 0.86.0 once the variant lands: six
  credential-free RPC checks, the streamed model turn, and the
  model-tool conformance trio. The `tool_execution_end`-without-`args`
  quirk is still present and now pinned on both captures.

## [0.85.1] - 2026-09-06

### Changed

- Re-baseline the tested pin to pi **0.85.1** (from 0.84.4): the full
  live tier passes unchanged — six credential-free RPC checks, a
  streamed model turn, the model-tool conformance trio (disk-verified),
  and the 5 corpus tests over the committed 0.84.4 tool-use capture,
  which still parses fully typed. Pin-only release.

## [0.84.4] - 2026-09-02

### Changed

- Pin forward out of alpha: the crate version now names the tested pi
  release per the version-means-tested convention. Evidence: the full
  live tier passes 10/10 against pi 0.84.4 — six credential-free RPC
  checks, a streamed model turn, and the model-tool conformance trio
  (read a planted nonce, write a requested nonce, bash with a
  disk-visible side effect; write/bash verified on disk) — plus the
  committed 117-record tool-use corpus, fully typed.

## [0.0.1] - 2026-09-01

### Added

- Initial **alpha** release, tested against pi 0.84.4. The crate
  version intentionally does not yet track the tested CLI release;
  it will jump to the pi version once the API settles and the pin
  is moved forward.
  (`@earendil-works/pi-coding-agent`; requires Node 22+):
  - `PiCliBuilder` — typed argv for `--mode json` / `--mode rpc`
    invocations (provider, model, session, tools, thinking, extras).
  - `rpc` — the headless command protocol: typed `RpcCommand`s with id
    correlation, the response envelope, `AgentState` / `BashResult` /
    message views, and `RpcCommand::Raw` passthrough for unmodeled
    commands.
  - `io` — `PiEvent` (lifecycle + tool events, `Unknown` preserves
    payloads) and `PiMessage` (user / assistant / toolResult /
    bashExecution) with content blocks and usage accounting.
  - `PiRpcClient` — async (Tokio) client honoring the strict LF-only
    JSONL framing contract.
  - Live integration tier that is credential-free: drives a real
    `pi --mode rpc` process through state, model catalog, bash round
    trips (typed results landing in `get_messages`), and clean failure
    envelopes.
