//! A tightly typed Rust interface for the Claude Code JSON protocol
//!
//! This crate provides type-safe bindings for interacting with the Claude CLI
//! through its JSON Lines protocol. It handles the complexity of message serialization,
//! deserialization, and streaming communication with Claude.
//!
//! # Quick Start
//!
//! Add this crate to your project:
//! ```bash
//! cargo add claude-codes
//! ```
//!
//! ## Using the Async Client (Recommended)
//!
//! ```ignore
//! use claude_codes::AsyncClient;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create a client with automatic version checking
//!     let mut client = AsyncClient::with_defaults().await?;
//!
//!     // Send a query and stream responses
//!     let mut stream = client.query_stream("What is 2 + 2?").await?;
//!
//!     while let Some(response) = stream.next().await {
//!         match response {
//!             Ok(output) => {
//!                 println!("Received: {}", output.message_type());
//!                 // Handle different message types
//!             }
//!             Err(e) => eprintln!("Error: {}", e),
//!         }
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Using the Sync Client
//!
//! ```ignore
//! use claude_codes::{SyncClient, ClaudeInput};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create a synchronous client
//!     let mut client = SyncClient::with_defaults()?;
//!
//!     // Build a structured input message
//!     let input = ClaudeInput::user_message("What is 2 + 2?", uuid::Uuid::new_v4());
//!
//!     // Send and collect all responses
//!     let responses = client.query(input)?;
//!
//!     for response in responses {
//!         println!("Received: {}", response.message_type());
//!     }
//!
//!     Ok(())
//! }
//! ```
//!
//! # Architecture
//!
//! The crate is organized into several key modules:
//!
//! - [`client`] - High-level async and sync clients for easy interaction
//! - [`protocol`] - Core JSON Lines protocol implementation
//! - [`io`] - Top-level message types (`ClaudeInput`, `ClaudeOutput`)
//! - [`messages`] - Detailed message structures for requests and responses
//! - [`cli`] - Builder for configuring Claude CLI invocation
//! - [`error`] - Error types and result aliases
//! - [`version`] - Version compatibility checking
//!
//! # Version Compatibility
//!
//! ⚠️ **Important**: The Claude CLI protocol is unstable and evolving. This crate
//! automatically checks your Claude CLI version and warns if it's newer than tested.
//!
//! Current tested version: **2.1.358**
//!
//! Report compatibility issues at: <https://github.com/meawoppl/rust-claude-codes/pulls>
//!
//! # Message Types
//!
//! The protocol uses several message types:
//!
//! - **System** - Initialization and metadata messages
//! - **User** - Input messages from the user
//! - **Assistant** - Claude's responses
//! - **Result** - Session completion with timing and cost info
//!
//! # Examples
//!
//! See the `examples/` directory for complete working examples:
//! - `async_client.rs` - Simple async client usage
//! - `sync_client.rs` - Synchronous client usage
//! - `basic_repl.rs` - Interactive REPL implementation

// Core modules always available
pub mod error;
pub mod io;
pub mod messages;
pub mod models;
pub mod protocol;
pub mod tool_inputs;
pub mod types;

// On-disk transcript locations (the CLI's unpublished path-encoding rule)
pub mod transcript;

// Login support tooling (PTY-driven `claude auth login` / `setup-token`)
#[cfg(feature = "auth")]
pub mod auth;

// Client modules
#[cfg(feature = "async-client")]
pub mod client_async;
#[cfg(feature = "async-client")]
pub mod client_raw_async;
#[cfg(feature = "sync-client")]
pub mod client_sync;

// Client-related modules
#[cfg(any(feature = "sync-client", feature = "async-client"))]
pub mod cli;
#[cfg(any(feature = "sync-client", feature = "async-client"))]
pub mod version;

#[cfg(any(feature = "sync-client", feature = "async-client"))]
mod process;

// Core exports always available
pub use error::{Error, Result};
pub use io::{
    AnthropicError, AnthropicErrorDetails, ApiErrorType, AssistantMessageContent, ClaudeInput,
    ClaudeOutput, ParseError, TranscriptMessage,
};
pub use messages::*;
pub use models::{ClaudeModel, EffortLevel};
pub use protocol::{MessageEnvelope, Protocol};
pub use types::*;

// Content block types for message parsing
pub use io::{
    CodeExecutionToolResultBlock, ContainerUploadBlock, ContentBlock, FallbackBlock, FallbackModel,
    ImageBlock, ImageSource, ImageSourceType, McpToolResultBlock, McpToolUseBlock, MediaType,
    ServerToolUseBlock, TextBlock, ThinkingBlock, ToolResultBlock, ToolResultContent,
    WebSearchToolResultBlock,
};

