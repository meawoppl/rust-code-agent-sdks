use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

use super::content_blocks::{ContentBlock, ToolUseBlock};
use super::control::{ControlCancelRequest, ControlRequest, ControlResponse};
use super::errors::{AnthropicError, ParseError};
use super::message_types::{AssistantMessage, SystemMessage, UserMessage};
use super::rate_limit::RateLimitEvent;
use super::result::ResultMessage;

/// Top-level enum for all possible Claude output messages
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClaudeOutput {
    /// System initialization message
    System(SystemMessage),

    /// User message echoed back
    User(UserMessage),

    /// Assistant response
    Assistant(AssistantMessage),

    /// Result message (completion of a query)
    Result(ResultMessage),

    /// Claude Code internal workflow-journal result event.
    #[serde(rename = "result")]
    TranscriptResult(TranscriptMessage),

    /// Control request from CLI (tool permissions, hooks, etc.)
    ControlRequest(ControlRequest),

    /// Control response from CLI (ack for initialization, etc.)
    ControlResponse(ControlResponse),

    /// Withdrawal of an earlier control request (e.g. a permission prompt
    /// that is no longer needed). Dismiss any pending UI for its `request_id`.
    ControlCancelRequest(ControlCancelRequest),

    /// API error from Anthropic (500, 529 overloaded, etc.)
    Error(AnthropicError),

    /// Rate limit status event
    RateLimitEvent(RateLimitEvent),

    /// Raw API stream event emitted with `--include-partial-messages`.
    StreamEvent(StreamEventMessage),

    /// Progress update for a running tool.
    ToolProgress(ToolProgressMessage),

    /// Fate of a queued command (slash command or queued user prompt).
    CommandLifecycle(CommandLifecycleMessage),

    /// Authentication status update.
    AuthStatus(AuthStatusMessage),

    /// Summary of preceding tool uses.
    ToolUseSummary(ToolUseSummaryMessage),

    /// Predicted next user prompt.
    PromptSuggestion(PromptSuggestionMessage),

    /// Conversation reset notification.
    ConversationReset(ConversationResetMessage),

    /// Claude Code internal transcript progress event.
    Progress(TranscriptMessage),

    /// Claude Code internal queue event.
    #[serde(rename = "queue-operation")]
    QueueOperation(TranscriptMessage),

    /// Claude Code internal PR link metadata event.
    #[serde(rename = "pr-link")]
    PrLink(TranscriptMessage),

    /// Claude Code internal file history snapshot event.
    #[serde(rename = "file-history-snapshot")]
    FileHistorySnapshot(TranscriptMessage),

    /// Claude Code internal session summary event.
    Summary(TranscriptMessage),

    /// Claude Code internal mode metadata event.
    Mode(TranscriptMessage),

    /// Claude Code internal permission mode metadata event.
    #[serde(rename = "permission-mode")]
    PermissionMode(TranscriptMessage),

    /// Claude Code internal attachment metadata event.
    Attachment(TranscriptMessage),

    /// Claude Code internal AI-generated title event.
    #[serde(rename = "ai-title")]
    AiTitle(TranscriptMessage),

    /// Claude Code internal last prompt pointer event.
    #[serde(rename = "last-prompt")]
    LastPrompt(TranscriptMessage),

    /// Claude Code internal session started event.
    Started(TranscriptMessage),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamEventMessage {
    /// The Anthropic streaming event. Never fails to parse: unknown or
    /// unexpected shapes are [`StreamEvent::Unknown`](super::StreamEvent::Unknown).
    pub event: super::StreamEvent,
    pub parent_tool_use_id: Option<String>,
    pub uuid: String,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttft_ms: Option<u64>,
    /// Client uuid of the user message that triggered this turn, stamped on
    /// the turn's first non-ping stream event so a consumer can bind the
    /// reply stream to the send it answers. Since CLI 2.1.269 the turn's
    /// first complete assistant message is stamped too, independently, so
    /// the same uuid may appear on both frames. Absent on later stream
    /// events, on synthetic/scheduled turns, and from CLIs before 2.1.259.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_message_uuid: Option<String>,
    /// Client uuids of every user message whose prompt this turn has consumed
    /// so far, in consumption order. Always contains `user_message_uuid`; at
    /// most 64 entries. Present exactly when `user_message_uuid` is; absent
    /// from CLIs before 2.1.259 (fall back to `user_message_uuid`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub user_message_uuids: Vec<String>,
    /// Why this frame's turn is the automatic re-run of a turn a worker
    /// restart interrupted: the host's `CLAUDE_CODE_RESUME_REASON` when it set
    /// one, else `interrupted_turn`. Stamped on the same reply frames as
    /// `user_message_uuid`, so a consumer can tell the re-run's first reply
    /// from the interrupted attempt's. Absent on every other turn, on
    /// `thinking_tokens` frames, and from CLIs before 2.1.268.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume_reason: Option<String>,
    /// The `thinking.display` value Claude Code put in the API request body
    /// for the response this event belongs to — i.e. which display the
    /// thinking text was *requested* with, not how to show it. Set on
    /// `message_start`, on a thinking block's `content_block_start` and on
    /// `thinking_delta` events when the request body had a display; absent
    /// on every other event, on Remote Control sessions and from CLIs before
    /// 2.1.283. Two responses of one turn can differ. Marked `@internal`
    /// upstream, so treat the value set as open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking_display: Option<String>,
    /// Set on a `message_stop` that Claude Code produced itself after it
    /// stopped reading a response because the API's stream failed, stalled
    /// or ended early: that response's content blocks from
    /// [`AbandonedBlocks::from_block_index`] up have no assistant message and
    /// never will, so a consumer that drew them from stream events can remove
    /// them. Absent on every other `message_stop`, on Remote Control sessions
    /// and from CLIs before 2.1.292. Marked `@internal` upstream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abandoned_blocks: Option<AbandonedBlocks>,
    /// The API's id (`msg_…`) of the response this event belongs to:
    /// `event.message.id` on its `message_start`, `message.id` on its
    /// assistant messages. Not a message `uuid`. Set on every event from a
    /// response's `message_start` to its `message_stop`, so a consumer that
    /// missed the `message_start` can still tell responses apart; a replayed
    /// `message_start` can make two responses share an id. Absent on pings,
    /// on Remote Control sessions, on some plugin-produced events and from
    /// CLIs before 2.1.295. An absent key states nothing about which
    /// response the event belongs to. Marked `@internal` upstream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_message_id: Option<String>,
    /// Always `true` when present. Set on a response's `message_start` when
    /// `CLAUDE_CODE_WEBSEARCH_CITATIONS` is on in a non-interactive session:
    /// each run of adjacent text blocks then arrives as one assistant message
    /// with one joined text block, whose non-`web_search_result_location`
    /// citations carry `span_start`/`span_end` (Unicode code points, end
    /// exclusive) into the joined text. The `content_block_*` events still
    /// show each block by its own index. Absent from CLIs before 2.1.295.
    /// Marked `@internal` upstream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_runs_joined: Option<bool>,
    /// The uuids of the `project_doc_reads` rows that this turn wrote ahead
    /// of its first model request and that give the text of an added
    /// claude.ai Project document (Claude Code's own read of the Project's
    /// documents). A row with only replaced, edited or removed documents is
    /// not listed, nor is a row from before the conversation's first reply.
    /// `Some(vec![])` when the turn wrote no row to list, so a consumer that
    /// read the transcript at the turn's start can tell whether that read
    /// lacks such a row; the rows may not have reached the session server
    /// yet. Present exactly when
    /// [`user_message_uuid`](Self::user_message_uuid) is; absent from older
    /// producers, and then it states nothing. Marked `@internal` upstream
    /// (CLI 2.1.323+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed_rows: Option<Vec<String>>,
}

/// The cut-short response named by [`StreamEventMessage::abandoned_blocks`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AbandonedBlocks {
    /// The API's id (`msg_…`) of the response that was cut short:
    /// `event.message.id` on its `message_start`, `message.id` on its
    /// assistant messages. Not a message `uuid`.
    pub api_message_id: String,
    /// Blocks of the response at this `event.index` and above have no
    /// assistant message and never will. 0 means the whole response; can be
    /// higher than every index the consumer has seen.
    pub from_block_index: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolProgressMessage {
    pub tool_use_id: String,
    pub tool_name: String,
    pub parent_tool_use_id: Option<String>,
    pub elapsed_time_seconds: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_id: Option<String>,
    pub uuid: String,
    pub session_id: String,
    /// True when this event was emitted only to keep the stream alive, not
    /// because the tool reported progress.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heartbeat: Option<bool>,
    /// Subagent type for progress from a `Task` tool's subagent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent_type: Option<String>,
    /// Present while a subagent API call is being retried after an error.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent_retry: Option<SubagentRetry>,
    /// What the tool is doing, for display (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// Retry state carried on a [`ToolProgressMessage`] while a subagent API
/// call is retried after an error.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubagentRetry {
    pub agent_id: String,
    pub attempt: u64,
    pub max_retries: u64,
    pub retry_delay_ms: u64,
    pub error_status: Option<u16>,
    pub error_category: String,
}

/// `command_lifecycle` message — the fate of a queued command (slash command
/// or queued user prompt): `queued` when the inbound message enters the
/// command queue, `started` when it drains into a turn, then exactly one
/// terminal state (`completed`, `cancelled`, or `discarded`). Commands
/// enqueued without a client-supplied uuid emit no lifecycle events. Not a
/// strict pairing — a terminal state may arrive for a `command_uuid` that
/// never emitted `started`, and internally-enqueued commands skip `queued`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandLifecycleMessage {
    /// The queued command's uuid — the client-supplied uuid on the inbound
    /// message (distinct from the universal per-frame `uuid`).
    pub command_uuid: String,
    pub state: CommandLifecycleState,
    /// Present, and true, only on a repeated `queued` frame written to the
    /// VS Code panel: the plugin hooks of this `immediate` command, typed
    /// during a turn, have run and answered ahead of its turn. The command is
    /// still queued, and its own turn prints the answer (CLI 2.1.300+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran_ahead: Option<bool>,
    /// Only on `started`, and only when the command being started is a
    /// scheduler fire; matches the `UserPromptSubmit` hook's `source`. A fire
    /// removed from the queue without being started gets only its terminal
    /// state, without this key. Advertised by the
    /// `lifecycle_wakeup_source_v1` capability on `system/init`
    /// (CLI 2.1.307+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wakeup_source: Option<CommandWakeupSource>,
    /// Only beside [`CommandWakeupSource::LoopWakeup`]: the epoch-millisecond
    /// time the fired wakeup was set for (the `scheduledFor` of the
    /// `ScheduleWakeup` call that armed it). The fire itself can come earlier
    /// or later. A host keeping an idle session alive for a wakeup should stop
    /// waiting only when this equals the time it is waiting for, and needs a
    /// time limit of its own past it, since a fire that never starts sends no
    /// such frame (CLI 2.1.307+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_for: Option<f64>,
    /// Only on `cancelled`, and only `true`: as the frame is written no turn
    /// is under way and nothing that would start one is queued or held, so
    /// no result frame is owed. It does not cover a message the CLI has not
    /// read yet, or what the CLI starts by itself (background work, a task's
    /// report). Absence does not promise a result; do not rely on it for an
    /// interrupt with `cancel_queued`. Advertised by the `lifecycle_idle_v1`
    /// capability on `system/init`. Marked `@internal` upstream
    /// (CLI 2.1.334+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle: Option<bool>,
    pub uuid: String,
    pub session_id: String,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// Which scheduler fired a command, from
/// [`CommandLifecycleMessage::wakeup_source`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CommandWakeupSource {
    /// A `ScheduleWakeup` (dynamic `/loop`) wakeup fired.
    LoopWakeup,
    /// Any other scheduled-task fire, such as a `CronCreate` job or the
    /// notice for scheduled tasks that were missed.
    ScheduleWakeup,
    /// A source not yet known to this version of the crate.
    Unknown(String),
}

