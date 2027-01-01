use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::BTreeMap;
use std::fmt;

/// Current rate limit disposition.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RateLimitStatus {
    /// Request is within limits.
    Allowed,
    /// Request is within limits but approaching the cap.
    AllowedWarning,
    /// Request was rejected due to rate limiting.
    Rejected,
    /// A status not yet known to this version of the crate.
    Unknown(String),
}

impl RateLimitStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allowed => "allowed",
            Self::AllowedWarning => "allowed_warning",
            Self::Rejected => "rejected",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for RateLimitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for RateLimitStatus {
    fn from(s: &str) -> Self {
        match s {
            "allowed" => Self::Allowed,
            "allowed_warning" => Self::AllowedWarning,
            "rejected" => Self::Rejected,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for RateLimitStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RateLimitStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// The time window a rate limit applies to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RateLimitWindow {
    /// Five-hour rolling window.
    FiveHour,
    /// Seven-day rolling window covering all models.
    SevenDay,
    /// Seven-day rolling window scoped to Opus usage.
    SevenDayOpus,
    /// Seven-day rolling window scoped to Sonnet usage.
    SevenDaySonnet,
    /// Seven-day rolling window for models included in overage billing.
    SevenDayOverageIncluded,
    /// Overage (extra usage / usage credits) window.
    Overage,
    /// A window type not yet known to this version of the crate.
    Unknown(String),
}

impl RateLimitWindow {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FiveHour => "five_hour",
            Self::SevenDay => "seven_day",
            Self::SevenDayOpus => "seven_day_opus",
            Self::SevenDaySonnet => "seven_day_sonnet",
            Self::SevenDayOverageIncluded => "seven_day_overage_included",
            Self::Overage => "overage",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for RateLimitWindow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for RateLimitWindow {
    fn from(s: &str) -> Self {
        match s {
            "five_hour" => Self::FiveHour,
            "seven_day" => Self::SevenDay,
            "seven_day_opus" => Self::SevenDayOpus,
            "seven_day_sonnet" => Self::SevenDaySonnet,
            "seven_day_overage_included" => Self::SevenDayOverageIncluded,
            "overage" => Self::Overage,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for RateLimitWindow {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RateLimitWindow {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Whether overage billing was accepted or rejected.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OverageStatus {
    /// Overage was accepted.
    Allowed,
    /// Overage was accepted but usage is approaching the cap.
    AllowedWarning,
    /// Overage was rejected.
    Rejected,
    /// A status not yet known to this version of the crate.
    Unknown(String),
}

impl OverageStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Allowed => "allowed",
            Self::AllowedWarning => "allowed_warning",
            Self::Rejected => "rejected",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for OverageStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for OverageStatus {
    fn from(s: &str) -> Self {
        match s {
            "allowed" => Self::Allowed,
            "allowed_warning" => Self::AllowedWarning,
            "rejected" => Self::Rejected,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for OverageStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OverageStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// [`RateLimitInfo::member_spend_limit`]: the member's own spend limit was
/// reached (CLI 2.1.328+).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberSpendLimit {
    /// The limit's period. `None` means the monthly limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<SpendLimitPeriod>,
}

/// [`MemberSpendLimit::period`] (CLI 2.1.328+).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SpendLimitPeriod {
    Daily,
    Weekly,
    Monthly,
    /// A period not yet known to this version of the crate.
    Unknown(String),
}

impl SpendLimitPeriod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Daily => "daily",
            Self::Weekly => "weekly",
            Self::Monthly => "monthly",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for SpendLimitPeriod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for SpendLimitPeriod {
    fn from(s: &str) -> Self {
        match s {
            "daily" => Self::Daily,
            "weekly" => Self::Weekly,
            "monthly" => Self::Monthly,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for SpendLimitPeriod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SpendLimitPeriod {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Which spend limit blocked a request when it is not the member's own cap
/// ([`RateLimitInfo::limit_scope`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RateLimitScope {
    Service,
    Channel,
    /// A pooled group budget shared by the member's team is used up.
    GroupPool,
    /// A scope not yet known to this version of the crate.
    Unknown(String),
}

impl RateLimitScope {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Service => "service",
            Self::Channel => "channel",
            Self::GroupPool => "group_pool",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for RateLimitScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for RateLimitScope {
    fn from(s: &str) -> Self {
        match s {
            "service" => Self::Service,
            "channel" => Self::Channel,
            "group_pool" => Self::GroupPool,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for RateLimitScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RateLimitScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Why overage billing is disabled.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OverageDisabledReason {
    /// Overage has not been provisioned for the account.
    OverageNotProvisioned,
    /// Overage is disabled at the organization level.
    OrgLevelDisabled,
    /// Overage is disabled at the organization level until a later time.
    OrgLevelDisabledUntil,
    /// The account is out of credits.
    OutOfCredits,
    /// Overage is disabled for this seat tier.
    SeatTierLevelDisabled,
    /// Overage is disabled for this member.
    MemberLevelDisabled,
    /// The seat tier has a zero credit limit.
    SeatTierZeroCreditLimit,
    /// The member's group has a zero credit limit.
    GroupZeroCreditLimit,
    /// The member has a zero credit limit.
    MemberZeroCreditLimit,
    /// Overage is disabled at the organization service level.
    OrgServiceLevelDisabled,
    /// No overage limits are configured.
    NoLimitsConfigured,
    /// The server failed to fetch the overage configuration.
    FetchError,
    /// A reason not yet known to this version of the crate (including the
    /// server's own literal `"unknown"` value).
    Unknown(String),
}

impl OverageDisabledReason {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OverageNotProvisioned => "overage_not_provisioned",
            Self::OrgLevelDisabled => "org_level_disabled",
            Self::OrgLevelDisabledUntil => "org_level_disabled_until",
            Self::OutOfCredits => "out_of_credits",
            Self::SeatTierLevelDisabled => "seat_tier_level_disabled",
            Self::MemberLevelDisabled => "member_level_disabled",
            Self::SeatTierZeroCreditLimit => "seat_tier_zero_credit_limit",
            Self::GroupZeroCreditLimit => "group_zero_credit_limit",
            Self::MemberZeroCreditLimit => "member_zero_credit_limit",
            Self::OrgServiceLevelDisabled => "org_service_level_disabled",
            Self::NoLimitsConfigured => "no_limits_configured",
            Self::FetchError => "fetch_error",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for OverageDisabledReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for OverageDisabledReason {
    fn from(s: &str) -> Self {
        match s {
            "overage_not_provisioned" => Self::OverageNotProvisioned,
            "org_level_disabled" => Self::OrgLevelDisabled,
            "org_level_disabled_until" => Self::OrgLevelDisabledUntil,
            "out_of_credits" => Self::OutOfCredits,
            "seat_tier_level_disabled" => Self::SeatTierLevelDisabled,
            "member_level_disabled" => Self::MemberLevelDisabled,
            "seat_tier_zero_credit_limit" => Self::SeatTierZeroCreditLimit,
            "group_zero_credit_limit" => Self::GroupZeroCreditLimit,
            "member_zero_credit_limit" => Self::MemberZeroCreditLimit,
            "org_service_level_disabled" => Self::OrgServiceLevelDisabled,
            "no_limits_configured" => Self::NoLimitsConfigured,
            "fetch_error" => Self::FetchError,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for OverageDisabledReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OverageDisabledReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Rate limit event from Claude CLI.
///
/// Sent periodically to inform consumers about current rate limit status,
/// including overage eligibility and reset timing.
///
/// # Example JSON
///
/// ```json
/// {
///   "type": "rate_limit_event",
///   "rate_limit_info": {
///     "status": "allowed",
///     "resetsAt": 1771390800,
///     "rateLimitType": "five_hour",
///     "overageStatus": "rejected",
///     "overageDisabledReason": "org_level_disabled",
///     "isUsingOverage": false
///   },
///   "uuid": "76258cfb-0dc8-4d4b-8682-77082b59c03f",
///   "session_id": "1ae0af5b-89fa-4075-8156-d5d3702f6505"
/// }
/// ```
///
/// # Example
///
/// ```
/// use claude_codes::ClaudeOutput;
///
/// let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1771390800,"rateLimitType":"five_hour","overageStatus":"rejected","overageDisabledReason":"org_level_disabled","isUsingOverage":false},"uuid":"abc","session_id":"def"}"#;
/// let output: ClaudeOutput = serde_json::from_str(json).unwrap();
///
/// if let Some(evt) = output.as_rate_limit_event() {
///     println!("Rate limit status: {}", evt.rate_limit_info.status);
///     if let Some(resets_at) = evt.rate_limit_info.resets_at {
///         println!("Resets at: {}", resets_at);
///     }
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitEvent {
    /// Rate limit status details
    pub rate_limit_info: RateLimitInfo,
    /// Session identifier
    #[serde(alias = "sessionId")]
    pub session_id: String,
    /// Unique identifier for this message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    /// When the process wrote this frame; see
    /// [`SystemMessage::written_at`](crate::SystemMessage::written_at)
    /// (CLI 2.1.333+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
}

/// Rate limit status information.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RateLimitInfo {
    /// Current rate limit status
    pub status: RateLimitStatus,
    /// Unix timestamp when the rate limit resets
    #[serde(rename = "resetsAt", skip_serializing_if = "Option::is_none")]
    pub resets_at: Option<u64>,
    /// Type of rate limit window
    #[serde(rename = "rateLimitType", skip_serializing_if = "Option::is_none")]
    pub rate_limit_type: Option<RateLimitWindow>,
    /// Utilization of the rate limit (0.0 to 1.0)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utilization: Option<f64>,
    /// Per-window usage for the 5-hour, weekly, and overage-included weekly
    /// subscription windows, read from the `anthropic-ratelimit-unified-*`
    /// response headers. Unlike the top-level `status`/`utilization` (which
    /// describe the currently limiting window), every window here is tracked
    /// on each observation. Absent until the first response carrying these
    /// headers, and always absent for API-key/Bedrock/Vertex sessions
    /// (CLI 2.1.259+).
    #[serde(rename = "unifiedWindows", skip_serializing_if = "Option::is_none")]
    pub unified_windows: Option<UnifiedRateLimitWindows>,
    /// Usage of each limit that some models have to themselves, read from
    /// the `anthropic-ratelimit-unified-usage-scopes` header of the same
    /// response as `unifiedWindows`. Absent when that response had no such
    /// header, or a malformed one. Marked `@internal` upstream
    /// (CLI 2.1.347+).
    #[serde(
        rename = "usageScopes",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub usage_scopes: Option<RateLimitUsageScopes>,
    /// Weekly pace usage reported under `fastWeeklyPace`. The CLI labels
    /// frames that carry it as `_pace` rate-limit events; the public SDK
    /// types do not describe it. In the CLI since at least 2.1.356; first
    /// seen on the wire in a 2.1.358 live audit.
    #[serde(
        rename = "fastWeeklyPace",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub fast_weekly_pace: Option<FastWeeklyPace>,
    /// Overage status (e.g., rejected, allowed)
    #[serde(skip_serializing_if = "Option::is_none", rename = "overageStatus")]
    pub overage_status: Option<OverageStatus>,
    /// Unix timestamp when the overage window resets
    #[serde(rename = "overageResetsAt", skip_serializing_if = "Option::is_none")]
    pub overage_resets_at: Option<u64>,
    /// Reason overage is disabled, if applicable
    #[serde(
        rename = "overageDisabledReason",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_disabled_reason: Option<OverageDisabledReason>,
    /// Whether overage billing is active for the current request
    #[serde(rename = "isUsingOverage", skip_serializing_if = "Option::is_none")]
    pub is_using_overage: Option<bool>,
    /// Whether overage billing is in use for the account
    #[serde(rename = "overageInUse", skip_serializing_if = "Option::is_none")]
    pub overage_in_use: Option<bool>,
    /// Whether extra usage is turned on for the account. In the CLI's schema
    /// since before 2.1.331; first seen on the wire in a 2.1.332 live audit.
    #[serde(rename = "overageEnabled", skip_serializing_if = "Option::is_none")]
    pub overage_enabled: Option<bool>,
    /// Utilization warning threshold that was crossed (0.0 to 1.0)
    #[serde(rename = "surpassedThreshold", skip_serializing_if = "Option::is_none")]
    pub surpassed_threshold: Option<f64>,
    /// True while usage is paused for the organization, absent otherwise.
    /// `overageDisabledReason` then reads as it does at the organization's
    /// monthly cap, so this is what tells the two apart. Marked `@internal`
    /// upstream (CLI 2.1.319+).
    #[serde(
        rename = "dailyCapPaused",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub daily_cap_paused: Option<bool>,
    /// Latched usage-limit grace signal, observed on responses to requests
    /// that sent `anthropic-usage-limit: extended`. While set, an
    /// `overageStatus` of allowed/allowed_warning means paid extra usage
    /// covers the overflow; combine with `status` rather than reading this
    /// alone as "still usable" (CLI 2.1.259+).
    #[serde(
        rename = "rateLimitGraceActive",
        skip_serializing_if = "Option::is_none"
    )]
    pub rate_limit_grace_active: Option<bool>,
    /// Monthly service spend-cap utilization (Claude-in-Slack surface)
    #[serde(
        rename = "overagePeriodMonthly",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_period_monthly: Option<OveragePeriodUtilization>,
    /// Per-channel spend-cap utilization (Claude-in-Slack surface)
    #[serde(
        rename = "overagePeriodChannel",
        skip_serializing_if = "Option::is_none"
    )]
    pub overage_period_channel: Option<OveragePeriodUtilization>,
    /// Which spend limit blocked the request when it is not the member's own
    /// cap. Absent on a plain member denial and from older CLIs.
    #[serde(rename = "limitScope", skip_serializing_if = "Option::is_none")]
    pub limit_scope: Option<RateLimitScope>,
    /// Present when the API reports the member's own spend limit as reached,
    /// which `overageDisabledReason` cannot show. Absent at other limits, at
    /// a limit this CLI does not know, and from older CLIs, so absence does
    /// not prove the organization's cap. Marked `@internal` upstream (CLI
    /// 2.1.328+).
    #[serde(
        rename = "memberSpendLimit",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub member_spend_limit: Option<MemberSpendLimit>,
    /// Error code attached when a request was refused outright
    #[serde(rename = "errorCode", skip_serializing_if = "Option::is_none")]
    pub error_code: Option<RateLimitErrorCode>,
    /// Whether the user is able to purchase credits themselves
    #[serde(
        rename = "canUserPurchaseCredits",
        skip_serializing_if = "Option::is_none"
    )]
    pub can_user_purchase_credits: Option<bool>,
    /// Whether the account has a chargeable saved payment method
    #[serde(
        rename = "hasChargeableSavedPaymentMethod",
        skip_serializing_if = "Option::is_none"
    )]
    pub has_chargeable_saved_payment_method: Option<bool>,
    /// Limited-time usage-credit offer the account holds at this limit, for
    /// the IDE extension's limit banner (CLI 2.1.304+, `@internal`). Present
    /// only on a rejected frame from a session the VS Code extension owns.
    #[serde(rename = "usageCreditOffer", skip_serializing_if = "Option::is_none")]
    pub usage_credit_offer: Option<UsageCreditOffer>,
    /// The IDE limit banner's offer to ask the member's admin for a higher
    /// spend limit (CLI 2.1.307+, `@internal`). Present only on a rejected
    /// frame from a VS Code extension session for a Team or Enterprise
    /// member at their own spend limit.
    #[serde(rename = "adminRequestOffer", skip_serializing_if = "Option::is_none")]
    pub admin_request_offer: Option<AdminRequestOffer>,
}

/// An offer to ask the member's admin for a higher spend limit, from
/// [`RateLimitInfo::admin_request_offer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdminRequestOffer {
    /// Where the request stands.
    pub state: AdminRequestOfferState,
    /// Banner button text.
    pub label: String,
    /// Banner text once the request is sent.
    #[serde(rename = "doneLabel")]
    pub done_label: String,
    /// Whether the banner asks for confirmation before filing.
    pub confirm: bool,
    /// Text of the confirmation prompt.
    #[serde(rename = "confirmPrompt")]
    pub confirm_prompt: String,
    /// Whether the last filing failed.
    #[serde(
        rename = "lastFileFailed",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_file_failed: Option<bool>,
    /// Counter that moves when a click could not be acted on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
}

/// State of an [`AdminRequestOffer`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AdminRequestOfferState {
    /// The member can ask their admin.
    CanAsk,
    /// A request is already pending.
    Pending,
    /// The request is being sent.
    Sending,
    /// The request was sent.
    Sent,
    /// A state not yet known to this version of the crate.
    Unknown(String),
}

impl AdminRequestOfferState {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CanAsk => "can_ask",
            Self::Pending => "pending",
            Self::Sending => "sending",
            Self::Sent => "sent",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for AdminRequestOfferState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for AdminRequestOfferState {
    fn from(s: &str) -> Self {
        match s {
            "can_ask" => Self::CanAsk,
            "pending" => Self::Pending,
            "sending" => Self::Sending,
            "sent" => Self::Sent,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for AdminRequestOfferState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AdminRequestOfferState {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// A limited-time offer on usage credits, from
/// [`RateLimitInfo::usage_credit_offer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageCreditOffer {
    /// Kind of offer: a steeper discount, or extra credit for the same price.
    pub kind: UsageCreditOfferKind,
    /// Headline percent that every credit pack meets or beats.
    #[serde(rename = "headlinePct")]
    pub headline_pct: i64,
    /// Whole days left in the account's offer window.
    #[serde(rename = "daysLeft")]
    pub days_left: i64,
    /// Ready-made banner text.
    pub label: String,
}

/// Kind of a [`UsageCreditOffer`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UsageCreditOfferKind {
    /// A steeper discount on credit packs.
    PctOff,
    /// Extra credit for the same price.
    ExtraCredit,
    /// A kind not yet known to this version of the crate.
    Unknown(String),
}

impl UsageCreditOfferKind {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PctOff => "pct_off",
            Self::ExtraCredit => "extra_credit",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for UsageCreditOfferKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for UsageCreditOfferKind {
    fn from(s: &str) -> Self {
        match s {
            "pct_off" => Self::PctOff,
            "extra_credit" => Self::ExtraCredit,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for UsageCreditOfferKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UsageCreditOfferKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// Spend-cap utilization for an overage billing period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OveragePeriodUtilization {
    /// Fraction of the spend cap consumed (0.0 to 1.0)
    pub utilization: f64,
}

/// Per-window subscription usage, from
/// [`RateLimitInfo::unified_windows`] (CLI 2.1.259+). Each window is present
/// only when the account state carries it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UnifiedRateLimitWindows {
    /// The 5-hour rolling window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub five_hour: Option<UnifiedWindowUsage>,
    /// The 7-day rolling window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seven_day: Option<UnifiedWindowUsage>,
    /// The overage-included 7-day window (per-model bucket; present only for
    /// accounts whose responses carry that window).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seven_day_overage_included: Option<UnifiedWindowUsage>,
}

/// Usage for a single unified rate-limit window, carried in
/// [`UnifiedRateLimitWindows`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnifiedWindowUsage {
    /// Fraction of the window used (usually 0.0–1.0; values above 1.0 occur
    /// when usage legitimately runs past a window's cap).
    pub utilization: f64,
    /// Unix epoch seconds when this window resets.
    #[serde(rename = "resetsAt")]
    pub resets_at: u64,
    /// Status the server sent for this window: `allowed_warning` once past a
    /// warning threshold, `rejected` at or past its limit. A rejected window
    /// alone does not mean requests are refused; the top-level
    /// [`RateLimitInfo::status`] says whether they are. Absent when the server
    /// sent none (CLI 2.1.310+).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<RateLimitStatus>,
    /// Highest warning threshold passed, as a fraction of the window's limit
    /// (1.0 once rejected). Absent when the server sent none (CLI 2.1.310+).
    #[serde(
        rename = "surpassedThreshold",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub surpassed_threshold: Option<f64>,
}

/// Weekly pace usage, from [`RateLimitInfo::fast_weekly_pace`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FastWeeklyPace {
    /// Fraction used (usually 0.0–1.0).
    pub utilization: f64,
    /// Unix epoch seconds when it resets.
    #[serde(rename = "resetsAt")]
    pub resets_at: u64,
}

/// Per-model usage limits, from [`RateLimitInfo::usage_scopes`]
/// (CLI 2.1.347+). The plan has no such limit when `claimed` is absent and
/// `others` is empty. The CLI does not age these readings, so compare
/// `resets_at` with the clock.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RateLimitUsageScopes {
    /// The limit that the response's request counted toward, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<ClaimedUsageScope>,
    /// The remaining limits, keyed by `usage_scope` (as in `usage_scopes[]`
    /// of `GET /api/organizations/{uuid}/usage`).
    #[serde(default)]
    pub others: BTreeMap<String, UsageScopeUsage>,
}

/// The usage scope a request counted toward, carried in
/// [`RateLimitUsageScopes::claimed`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClaimedUsageScope {
    /// The scope's identifier, as used for the keys of
    /// [`RateLimitUsageScopes::others`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_scope: Option<String>,
    /// The scope's usage.
    #[serde(flatten)]
    pub usage: UsageScopeUsage,
}

/// Usage of a single per-model limit, carried in [`RateLimitUsageScopes`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageScopeUsage {
    /// Fraction of the limit used, as a window's `utilization`.
    pub utilization: f64,
    /// Unix epoch seconds when the limit resets, as a window's `resetsAt`.
    pub resets_at: u64,
    /// True when an ordinary chat request would no longer fit under the
    /// limit, or the limit refused this request. The top-level
    /// [`RateLimitInfo::status`] can still read `allowed` then.
    pub at_limit: bool,
}

/// Error code carried on a rate limit event when a request was refused.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RateLimitErrorCode {
    /// The request requires purchasing usage credits.
    CreditsRequired,
    /// An error code not yet known to this version of the crate.
    Unknown(String),
}

impl RateLimitErrorCode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreditsRequired => "credits_required",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl fmt::Display for RateLimitErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for RateLimitErrorCode {
    fn from(s: &str) -> Self {
        match s {
            "credits_required" => Self::CreditsRequired,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl Serialize for RateLimitErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RateLimitErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        FastWeeklyPace, OverageDisabledReason, OveragePeriodUtilization, OverageStatus,
        RateLimitErrorCode, RateLimitStatus, RateLimitWindow, UsageCreditOffer,
        UsageCreditOfferKind,
    };
    use crate::io::ClaudeOutput;

    #[test]
    fn test_deserialize_rate_limit_event() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","resetsAt":1771390800,"rateLimitType":"five_hour","overageStatus":"rejected","overageDisabledReason":"org_level_disabled","isUsingOverage":false},"uuid":"76258cfb-0dc8-4d4b-8682-77082b59c03f","session_id":"1ae0af5b-89fa-4075-8156-d5d3702f6505"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        assert!(output.is_rate_limit_event());
        assert_eq!(output.message_type(), "rate_limit_event");
        assert_eq!(
            output.session_id(),
            Some("1ae0af5b-89fa-4075-8156-d5d3702f6505")
        );

        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(evt.rate_limit_info.status, RateLimitStatus::Allowed);
        assert_eq!(evt.rate_limit_info.resets_at, Some(1771390800));
        assert_eq!(
            evt.rate_limit_info.rate_limit_type,
            Some(RateLimitWindow::FiveHour)
        );
        assert_eq!(evt.rate_limit_info.utilization, None);
        assert_eq!(
            evt.rate_limit_info.overage_status,
            Some(OverageStatus::Rejected)
        );
        assert_eq!(
            evt.rate_limit_info.overage_disabled_reason,
            Some(OverageDisabledReason::OrgLevelDisabled)
        );
        assert_eq!(evt.rate_limit_info.is_using_overage, Some(false));
        assert_eq!(
            evt.uuid,
            Some("76258cfb-0dc8-4d4b-8682-77082b59c03f".to_string())
        );
    }

    #[test]
    fn test_deserialize_rate_limit_event_minimal() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed"},"session_id":"abc"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(evt.rate_limit_info.overage_disabled_reason, None);
        assert_eq!(evt.rate_limit_info.is_using_overage, None);
        assert!(evt.uuid.is_none());
    }

    #[test]
    fn test_deserialize_rate_limit_event_allowed_warning() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed_warning","resetsAt":1700000000,"rateLimitType":"five_hour","utilization":0.85,"isUsingOverage":false},"uuid":"550e8400-e29b-41d4-a716-446655440000","session_id":"test-session-id"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(evt.rate_limit_info.status, RateLimitStatus::AllowedWarning);
        assert_eq!(evt.rate_limit_info.utilization, Some(0.85));
        assert_eq!(evt.rate_limit_info.overage_status, None);
        assert_eq!(evt.rate_limit_info.overage_disabled_reason, None);
        assert_eq!(evt.rate_limit_info.is_using_overage, Some(false));
    }

    #[test]
    fn test_deserialize_rate_limit_event_no_resets_at() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","isUsingOverage":false},"uuid":"4269273d-3b5e-40ae-9765-cb3c12284c44","session_id":"f9626cf7-4d88-4844-9bb1-cab96909fc7b"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(evt.rate_limit_info.status, RateLimitStatus::Allowed);
        assert_eq!(evt.rate_limit_info.resets_at, None);
        assert_eq!(evt.rate_limit_info.rate_limit_type, None);
        assert_eq!(evt.rate_limit_info.is_using_overage, Some(false));
    }

    #[test]
    fn test_deserialize_rate_limit_event_rejected() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1700003600,"rateLimitType":"seven_day","isUsingOverage":false,"overageStatus":"rejected","overageDisabledReason":"out_of_credits"},"uuid":"660e8400-e29b-41d4-a716-446655440001","session_id":"test-session-id"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(evt.rate_limit_info.status, RateLimitStatus::Rejected);
        assert_eq!(
            evt.rate_limit_info.rate_limit_type,
            Some(RateLimitWindow::SevenDay)
        );
        assert_eq!(
            evt.rate_limit_info.overage_status,
            Some(OverageStatus::Rejected)
        );
        assert_eq!(
            evt.rate_limit_info.overage_disabled_reason,
            Some(OverageDisabledReason::OutOfCredits)
        );
    }

    #[test]
    fn test_deserialize_rate_limit_event_full_2_1_205() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","resetsAt":1700003600,"rateLimitType":"seven_day_overage_included","utilization":0.97,"overageStatus":"allowed_warning","overageResetsAt":1700007200,"overageDisabledReason":"seat_tier_zero_credit_limit","isUsingOverage":true,"overageInUse":true,"surpassedThreshold":0.8,"overagePeriodMonthly":{"utilization":0.5},"overagePeriodChannel":{"utilization":0.25},"errorCode":"credits_required","canUserPurchaseCredits":true,"hasChargeableSavedPaymentMethod":false},"session_id":"abc"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        let info = &evt.rate_limit_info;
        assert_eq!(
            info.rate_limit_type,
            Some(RateLimitWindow::SevenDayOverageIncluded)
        );
        assert_eq!(info.overage_status, Some(OverageStatus::AllowedWarning));
        assert_eq!(info.overage_resets_at, Some(1700007200));
        assert_eq!(
            info.overage_disabled_reason,
            Some(OverageDisabledReason::SeatTierZeroCreditLimit)
        );
        assert_eq!(info.is_using_overage, Some(true));
        assert_eq!(info.overage_in_use, Some(true));
        assert_eq!(info.surpassed_threshold, Some(0.8));
        assert_eq!(
            info.overage_period_monthly,
            Some(OveragePeriodUtilization { utilization: 0.5 })
        );
        assert_eq!(
            info.overage_period_channel,
            Some(OveragePeriodUtilization { utilization: 0.25 })
        );
        assert_eq!(info.error_code, Some(RateLimitErrorCode::CreditsRequired));
        assert_eq!(info.can_user_purchase_credits, Some(true));
        assert_eq!(info.has_chargeable_saved_payment_method, Some(false));

        let round_trip = serde_json::to_value(output).unwrap();
        let original: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(round_trip, original);
    }

    #[test]
    fn test_rate_limit_fast_weekly_pace_2_1_358() {
        // Live frame from CLI 2.1.358 (scope key and ids redacted).
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"fastWeeklyPace":{"resetsAt":1799154000,"utilization":0.51},"isUsingOverage":false,"overageDisabledReason":"org_level_disabled","overageStatus":"rejected","rateLimitType":"seven_day","resetsAt":1799154000,"status":"allowed","unifiedWindows":{"seven_day":{"resetsAt":1799154000,"status":"allowed","utilization":0.51}},"usageScopes":{"others":{"scope":{"at_limit":false,"resets_at":1799154000,"utilization":0.8}}}},"session_id":"abc","uuid":"def","written_at":"2026-12-31T21:23:12.826Z"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(
            evt.rate_limit_info.fast_weekly_pace,
            Some(FastWeeklyPace {
                utilization: 0.51,
                resets_at: 1799154000,
            })
        );

        let round_trip = serde_json::to_value(output).unwrap();
        let original: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(round_trip, original);
    }

    #[test]
    fn test_rate_limit_usage_credit_offer_round_trip() {
        let json = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"rejected","errorCode":"credits_required","usageCreditOffer":{"kind":"pct_off","headlinePct":20,"daysLeft":3,"label":"20% off usage credits for 3 more days"}},"session_id":"abc"}"#;

        let output: ClaudeOutput = serde_json::from_str(json).unwrap();
        let evt = output.as_rate_limit_event().unwrap();
        assert_eq!(
            evt.rate_limit_info.usage_credit_offer,
            Some(UsageCreditOffer {
                kind: UsageCreditOfferKind::PctOff,
                headline_pct: 20,
                days_left: 3,
                label: "20% off usage credits for 3 more days".to_string(),
            })
        );

        let round_trip = serde_json::to_value(output).unwrap();
        let original: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(round_trip, original);
    }

    #[test]
    fn test_usage_credit_offer_kind_round_trip() {
        for s in ["pct_off", "extra_credit", "future_kind"] {
            let kind: UsageCreditOfferKind = serde_json::from_value(serde_json::json!(s)).unwrap();
            assert_eq!(kind.as_str(), s);
            assert_eq!(serde_json::to_value(&kind).unwrap(), serde_json::json!(s));
        }
        assert_eq!(
            UsageCreditOfferKind::from("future_kind"),
            UsageCreditOfferKind::Unknown("future_kind".to_string())
        );
    }

    #[test]
    fn test_rate_limit_window_round_trip() {
        for s in [
            "five_hour",
            "seven_day",
            "seven_day_opus",
            "seven_day_sonnet",
            "seven_day_overage_included",
            "overage",
            "some_future_window",
        ] {
            assert_eq!(RateLimitWindow::from(s).as_str(), s);
        }
    }

    #[test]
    fn test_overage_disabled_reason_round_trip() {
        for s in [
            "overage_not_provisioned",
            "org_level_disabled",
            "org_level_disabled_until",
            "out_of_credits",
            "seat_tier_level_disabled",
            "member_level_disabled",
            "seat_tier_zero_credit_limit",
            "group_zero_credit_limit",
            "member_zero_credit_limit",
            "org_service_level_disabled",
            "no_limits_configured",
            "fetch_error",
            "unknown",
        ] {
            assert_eq!(OverageDisabledReason::from(s).as_str(), s);
        }
    }
}