// Control protocol types for tool permission handling
pub use io::{
    ApplyFlagSettingsRequest, AskUserQuestionResponseError, AutoModeUnchecked,
    ControlCancelRequest, ControlRequest, ControlRequestMessage, ControlRequestPayload,
    ControlResponse, ControlResponseMessage, ControlResponsePayload, GetUsageResponse,
    HookCallbackRequest, InitializeRequest, McpMessageRequest, ModelScopedRateLimit, Permission,
    PermissionBehavior, PermissionDenial, PermissionDestination, PermissionModeName,
    PermissionResult, PermissionRule, PermissionSuggestion, PermissionType, ToolCaller,
    ToolPermissionRequest, ToolUseBlock, UsageBehavior, UsageBehaviors, UsageModelUsage,
    UsageRateLimitWindow, UsageRateLimits, UsageSession,
};

// System message and assistant message types
pub use io::{
    AgentNote, AgentNoteKind, AgentNoteTarget, ApiErrorBodyKind, ApiErrorCut, ApiErrorHoldWording,
    ApiErrorMedia, ApiErrorMediaReason, ApiErrorParams, ApiErrorProvider, ApiErrorRefusal,
    ApiErrorRemedy, ApiKeySource, ApiRetryMessage, ApiRetryNoResponse, ApiRetryUsageLimit,
    ArtifactReadVersion, AssistantErrorKind, AutoModeCheckBlock, AutoModeRule, AutoModeRuleList,
    BackgroundTaskInfo, BackgroundTasksChangedMessage, BatchToolUse, ClientThinking,
    CloudSessionDeltaMessage, CodeChangePublishedMessage, CommandInfo, CommandsChangedMessage,
    CompactBoundaryMessage, CompactMetadata, CompactionTrigger, ConnectorFilesSaved, ContextAgent,
    ContextCategory, ContextMcpTool, ContextMemoryFile, ContextOverLimit, ContextSkill,
    ContextUsage, ControlRequestProgressMessage, CyberVerificationStatus, DevIntentKind,
    DevIntentMessage, DevIntentTrigger, ElicitationCompleteMessage, FailedPersistedFile,
    FeedbackDraftQueuedMessage, FileAttachmentsMissingMessage, FileRefusal, FileRefusalReason,
    FilesPersistedMessage, HandbackReport, HeldPeerMessagePreview, HookNoVerdict,
    HookProgressMessage, HookResponseMessage, HookStartedMessage, HostDroppedEnv,
    InformationalMessage, InheritedAsksSettledMessage, InitMessage, InitPermissionMode,
    InstructionSizeWarningMessage, KnownSystemEvent, LateAllowNotRunMessage, LateAllowNotRunReason,
    LocalCommandForm, LocalCommandOutcome, LocalCommandOutcomeKind, LocalCommandOutputMessage,
    LocalCommandRun, LostSessionWrite, McpConfigScope, McpMeta, McpServerConfigRef, McpServerError,
    McpTaskTimes, MemoryPaths, MemoryRecallItem, MemoryRecallMessage, MessageOrigin, MessageRole,
    MirrorErrorKey, MirrorErrorMessage, MissingFileAttachment, ModelRefusalFallbackMessage,
    ModelRefusalNoFallbackMessage, ModelRestriction, NotificationMessage, OutputStyle,
    PeerAlwaysScope, PeerMessageDropReason, PeerMessageHoldCause, PeerMessageHoldMessage,
    PeerMessageHoldOutcome, PeerMessageHoldState, PeerMessageLane, PeerSessionClass,
    PerTurnEffortChangedMessage, PermissionCheckStatus, PermissionCheckStatusMessage,
    PermissionDecisionOutcome, PermissionDecisionReasonType, PermissionDeniedMessage,
    PermissionDeniedReasonCode, PersistedFile, PlanFileLocation, PluginApproval, PluginDiagnostic,
    PluginInfo, PluginInstallMessage, PluginManagedLock, PluginPrompt, PreservedMessages,
    PreservedSegment, PromptSubmitOutcome, PromptSubmitOutcomeKind, RefusalFallbackScope,
    RemedyBlocker, RemedyCheckFailure, RemedyFeature, RemedyFeatureCause, RemedyLoginProvider,
    RemedyPolicyKind, RemedyRemovalRisk, RemedySignIn, SandboxEnabled, SavedConnectorFile,
    ServedRefusalNotice, SessionTitleChangedMessage, SessionWriteErrorCode,
    SessionWritesLostMessage, ShellCwdMessage, ShellLineEnd, StatusMessage, StatusMessageStatus,
    StopReason, SubagentApiFailure, SubagentFileChangesMessage, SubagentTurnLimit,
    SummarizeMetadata, SystemMessage, SystemSubtype, TaskEndReason, TaskHandback, TaskListStatus,
    TaskListStatusesMessage, TaskNotificationMessage, TaskPatch, TaskProgressMessage,
    TaskReviewWarning, TaskReviewWarningKind, TaskStartedMessage, TaskStatus, TaskType,
    TaskUpdatedMessage, TaskUsage, ThinkingTokensMessage, ToolCallEnded, ToolMcpServer,
    ToolPermissionDecision, ToolRefusedBy, ToolResultMeta, ToolResultPart, ToolResultPartKind,
    ToolResultRemedy, ToolResultRemedyKind, ToolUseLabel, ToolUseMeta, TurnHandoffAvailableMessage,
    TurnPreemptedMessage, UiFocusMessage, UiInvalidateMessage, UiInvalidatedInstance, UiLogMessage,
    UiNotifyCancelMessage, UiNotifyMessage, UiPane, UiPanesMessage, UiPlacedMessage, UiPlacedRow,
    UiScrollMessage, UiSiteComponent, UiStatusMessage, UiToastMessage, UsageReport,
    UsageReportExtraUsage, UsageReportLimit, UsageReportRateLimits, UsageReportScope,
    UsageReportScopeLabel, VcsMutationKind, VcsStateChangedMessage, ViewMode, WakeupPrompt,
    WorkerShuttingDownMessage,
};