impl CommandWakeupSource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LoopWakeup => "loop_wakeup",
            Self::ScheduleWakeup => "schedule_wakeup",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl std::fmt::Display for CommandWakeupSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for CommandWakeupSource {
    fn from(s: &str) -> Self {
        match s {
            "loop_wakeup" => Self::LoopWakeup,
            "schedule_wakeup" => Self::ScheduleWakeup,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for CommandWakeupSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CommandWakeupSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Lifecycle state carried by a [`CommandLifecycleMessage`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CommandLifecycleState {
    /// The inbound message entered the command queue.
    Queued,
    /// The command drained into a turn.
    Started,
    /// The turn that consumed the command ended cleanly.
    Completed,
    /// Removed by cancel, swept by an interrupt with `cancel_queued: true`
    /// (or, on CLI 2.1.321+ in a remote session behind a flag, by a plain
    /// interrupt, which cancels only messages the server had re-sent; see
    /// `cancelled` on the interrupt's response), caught before dispatch, or
    /// consumed into a turn that was aborted or died on a hard failure.
    Cancelled,
    /// The session ended with the command still queued.
    Discarded,
    /// A state not yet known to this version of the crate.
    Unknown(String),
}

impl CommandLifecycleState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Queued => "queued",
            Self::Started => "started",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Discarded => "discarded",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl std::fmt::Display for CommandLifecycleState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for CommandLifecycleState {
    fn from(s: &str) -> Self {
        match s {
            "queued" => Self::Queued,
            "started" => Self::Started,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            "discarded" => Self::Discarded,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for CommandLifecycleState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CommandLifecycleState {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStatusMessage {
    #[serde(rename = "isAuthenticating")]
    pub is_authenticating: bool,
    pub output: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The setting whose command `error` is about. Absent when there is no
    /// `error`, when no setting holds the command, and from CLIs before
    /// 2.1.337. Treat [`AuthErrorSource::Unknown`] as absent. Marked
    /// `@internal` upstream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_source: Option<AuthErrorSource>,
    pub uuid: String,
    pub session_id: String,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// [`AuthStatusMessage::error_source`] — the setting whose command failed
/// (CLI 2.1.337+).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AuthErrorSource {
    /// `apiKeyHelper`; `error` starts with the setting's name.
    ApiKeyHelper,
    /// `awsAuthRefresh`; `error` is what the command last wrote to stderr.
    AwsAuthRefresh,
    /// `gcpAuthRefresh`; `error` is what the command last wrote to stderr.
    GcpAuthRefresh,
    /// A value not yet known to this version of the crate.
    Unknown(String),
}

impl AuthErrorSource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ApiKeyHelper => "apiKeyHelper",
            Self::AwsAuthRefresh => "awsAuthRefresh",
            Self::GcpAuthRefresh => "gcpAuthRefresh",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl std::fmt::Display for AuthErrorSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for AuthErrorSource {
    fn from(s: &str) -> Self {
        match s {
            "apiKeyHelper" => Self::ApiKeyHelper,
            "awsAuthRefresh" => Self::AwsAuthRefresh,
            "gcpAuthRefresh" => Self::GcpAuthRefresh,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for AuthErrorSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AuthErrorSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolUseSummaryMessage {
    pub summary: String,
    pub preceding_tool_use_ids: Vec<String>,
    pub uuid: String,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptSuggestionMessage {
    pub suggestion: String,
    pub uuid: String,
    pub session_id: String,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// Emitted when the conversation is reset mid-stream (e.g. `/clear` sent as
/// user input). **Identity semantics, measured live against CLI 2.1.232 —
/// two traps here:**
///
/// 1. **The session id rotates.** After this frame the same process re-inits
///    and every subsequent frame carries a NEW `session_id`; both the old
///    and new ids get real transcript files on disk. A consumer keying a
///    live stream's transcript by its first-seen session id will
///    mis-attribute everything after a reset — treat this frame as a
///    session-identity boundary and adopt the next `system` init's id.
/// 2. **`new_conversation_id` is not the successor session id.** In live
///    measurement it matched nothing: not the post-reset `session_id`, no
///    transcript file, never referenced by any later frame. Do not key on
///    it.
///
/// Pinned by `conversation_reset_rotates_the_session_id` in the live
/// integration tests.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationResetMessage {
    /// A fresh id announced for the new conversation. **Not** observed to
    /// match the post-reset `session_id` or anything else on the wire or
    /// disk — see the type-level docs before using.
    pub new_conversation_id: String,
    pub uuid: String,
    /// The OLD session id — the identity being retired by this reset.
    pub session_id: String,
    /// What discarded the conversation. Informational: reset on every
    /// `conversation_reset` frame whatever this says, and treat an absent
    /// (CLI before 2.1.281) or unrecognized value as an unspecified reset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<ConversationResetTrigger>,
    /// Only with trigger `clear`: the uuid of the user message whose
    /// `/clear` was executed (the client's own uuid for that message when it
    /// came from a Remote Control or stream-json client, otherwise the uuid
    /// the CLI assigned to the typed command). Lets a consumer match this
    /// frame to a `/clear` message it has already seen, wiping once whichever
    /// arrives first. Absent for the other triggers, when that uuid is not a
    /// canonical UUID, and from CLIs before 2.1.281.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_message_uuid: Option<String>,
    /// Only beside [`user_message_uuid`](Self::user_message_uuid): `true`
    /// when a person sent that message (origin `human`), for example from a
    /// Remote Control client, so a host that did not send it can follow the
    /// reset as the person's. Absence does not mean that no person did:
    /// CLIs before 2.1.329 and cloud sessions never send it. Upstream types
    /// it as the literal `true`. Marked `@internal` upstream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_message_from_human: Option<bool>,
    /// When the reset happened, as an ISO 8601 string in UTC from the clock
    /// of the process that performed it. Meant for display, not for ordering
    /// frames. Absent from CLIs before 2.1.281; fall back to the time the
    /// frame was received.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// What discarded the conversation ([`ConversationResetMessage::trigger`],
/// CLI 2.1.281+).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConversationResetTrigger {
    /// The `/clear` command (or its `/reset` and `/new` aliases).
    Clear,
    /// Leaving plan mode with the clear-context option.
    PlanModeExit,
    /// A flow that starts a fresh session to implement an approved plan.
    FreshSession,
    /// An onboarding flow re-run inside an existing session.
    Onboarding,
    /// A trigger not yet known to this version of the crate.
    Unknown(String),
}

impl ConversationResetTrigger {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Clear => "clear",
            Self::PlanModeExit => "plan_mode_exit",
            Self::FreshSession => "fresh_session",
            Self::Onboarding => "onboarding",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl std::fmt::Display for ConversationResetTrigger {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for ConversationResetTrigger {
    fn from(s: &str) -> Self {
        match s {
            "clear" => Self::Clear,
            "plan_mode_exit" => Self::PlanModeExit,
            "fresh_session" => Self::FreshSession,
            "onboarding" => Self::Onboarding,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for ConversationResetTrigger {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ConversationResetTrigger {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Raw preserved record for Claude Code transcript-only message types.
///
/// These events are emitted in `~/.claude/projects/**/*.jsonl`, not in the
/// public `--output-format stream-json` protocol. Keeping them typed at the
/// top level lets corpus tests parse real transcript files without losing the
/// original payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptMessage {
    #[serde(flatten)]
    pub data: Map<String, Value>,
}

impl ClaudeOutput {
    /// Get the message type as a string
    pub fn message_type(&self) -> String {
        match self {
            ClaudeOutput::System(_) => "system".to_string(),
            ClaudeOutput::User(_) => "user".to_string(),
            ClaudeOutput::Assistant(_) => "assistant".to_string(),
            ClaudeOutput::Result(_) => "result".to_string(),
            ClaudeOutput::TranscriptResult(_) => "result".to_string(),
            ClaudeOutput::ControlRequest(_) => "control_request".to_string(),
            ClaudeOutput::ControlResponse(_) => "control_response".to_string(),
            ClaudeOutput::ControlCancelRequest(_) => "control_cancel_request".to_string(),
            ClaudeOutput::Error(_) => "error".to_string(),
            ClaudeOutput::RateLimitEvent(_) => "rate_limit_event".to_string(),
            ClaudeOutput::StreamEvent(_) => "stream_event".to_string(),
            ClaudeOutput::ToolProgress(_) => "tool_progress".to_string(),
            ClaudeOutput::CommandLifecycle(_) => "command_lifecycle".to_string(),
            ClaudeOutput::AuthStatus(_) => "auth_status".to_string(),
            ClaudeOutput::ToolUseSummary(_) => "tool_use_summary".to_string(),
            ClaudeOutput::PromptSuggestion(_) => "prompt_suggestion".to_string(),
            ClaudeOutput::ConversationReset(_) => "conversation_reset".to_string(),
            ClaudeOutput::Progress(_) => "progress".to_string(),
            ClaudeOutput::QueueOperation(_) => "queue-operation".to_string(),
            ClaudeOutput::PrLink(_) => "pr-link".to_string(),
            ClaudeOutput::FileHistorySnapshot(_) => "file-history-snapshot".to_string(),
            ClaudeOutput::Summary(_) => "summary".to_string(),
            ClaudeOutput::Mode(_) => "mode".to_string(),
            ClaudeOutput::PermissionMode(_) => "permission-mode".to_string(),
            ClaudeOutput::Attachment(_) => "attachment".to_string(),
            ClaudeOutput::AiTitle(_) => "ai-title".to_string(),
            ClaudeOutput::LastPrompt(_) => "last-prompt".to_string(),
            ClaudeOutput::Started(_) => "started".to_string(),
        }
    }

    /// Check if this is a control request (tool permission request)
    pub fn is_control_request(&self) -> bool {
        matches!(self, ClaudeOutput::ControlRequest(_))
    }

    /// Check if this is a control response
    pub fn is_control_response(&self) -> bool {
        matches!(self, ClaudeOutput::ControlResponse(_))
    }

    /// Check if this is an Anthropic API error
    pub fn is_api_error(&self) -> bool {
        matches!(self, ClaudeOutput::Error(_))
    }

    /// Get the control request if this is one
    pub fn as_control_request(&self) -> Option<&ControlRequest> {
        match self {
            ClaudeOutput::ControlRequest(req) => Some(req),
            _ => None,
        }
    }

    /// Check if this is a control cancel request
    pub fn is_control_cancel_request(&self) -> bool {
        matches!(self, ClaudeOutput::ControlCancelRequest(_))
    }

    /// Get the control cancel request if this is one
    pub fn as_control_cancel_request(&self) -> Option<&ControlCancelRequest> {
        match self {
            ClaudeOutput::ControlCancelRequest(req) => Some(req),
            _ => None,
        }
    }

    /// Get the Anthropic error if this is one
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    ///
    /// if let Some(err) = output.as_anthropic_error() {
    ///     if err.is_overloaded() {
    ///         println!("API is overloaded, retrying...");
    ///     }
    /// }
    /// ```
    pub fn as_anthropic_error(&self) -> Option<&AnthropicError> {
        match self {
            ClaudeOutput::Error(err) => Some(err),
            _ => None,
        }
    }

    /// Check if this is a rate limit event
    pub fn is_rate_limit_event(&self) -> bool {
        matches!(self, ClaudeOutput::RateLimitEvent(_))
    }

    /// Get the rate limit event if this is one
    pub fn as_rate_limit_event(&self) -> Option<&RateLimitEvent> {
        match self {
            ClaudeOutput::RateLimitEvent(evt) => Some(evt),
            _ => None,
        }
    }

    /// Check if this is a result with error
    pub fn is_error(&self) -> bool {
        matches!(self, ClaudeOutput::Result(r) if r.is_error)
    }

    /// Check if this is an assistant message
    pub fn is_assistant_message(&self) -> bool {
        matches!(self, ClaudeOutput::Assistant(_))
    }

    /// Check if this is a system message
    pub fn is_system_message(&self) -> bool {
        matches!(self, ClaudeOutput::System(_))
    }

    /// Check if this is a system init message
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"system","subtype":"init","session_id":"abc"}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    /// assert!(output.is_system_init());
    /// ```
    pub fn is_system_init(&self) -> bool {
        matches!(self, ClaudeOutput::System(sys) if sys.is_init())
    }

    /// Get the session ID from any message type that has one.
    ///
    /// Returns the session ID from System, Assistant, or Result messages.
    /// Returns `None` for User, ControlRequest, and ControlResponse messages.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"result","subtype":"success","is_error":false,
    ///     "duration_ms":100,"duration_api_ms":200,"num_turns":1,
    ///     "session_id":"my-session","total_cost_usd":0.01}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    /// assert_eq!(output.session_id(), Some("my-session"));
    /// ```
    pub fn session_id(&self) -> Option<&str> {
        match self {
            ClaudeOutput::System(sys) => sys
                .data
                .get("session_id")
                .or_else(|| sys.data.get("sessionId"))
                .and_then(|v| v.as_str()),
            ClaudeOutput::Assistant(ass) => Some(&ass.session_id),
            ClaudeOutput::Result(res) => Some(&res.session_id),
            ClaudeOutput::TranscriptResult(msg) => msg
                .data
                .get("session_id")
                .or_else(|| msg.data.get("sessionId"))
                .and_then(|v| v.as_str()),
            ClaudeOutput::User(_) => None,
            ClaudeOutput::ControlRequest(_) => None,
            ClaudeOutput::ControlResponse(_) => None,
            ClaudeOutput::ControlCancelRequest(msg) => msg.session_id.as_deref(),
            ClaudeOutput::Error(_) => None,
            ClaudeOutput::RateLimitEvent(evt) => Some(&evt.session_id),
            ClaudeOutput::StreamEvent(msg) => Some(&msg.session_id),
            ClaudeOutput::ToolProgress(msg) => Some(&msg.session_id),
            ClaudeOutput::CommandLifecycle(msg) => Some(&msg.session_id),
            ClaudeOutput::AuthStatus(msg) => Some(&msg.session_id),
            ClaudeOutput::ToolUseSummary(msg) => Some(&msg.session_id),
            ClaudeOutput::PromptSuggestion(msg) => Some(&msg.session_id),
            ClaudeOutput::ConversationReset(msg) => Some(&msg.session_id),
            ClaudeOutput::Progress(msg)
            | ClaudeOutput::QueueOperation(msg)
            | ClaudeOutput::PrLink(msg)
            | ClaudeOutput::FileHistorySnapshot(msg)
            | ClaudeOutput::Summary(msg)
            | ClaudeOutput::Mode(msg)
            | ClaudeOutput::PermissionMode(msg)
            | ClaudeOutput::Attachment(msg)
            | ClaudeOutput::AiTitle(msg)
            | ClaudeOutput::LastPrompt(msg)
            | ClaudeOutput::Started(msg) => msg
                .data
                .get("session_id")
                .or_else(|| msg.data.get("sessionId"))
                .and_then(|v| v.as_str()),
        }
    }

    /// Get a specific tool use by name from an assistant message.
    ///
    /// Returns the first `ToolUseBlock` with the given name, or `None` if this
    /// is not an assistant message or doesn't contain the specified tool.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"assistant","message":{"id":"msg_1","role":"assistant",
    ///     "model":"claude-3","content":[{"type":"tool_use","id":"tu_1",
    ///     "name":"Bash","input":{"command":"ls"}}]},"session_id":"abc"}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    ///
    /// if let Some(bash) = output.as_tool_use("Bash") {
    ///     assert_eq!(bash.name, "Bash");
    /// }
    /// ```
    pub fn as_tool_use(&self, tool_name: &str) -> Option<&ToolUseBlock> {
        match self {
            ClaudeOutput::Assistant(ass) => {
                ass.message.content.iter().find_map(|block| match block {
                    ContentBlock::ToolUse(tu) if tu.name == tool_name => Some(tu),
                    _ => None,
                })
            }
            _ => None,
        }
    }

    /// Get all tool uses from an assistant message.
    ///
    /// Returns an iterator over all `ToolUseBlock`s in the message, or an empty
    /// iterator if this is not an assistant message.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"assistant","message":{"id":"msg_1","role":"assistant",
    ///     "model":"claude-3","content":[
    ///         {"type":"tool_use","id":"tu_1","name":"Read","input":{"file_path":"/tmp/a"}},
    ///         {"type":"tool_use","id":"tu_2","name":"Write","input":{"file_path":"/tmp/b","content":"x"}}
    ///     ]},"session_id":"abc"}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    ///
    /// let tools: Vec<_> = output.tool_uses().collect();
    /// assert_eq!(tools.len(), 2);
    /// ```
    pub fn tool_uses(&self) -> impl Iterator<Item = &ToolUseBlock> {
        let content = match self {
            ClaudeOutput::Assistant(ass) => Some(&ass.message.content),
            _ => None,
        };

        content
            .into_iter()
            .flat_map(|c| c.iter())
            .filter_map(|block| match block {
                ContentBlock::ToolUse(tu) => Some(tu),
                _ => None,
            })
    }

    /// Get text content from an assistant message.
    ///
    /// Returns the concatenated text from all text blocks in the message,
    /// or `None` if this is not an assistant message or has no text content.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"assistant","message":{"id":"msg_1","role":"assistant",
    ///     "model":"claude-3","content":[{"type":"text","text":"Hello, world!"}]},
    ///     "session_id":"abc"}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    /// assert_eq!(output.text_content(), Some("Hello, world!".to_string()));
    /// ```
    pub fn text_content(&self) -> Option<String> {
        match self {
            ClaudeOutput::Assistant(ass) => {
                let texts: Vec<&str> = ass
                    .message
                    .content
                    .iter()
                    .filter_map(|block| match block {
                        ContentBlock::Text(t) => Some(t.text.as_str()),
                        _ => None,
                    })
                    .collect();

                if texts.is_empty() {
                    None
                } else {
                    Some(texts.join(""))
                }
            }
            _ => None,
        }
    }

    /// Get the assistant message if this is one.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"assistant","message":{"id":"msg_1","role":"assistant",
    ///     "model":"claude-3","content":[]},"session_id":"abc"}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    ///
    /// if let Some(assistant) = output.as_assistant() {
    ///     assert_eq!(assistant.message.model, "claude-3");
    /// }
    /// ```
    pub fn as_assistant(&self) -> Option<&AssistantMessage> {
        match self {
            ClaudeOutput::Assistant(ass) => Some(ass),
            _ => None,
        }
    }

    /// Get the result message if this is one.
    ///
    /// # Example
    /// ```
    /// use claude_codes::ClaudeOutput;
    ///
    /// let json = r#"{"type":"result","subtype":"success","is_error":false,
    ///     "duration_ms":100,"duration_api_ms":200,"num_turns":1,
    ///     "session_id":"abc","total_cost_usd":0.01}"#;
    /// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
    ///
    /// if let Some(result) = output.as_result() {
    ///     assert!(!result.is_error);
    /// }
    /// ```
    pub fn as_result(&self) -> Option<&ResultMessage> {
        match self {
            ClaudeOutput::Result(res) => Some(res),
            _ => None,
        }
    }

    /// Get the system message if this is one.
    pub fn as_system(&self) -> Option<&SystemMessage> {
        match self {
            ClaudeOutput::System(sys) => Some(sys),
            _ => None,
        }
    }

    /// Parse a JSON string, handling potential ANSI escape codes and other prefixes
    /// This method will:
    /// 1. First try to parse as-is
    /// 2. If that fails, trim until it finds a '{' and try again
    pub fn parse_json_tolerant(s: &str) -> Result<ClaudeOutput, ParseError> {
        // First try to parse as-is
        match Self::parse_json(s) {
            Ok(output) => Ok(output),
            Err(first_error) => {
                // If that fails, look for the first '{' character
                if let Some(json_start) = s.find('{') {
                    let trimmed = &s[json_start..];
                    match Self::parse_json(trimmed) {
                        Ok(output) => Ok(output),
                        Err(_) => {
                            // Return the original error if both attempts fail
                            Err(first_error)
                        }
                    }
                } else {
                    Err(first_error)
                }
            }
        }
    }

    /// Parse a JSON string, returning ParseError with raw JSON if it doesn't match our types
    pub fn parse_json(s: &str) -> Result<ClaudeOutput, ParseError> {
        // First try to parse as a Value
        let value: Value = serde_json::from_str(s).map_err(|e| ParseError {
            raw_line: s.to_string(),
            raw_json: None,
            error_message: format!("Invalid JSON: {}", e),
        })?;

        // Then try to parse that Value as ClaudeOutput
        serde_json::from_value::<ClaudeOutput>(value.clone()).map_err(|e| ParseError {
            raw_line: s.to_string(),
            raw_json: Some(value),
            error_message: e.to_string(),
        })
    }
}

impl<'de> Deserialize<'de> for ClaudeOutput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        let message_type = value
            .get("type")
            .and_then(|v| v.as_str())
            .ok_or_else(|| serde::de::Error::missing_field("type"))?;
        let mut payload = value.clone();
        if let Some(obj) = payload.as_object_mut() {
            obj.remove("type");
        }

        fn parse<T, E>(value: Value) -> Result<T, E>
        where
            T: serde::de::DeserializeOwned,
            E: serde::de::Error,
        {
            serde_json::from_value(value).map_err(E::custom)
        }

        match message_type {
            "system" => parse(payload).map(Self::System),
            "user" => parse(payload).map(Self::User),
            "assistant" => parse(payload).map(Self::Assistant),
            "result" if value.get("subtype").is_some() => parse(payload).map(Self::Result),
            "result" => parse(payload).map(Self::TranscriptResult),
            "control_request" => parse(payload).map(Self::ControlRequest),
            "control_response" => parse(payload).map(Self::ControlResponse),
            "control_cancel_request" => parse(payload).map(Self::ControlCancelRequest),
            "error" => parse(payload).map(Self::Error),
            "rate_limit_event" => parse(payload).map(Self::RateLimitEvent),
            "stream_event" => parse(payload).map(Self::StreamEvent),
            "tool_progress" => parse(payload).map(Self::ToolProgress),
            "command_lifecycle" => parse(payload).map(Self::CommandLifecycle),
            "auth_status" => parse(payload).map(Self::AuthStatus),
            "tool_use_summary" => parse(payload).map(Self::ToolUseSummary),
            "prompt_suggestion" => parse(payload).map(Self::PromptSuggestion),
            "conversation_reset" => parse(payload).map(Self::ConversationReset),
            "progress" => parse(payload).map(Self::Progress),
            "queue-operation" => parse(payload).map(Self::QueueOperation),
            "pr-link" => parse(payload).map(Self::PrLink),
            "file-history-snapshot" => parse(payload).map(Self::FileHistorySnapshot),
            "summary" => parse(payload).map(Self::Summary),
            "mode" => parse(payload).map(Self::Mode),
            "permission-mode" => parse(payload).map(Self::PermissionMode),
            "attachment" => parse(payload).map(Self::Attachment),
            "ai-title" => parse(payload).map(Self::AiTitle),
            "last-prompt" => parse(payload).map(Self::LastPrompt),
            "started" => parse(payload).map(Self::Started),
            other => Err(serde::de::Error::unknown_variant(
                other,
                &[
                    "system",
                    "user",
                    "assistant",
                    "result",
                    "control_request",
                    "control_response",
                    "control_cancel_request",
                    "error",
                    "rate_limit_event",
                    "stream_event",
                    "tool_progress",
                    "command_lifecycle",
                    "auth_status",
                    "tool_use_summary",
                    "prompt_suggestion",
                    "conversation_reset",
                    "progress",
                    "queue-operation",
                    "pr-link",
                    "file-history-snapshot",
                    "summary",
                    "mode",
                    "permission-mode",
                    "attachment",
                    "ai-title",
                    "last-prompt",
                    "started",
                ],
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_deserialize_control_cancel_request() {
        let json = r#"{"request_id":"00aea85d-70f9-4cc4-becc-b0f05f5037f3","type":"control_cancel_request"}"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert!(output.is_control_cancel_request());
        assert_eq!(output.message_type(), "control_cancel_request");
        assert_eq!(output.session_id(), None);
        let cancel = output.as_control_cancel_request().unwrap();
        assert_eq!(cancel.request_id, "00aea85d-70f9-4cc4-becc-b0f05f5037f3");

        let round_trip: Value = serde_json::to_value(&output).unwrap();
        assert_eq!(round_trip, serde_json::from_str::<Value>(json).unwrap());

        let bridged = r#"{"type":"control_cancel_request","request_id":"r1","session_id":"s1"}"#;
        let output: ClaudeOutput = serde_json::from_str(bridged).unwrap();
        assert_eq!(output.session_id(), Some("s1"));
    }

    #[test]
    fn test_deserialize_assistant_message() {
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_123",
                "role": "assistant",
                "model": "claude-3-sonnet",
                "content": [{"type": "text", "text": "Hello! How can I help you?"}]
            },
            "session_id": "123"
        }"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert!(output.is_assistant_message());
    }

    #[test]
    fn test_deserialize_new_top_level_message_types() {
        let cases = [
            (
                r#"{"type":"stream_event","event":{"type":"content_block_delta"},"parent_tool_use_id":null,"uuid":"u1","session_id":"s1","ttft_ms":12}"#,
                "stream_event",
            ),
            (
                r#"{"type":"tool_progress","tool_use_id":"toolu_1","tool_name":"Bash","parent_tool_use_id":null,"elapsed_time_seconds":1.25,"task_id":"task-1","uuid":"u2","session_id":"s2"}"#,
                "tool_progress",
            ),
            (
                r#"{"type":"auth_status","isAuthenticating":true,"output":["login"],"uuid":"u3","session_id":"s3"}"#,
                "auth_status",
            ),
            (
                r#"{"type":"tool_use_summary","summary":"read files","preceding_tool_use_ids":["toolu_1"],"uuid":"u4","session_id":"s4","timestamp":"2026-07-09T17:46:33Z"}"#,
                "tool_use_summary",
            ),
            (
                r#"{"type":"prompt_suggestion","suggestion":"Run tests","uuid":"u5","session_id":"s5"}"#,
                "prompt_suggestion",
            ),
            (
                r#"{"type":"conversation_reset","new_conversation_id":"new-session","uuid":"u6","session_id":"s6"}"#,
                "conversation_reset",
            ),
            (
                r#"{"type":"command_lifecycle","command_uuid":"cmd-1","state":"queued","uuid":"u7","session_id":"s7"}"#,
                "command_lifecycle",
            ),
        ];

        for (json, message_type) in cases {
            let output: ClaudeOutput = serde_json::from_str(json).unwrap();
            assert_eq!(output.message_type(), message_type);
            assert!(output.session_id().is_some());
        }
    }

    #[test]
    fn test_command_lifecycle_states_roundtrip() {
        for state in ["queued", "started", "completed", "cancelled", "discarded"] {
            let json = format!(
                r#"{{"type":"command_lifecycle","command_uuid":"cmd-1","state":"{}","uuid":"u1","session_id":"s1"}}"#,
                state
            );
            let output: ClaudeOutput = serde_json::from_str(&json).unwrap();
            let ClaudeOutput::CommandLifecycle(msg) = &output else {
                panic!("expected CommandLifecycle");
            };
            assert_eq!(msg.state.as_str(), state);
            assert!(!matches!(msg.state, CommandLifecycleState::Unknown(_)));
            assert_eq!(serde_json::to_string(&output).unwrap(), json);
        }

        // Unknown states survive decode and round-trip verbatim.
        let json = r#"{"type":"command_lifecycle","command_uuid":"cmd-2","state":"parked","uuid":"u2","session_id":"s2"}"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let ClaudeOutput::CommandLifecycle(msg) = &output else {
            panic!("expected CommandLifecycle");
        };
        assert_eq!(
            msg.state,
            CommandLifecycleState::Unknown("parked".to_string())
        );
        assert_eq!(serde_json::to_string(&output).unwrap(), json);
    }

    #[test]
    fn test_tool_progress_heartbeat_and_subagent_retry() {
        let json = r#"{"type":"tool_progress","tool_use_id":"toolu_1","tool_name":"Task","parent_tool_use_id":null,"elapsed_time_seconds":30,"uuid":"u1","session_id":"s1","heartbeat":true,"subagent_type":"Explore","subagent_retry":{"agent_id":"agent-1","attempt":2,"max_retries":5,"retry_delay_ms":4000,"error_status":529,"error_category":"overloaded"}}"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let ClaudeOutput::ToolProgress(msg) = &output else {
            panic!("expected ToolProgress");
        };
        assert_eq!(msg.heartbeat, Some(true));
        assert_eq!(msg.subagent_type.as_deref(), Some("Explore"));
        let retry = msg.subagent_retry.as_ref().unwrap();
        assert_eq!(retry.attempt, 2);
        assert_eq!(retry.error_status, Some(529));
        assert_eq!(retry.error_category, "overloaded");

        // Null error_status parses too.
        let json = r#"{"type":"tool_progress","tool_use_id":"toolu_2","tool_name":"Task","parent_tool_use_id":null,"elapsed_time_seconds":1,"uuid":"u2","session_id":"s2","subagent_retry":{"agent_id":"agent-2","attempt":1,"max_retries":3,"retry_delay_ms":500,"error_status":null,"error_category":"network"}}"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let ClaudeOutput::ToolProgress(msg) = &output else {
            panic!("expected ToolProgress");
        };
        assert_eq!(msg.subagent_retry.as_ref().unwrap().error_status, None);
    }

    #[test]
    fn test_deserialize_transcript_only_message_types() {
        let cases = [
            (
                r#"{"type":"progress","sessionId":"s1","content":"delta"}"#,
                "progress",
                Some("s1"),
            ),
            (
                r#"{"type":"queue-operation","sessionId":"s2","operation":"push"}"#,
                "queue-operation",
                Some("s2"),
            ),
            (
                r#"{"type":"pr-link","sessionId":"s3","url":"https://example.invalid/pr"}"#,
                "pr-link",
                Some("s3"),
            ),
            (
                r#"{"type":"file-history-snapshot","sessionId":"s4","files":[]}"#,
                "file-history-snapshot",
                Some("s4"),
            ),
            (r#"{"type":"summary","summary":"Done"}"#, "summary", None),
            (
                r#"{"type":"mode","mode":"normal","sessionId":"s5"}"#,
                "mode",
                Some("s5"),
            ),
            (
                r#"{"type":"permission-mode","permissionMode":"default","sessionId":"s6"}"#,
                "permission-mode",
                Some("s6"),
            ),
            (
                r#"{"type":"attachment","attachment":{"type":"task_reminder"},"sessionId":"s7"}"#,
                "attachment",
                Some("s7"),
            ),
            (
                r#"{"type":"ai-title","aiTitle":"Title","sessionId":"s8"}"#,
                "ai-title",
                Some("s8"),
            ),
            (
                r#"{"type":"last-prompt","lastPrompt":"prompt","sessionId":"s9"}"#,
                "last-prompt",
                Some("s9"),
            ),
            (
                r#"{"type":"started","sessionId":"s10"}"#,
                "started",
                Some("s10"),
            ),
            (
                r#"{"type":"result","key":"k","agentId":"a","result":{"ok":true}}"#,
                "result",
                None,
            ),
        ];

        for (json, message_type, session_id) in cases {
            let output: ClaudeOutput = serde_json::from_str(json).unwrap();
            assert_eq!(output.message_type(), message_type);
            assert_eq!(output.session_id(), session_id);
        }
    }

    #[test]
    fn test_transcript_assistant_accepts_camel_case_session_id() {
        let json = r#"{
            "type": "assistant",
            "sessionId": "camel-session",
            "message": {
                "id": "msg_123",
                "role": "assistant",
                "model": "claude-3-sonnet",
                "content": [{"type": "text", "text": "Hello"}]
            }
        }"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.session_id(), Some("camel-session"));
    }

    #[test]
    fn test_is_system_init() {
        let init_json = r#"{
            "type": "system",
            "subtype": "init",
            "session_id": "test-session"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(init_json).unwrap();
        assert!(output.is_system_init());

        let status_json = r#"{
            "type": "system",
            "subtype": "status",
            "session_id": "test-session"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(status_json).unwrap();
        assert!(!output.is_system_init());
    }

    #[test]
    fn test_session_id() {
        // Result message
        let result_json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 1,
            "session_id": "result-session",
            "total_cost_usd": 0.01
        }"#;
        let output: ClaudeOutput = serde_json::from_str(result_json).unwrap();
        assert_eq!(output.session_id(), Some("result-session"));

        // Assistant message
        let assistant_json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": []
            },
            "session_id": "assistant-session"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(assistant_json).unwrap();
        assert_eq!(output.session_id(), Some("assistant-session"));

        // System message
        let system_json = r#"{
            "type": "system",
            "subtype": "init",
            "session_id": "system-session"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(system_json).unwrap();
        assert_eq!(output.session_id(), Some("system-session"));
    }

    #[test]
    fn test_as_tool_use() {
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": [
                    {"type": "text", "text": "Let me run that command."},
                    {"type": "tool_use", "id": "tu_1", "name": "Bash", "input": {"command": "ls -la"}},
                    {"type": "tool_use", "id": "tu_2", "name": "Read", "input": {"file_path": "/tmp/test"}}
                ]
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();

        // Find Bash tool
        let bash = output.as_tool_use("Bash");
        assert!(bash.is_some());
        assert_eq!(bash.unwrap().id, "tu_1");

        // Find Read tool
        let read = output.as_tool_use("Read");
        assert!(read.is_some());
        assert_eq!(read.unwrap().id, "tu_2");

        // Non-existent tool
        assert!(output.as_tool_use("Write").is_none());

        // Not an assistant message
        let result_json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 1,
            "session_id": "abc",
            "total_cost_usd": 0.01
        }"#;
        let result: ClaudeOutput = serde_json::from_str(result_json).unwrap();
        assert!(result.as_tool_use("Bash").is_none());
    }

    #[test]
    fn test_tool_uses() {
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": [
                    {"type": "text", "text": "Running commands..."},
                    {"type": "tool_use", "id": "tu_1", "name": "Bash", "input": {"command": "ls"}},
                    {"type": "tool_use", "id": "tu_2", "name": "Read", "input": {"file_path": "/tmp/a"}},
                    {"type": "tool_use", "id": "tu_3", "name": "Write", "input": {"file_path": "/tmp/b", "content": "x"}}
                ]
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();

        let tools: Vec<_> = output.tool_uses().collect();
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[0].name, "Bash");
        assert_eq!(tools[1].name, "Read");
        assert_eq!(tools[2].name, "Write");
    }

    #[test]
    fn test_text_content() {
        // Single text block
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": [{"type": "text", "text": "Hello, world!"}]
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.text_content(), Some("Hello, world!".to_string()));

        // Multiple text blocks
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": [
                    {"type": "text", "text": "Hello, "},
                    {"type": "tool_use", "id": "tu_1", "name": "Bash", "input": {}},
                    {"type": "text", "text": "world!"}
                ]
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.text_content(), Some("Hello, world!".to_string()));

        // No text blocks
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": [{"type": "tool_use", "id": "tu_1", "name": "Bash", "input": {}}]
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.text_content(), None);

        // Not an assistant message
        let json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 1,
            "session_id": "abc",
            "total_cost_usd": 0.01
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert_eq!(output.text_content(), None);
    }

    #[test]
    fn test_as_assistant() {
        let json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-sonnet-4",
                "content": []
            },
            "session_id": "abc"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();

        let assistant = output.as_assistant();
        assert!(assistant.is_some());
        assert_eq!(assistant.unwrap().message.model, "claude-sonnet-4");

        // Not an assistant
        let result_json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 1,
            "session_id": "abc",
            "total_cost_usd": 0.01
        }"#;
        let result: ClaudeOutput = serde_json::from_str(result_json).unwrap();
        assert!(result.as_assistant().is_none());
    }

    #[test]
    fn test_as_result() {
        let json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 5,
            "session_id": "abc",
            "total_cost_usd": 0.05
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();

        let result = output.as_result();
        assert!(result.is_some());
        assert_eq!(result.unwrap().num_turns, 5);
        assert_eq!(result.unwrap().total_cost_usd, 0.05);

        // Not a result
        let assistant_json = r#"{
            "type": "assistant",
            "message": {
                "id": "msg_1",
                "role": "assistant",
                "model": "claude-3",
                "content": []
            },
            "session_id": "abc"
        }"#;
        let assistant: ClaudeOutput = serde_json::from_str(assistant_json).unwrap();
        assert!(assistant.as_result().is_none());
    }

    #[test]
    fn test_as_system() {
        let json = r#"{
            "type": "system",
            "subtype": "init",
            "session_id": "abc",
            "model": "claude-3"
        }"#;
        let output: ClaudeOutput = serde_json::from_str(json).unwrap();

        let system = output.as_system();
        assert!(system.is_some());
        assert!(system.unwrap().is_init());

        // Not a system message
        let result_json = r#"{
            "type": "result",
            "subtype": "success",
            "is_error": false,
            "duration_ms": 100,
            "duration_api_ms": 200,
            "num_turns": 1,
            "session_id": "abc",
            "total_cost_usd": 0.01
        }"#;
        let result: ClaudeOutput = serde_json::from_str(result_json).unwrap();
        assert!(result.as_system().is_none());
    }
}