// Additional top-level output message wrappers
pub use io::{
    AbandonedBlocks, AuthErrorSource, AuthStatusMessage, CommandLifecycleMessage,
    CommandLifecycleState, CommandWakeupSource, ConversationResetMessage, ConversationResetTrigger,
    PromptSuggestionMessage, StreamEventMessage, SubagentRetry, ToolProgressMessage,
    ToolUseSummaryMessage,
};

// Wire-fidelity audit for verifying frames are fully typed
pub use io::{assert_fully_wrapped, audit_frame, FrameAudit};

// Rate limit types
pub use io::{
    AdminRequestOffer, AdminRequestOfferState, FastWeeklyPace, MemberSpendLimit,
    OverageDisabledReason, OveragePeriodUtilization, OverageStatus, RateLimitErrorCode,
    RateLimitEvent, RateLimitInfo, RateLimitScope, RateLimitStatus, RateLimitWindow,
    SpendLimitPeriod, UsageCreditOffer, UsageCreditOfferKind,
};

// Usage types
pub use io::{
    AssistantUsage, CacheCreationDetails, DeferredToolUse, DiffersFilesCounts,
    FastModeDisabledReason, GarbageCollectionCounts, InputAttachmentsDetail, InvalidConfigFile,
    MemoryCheckDetail, MemoryCheckHold, MemoryCheckWait, MessageNormalizationDetail,
    MessageUndelivered, ProcessGarbageCollections, ProcessStateTime, ProcessTurnStates,
    RequestBuildDetail, RestoredRewind, ResumeStoreConfirmDetail, RunnerExit, RunnerExitPhase,
    ServerToolUse, StartupFailureDetail, StartupFailureReason, StreamPostQueuedBehind,
    SubagentKillCounts, SubagentRefusalCounts, SubagentResult, SubagentSpawnRequests,
    SubagentStats, SubagentToolStats, SubagentUsageRollup, ToolHold, ToolHoldDetail, ToolHoldEnd,
    ToolSchemaBuildDetail, TouchCompareCounts, TurnStartResumeKind, UsageInfo,
};

// Typed tool input types
pub use tool_inputs::{
    AllowedPrompt, AskUserQuestionInput, BashInput, EditInput, EnterPlanModeInput,
    ExitPlanModeInput, GlobInput, GrepInput, GrepOutputMode, KillShellInput, LsInput,
    MultiEditInput, MultiEditOperation, NotebookCellType, NotebookEditInput, NotebookEditMode,
    NotebookReadInput, Question, QuestionMetadata, QuestionOption, ReadInput, ScheduleWakeupInput,
    SkillInput, SubagentType, TaskInput, TaskOutputInput, TodoItem, TodoStatus, TodoWriteInput,
    ToolInput, ToolSearchInput, WebFetchInput, WebSearchInput, WriteInput,
};

// Client exports
#[cfg(feature = "async-client")]
pub use client_async::{AsyncClient, AsyncStreamProcessor};
#[cfg(feature = "async-client")]
pub use client_raw_async::RawAsyncClient;
#[cfg(feature = "sync-client")]
pub use client_sync::{StreamProcessor, SyncClient};

// Client-related exports
#[cfg(any(feature = "sync-client", feature = "async-client"))]
pub use cli::{ClaudeCliBuilder, CliFlag, InputFormat, OutputFormat, PermissionMode};

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
