//! Convenience enum for the models the Claude CLI exposes.
//!
//! Variants are keyed by human-friendly model names; [`ClaudeModel::cli_arg`]
//! returns the exact string to pass to `claude --model` (and therefore to
//! `ClaudeCliBuilder::model`, which accepts the enum directly via
//! `Into<String>`).
//!
//! The model table was extracted from the Claude CLI 2.1.219 binary's model
//! registry. Aliases (`sonnet`, `opus`, …) float to the newest model of that
//! family on the CLI side; pinned variants name one concrete model. Unknown
//! or future model strings round-trip through [`ClaudeModel::Custom`].

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A model selector accepted by `claude --model`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClaudeModel {
    /// Newest Sonnet-family model (floating alias `sonnet`). Resolves to
    /// `claude-sonnet-5-6` first-party as of CLI 2.1.354.
    Sonnet,
    /// Newest Opus-family model (floating alias `opus`). Resolves to
    /// `claude-opus-5-6` first-party as of CLI 2.1.354.
    Opus,
    /// Newest Haiku-family model (floating alias `haiku`). Resolves to
    /// `claude-haiku-5-5` first-party as of CLI 2.1.293; Bedrock, Vertex,
    /// Foundry and the gateway still resolve it to `claude-haiku-4-5`.
    Haiku,
    /// Newest Fable-family model (floating alias `fable`). Resolves to
    /// `claude-fable-5-2` first-party as of CLI 2.1.321; the gateway still
    /// resolves it to `claude-fable-5`.
    Fable,
    /// The most capable model available to the account (alias `best`).
    /// Points at the `opus` alias as of CLI 2.1.321 (it was `fable` before).
    Best,
    /// Opus for plan mode, Sonnet otherwise (alias `opusplan`).
    OpusPlan,
    /// Newest Sonnet with the 1M-token context beta (alias `sonnet[1m]`).
    Sonnet1m,
    /// Newest Opus with the 1M-token context beta (alias `opus[1m]`).
    Opus1m,
    /// Newest Fable with the 1M-token context beta (alias `fable[1m]`).
    /// CLI 2.1.340 adds `claude-fable-5-2[1m]` to its model ids, which is
    /// likely this alias's new target.
    Fable1m,
    /// Fable 5.2 (`claude-fable-5-2`), added in CLI 2.1.321 — the new
    /// first-party float target of the `fable` alias.
    Fable52,
    /// Fable 5.1 (`claude-fable-5-1`).
    Fable51,
    /// Fable 5 (`claude-fable-5`).
    Fable5,
    /// Mythos 5.2 (`claude-mythos-5-2`), added in CLI 2.1.321; first-party
    /// only.
    Mythos52,
    /// Mythos 5.1 (`claude-mythos-5-1`).
    Mythos51,
    /// Mythos 5 (`claude-mythos-5`).
    Mythos5,
    /// Opus 5.6 (`claude-opus-5-6`), added in CLI 2.1.354 — the new
    /// first-party float target of the `opus` alias.
    Opus56,
    /// Opus 5.5 (`claude-opus-5-5`), released 2026-09-22.
    Opus55,
    /// Opus 5 (`claude-opus-5`).
    Opus5,
    /// Opus 4.8 (`claude-opus-4-8`).
    Opus48,
    /// Opus 4.7 (`claude-opus-4-7`).
    Opus47,
    /// Opus 4.6 (`claude-opus-4-6`).
    Opus46,
    /// Opus 4.5 (`claude-opus-4-5`).
    Opus45,
    /// Opus 4.1 (`claude-opus-4-1`).
    Opus41,
    /// Opus 4 (`claude-opus-4-0`).
    Opus40,
    /// Sonnet 5.6 (`claude-sonnet-5-6`), added in CLI 2.1.354 — the new
    /// first-party float target of the `sonnet` alias.
    Sonnet56,
    /// Sonnet 5.5 (`claude-sonnet-5-5`), released 2026-09-28.
    Sonnet55,
    /// Sonnet 5 (`claude-sonnet-5`).
    Sonnet5,
    /// Sonnet 4.6 (`claude-sonnet-4-6`).
    Sonnet46,
    /// Sonnet 4.5 (`claude-sonnet-4-5`).
    Sonnet45,
    /// Sonnet 4 (`claude-sonnet-4-0`).
    Sonnet40,
    /// Sonnet 3.7 (`claude-3-7-sonnet`).
    Sonnet37,
    /// Sonnet 3.5 (`claude-3-5-sonnet`).
    Sonnet35,
    /// Haiku 5.5 (`claude-haiku-5-5`), added in CLI 2.1.293 — the new
    /// first-party float target of the `haiku` alias.
    Haiku55,
    /// Haiku 4.5 (`claude-haiku-4-5`).
    Haiku45,
    /// Haiku 3.5 (`claude-3-5-haiku`).
    Haiku35,
    /// A model string not yet known to this version of the crate. Passed to
    /// the CLI verbatim.
    Custom(String),
}

impl ClaudeModel {
    /// The string to pass to `claude --model` for this model.
    pub fn cli_arg(&self) -> &str {
        match self {
            Self::Sonnet => "sonnet",
            Self::Opus => "opus",
            Self::Haiku => "haiku",
            Self::Fable => "fable",
            Self::Best => "best",
            Self::OpusPlan => "opusplan",
            Self::Sonnet1m => "sonnet[1m]",
            Self::Opus1m => "opus[1m]",
            Self::Fable1m => "fable[1m]",
            Self::Fable52 => "claude-fable-5-2",
            Self::Fable51 => "claude-fable-5-1",
            Self::Fable5 => "claude-fable-5",
            Self::Mythos52 => "claude-mythos-5-2",
            Self::Mythos51 => "claude-mythos-5-1",
            Self::Mythos5 => "claude-mythos-5",
            Self::Opus56 => "claude-opus-5-6",
            Self::Opus55 => "claude-opus-5-5",
            Self::Opus5 => "claude-opus-5",
            Self::Opus48 => "claude-opus-4-8",
            Self::Opus47 => "claude-opus-4-7",
            Self::Opus46 => "claude-opus-4-6",
            Self::Opus45 => "claude-opus-4-5",
            Self::Opus41 => "claude-opus-4-1",
            Self::Opus40 => "claude-opus-4-0",
            Self::Sonnet56 => "claude-sonnet-5-6",
            Self::Sonnet55 => "claude-sonnet-5-5",
            Self::Sonnet5 => "claude-sonnet-5",
            Self::Sonnet46 => "claude-sonnet-4-6",
            Self::Sonnet45 => "claude-sonnet-4-5",
            Self::Sonnet40 => "claude-sonnet-4-0",
            Self::Sonnet37 => "claude-3-7-sonnet",
            Self::Sonnet35 => "claude-3-5-sonnet",
            Self::Haiku55 => "claude-haiku-5-5",
            Self::Haiku45 => "claude-haiku-4-5",
            Self::Haiku35 => "claude-3-5-haiku",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// Alias for [`cli_arg`](Self::cli_arg), matching the crate's string-enum
    /// convention.
    pub fn as_str(&self) -> &str {
        self.cli_arg()
    }

    /// Human-friendly display name, matching what the CLI's own UI renders.
    pub fn display_name(&self) -> &str {
        match self {
            Self::Sonnet => "Sonnet (latest)",
            Self::Opus => "Opus (latest)",
            Self::Haiku => "Haiku (latest)",
            Self::Fable => "Fable (latest)",
            Self::Best => "Best available",
            Self::OpusPlan => "Opus (plan mode) / Sonnet",
            Self::Sonnet1m => "Sonnet (latest, 1M context)",
            Self::Opus1m => "Opus (latest, 1M context)",
            Self::Fable1m => "Fable (latest, 1M context)",
            Self::Fable52 => "Fable 5.2",
            Self::Fable51 => "Fable 5.1",
            Self::Fable5 => "Fable 5",
            Self::Mythos52 => "Mythos 5.2",
            Self::Mythos51 => "Mythos 5.1",
            Self::Mythos5 => "Mythos 5",
            Self::Opus56 => "Opus 5.6",
            Self::Opus55 => "Opus 5.5",
            Self::Opus5 => "Opus 5",
            Self::Opus48 => "Opus 4.8",
            Self::Opus47 => "Opus 4.7",
            Self::Opus46 => "Opus 4.6",
            Self::Opus45 => "Opus 4.5",
            Self::Opus41 => "Opus 4.1",
            Self::Opus40 => "Opus 4",
            Self::Sonnet56 => "Sonnet 5.6",
            Self::Sonnet55 => "Sonnet 5.5",
            Self::Sonnet5 => "Sonnet 5",
            Self::Sonnet46 => "Sonnet 4.6",
            Self::Sonnet45 => "Sonnet 4.5",
            Self::Sonnet40 => "Sonnet 4",
            Self::Sonnet37 => "Sonnet 3.7",
            Self::Sonnet35 => "Sonnet 3.5",
            Self::Haiku55 => "Haiku 5.5",
            Self::Haiku45 => "Haiku 4.5",
            Self::Haiku35 => "Haiku 3.5",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// True for the floating aliases (`sonnet`, `opus`, …) that the CLI
    /// resolves to the newest model of the family at session start.
    pub fn is_alias(&self) -> bool {
        matches!(
            self,
            Self::Sonnet
                | Self::Opus
                | Self::Haiku
                | Self::Fable
                | Self::Best
                | Self::OpusPlan
                | Self::Sonnet1m
                | Self::Opus1m
                | Self::Fable1m
        )
    }

    /// Every model known to this version of the crate, aliases first.
    pub fn known() -> &'static [ClaudeModel] {
        &[
            Self::Sonnet,
            Self::Opus,
            Self::Haiku,
            Self::Fable,
            Self::Best,
            Self::OpusPlan,
            Self::Sonnet1m,
            Self::Opus1m,
            Self::Fable1m,
            Self::Fable52,
            Self::Fable51,
            Self::Fable5,
            Self::Mythos52,
            Self::Mythos51,
            Self::Mythos5,
            Self::Opus56,
            Self::Opus55,
            Self::Opus5,
            Self::Opus48,
            Self::Opus47,
            Self::Opus46,
            Self::Opus45,
            Self::Opus41,
            Self::Opus40,
            Self::Sonnet56,
            Self::Sonnet55,
            Self::Sonnet5,
            Self::Sonnet46,
            Self::Sonnet45,
            Self::Sonnet40,
            Self::Sonnet37,
            Self::Sonnet35,
            Self::Haiku55,
            Self::Haiku45,
            Self::Haiku35,
        ]
    }
}

impl fmt::Display for ClaudeModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.cli_arg())
    }
}

impl From<&str> for ClaudeModel {
    fn from(s: &str) -> Self {
        match s {
            "sonnet" => Self::Sonnet,
            "opus" => Self::Opus,
            "haiku" => Self::Haiku,
            "fable" => Self::Fable,
            "best" => Self::Best,
            "opusplan" => Self::OpusPlan,
            "sonnet[1m]" => Self::Sonnet1m,
            "opus[1m]" => Self::Opus1m,
            "fable[1m]" => Self::Fable1m,
            "claude-fable-5-2" => Self::Fable52,
            "claude-fable-5-1" => Self::Fable51,
            "claude-fable-5" => Self::Fable5,
            "claude-mythos-5-2" => Self::Mythos52,
            "claude-mythos-5-1" => Self::Mythos51,
            "claude-mythos-5" => Self::Mythos5,
            "claude-opus-5-6" => Self::Opus56,
            "claude-opus-5-5" => Self::Opus55,
            "claude-opus-5" => Self::Opus5,
            "claude-opus-4-8" => Self::Opus48,
            "claude-opus-4-7" => Self::Opus47,
            "claude-opus-4-6" => Self::Opus46,
            "claude-opus-4-5" => Self::Opus45,
            "claude-opus-4-1" => Self::Opus41,
            "claude-opus-4-0" => Self::Opus40,
            "claude-sonnet-5-6" => Self::Sonnet56,
            "claude-sonnet-5-5" => Self::Sonnet55,
            "claude-sonnet-5" => Self::Sonnet5,
            "claude-sonnet-4-6" => Self::Sonnet46,
            "claude-sonnet-4-5" => Self::Sonnet45,
            "claude-sonnet-4-0" => Self::Sonnet40,
            "claude-3-7-sonnet" => Self::Sonnet37,
            "claude-3-5-sonnet" => Self::Sonnet35,
            "claude-haiku-5-5" => Self::Haiku55,
            "claude-haiku-4-5" => Self::Haiku45,
            "claude-3-5-haiku" => Self::Haiku35,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl From<ClaudeModel> for String {
    fn from(model: ClaudeModel) -> Self {
        model.cli_arg().to_string()
    }
}

impl Serialize for ClaudeModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.cli_arg())
    }
}

impl<'de> Deserialize<'de> for ClaudeModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

/// A reasoning effort level, as accepted by `claude --effort` and the
/// `effortLevel` setting (CLI 2.1.321: `low` | `medium` | `high` | `xhigh` |
/// `max`).
///
/// The CLI caps or downgrades a level the model or org doesn't support
/// (`max`/`xhigh` fall back to `high`); `system/init`'s `effort` reports the
/// level that will actually be sent. Unknown or future levels round-trip
/// through [`EffortLevel::Unknown`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffortLevel {
    Low,
    Medium,
    High,
    /// Extra-high effort (`xhigh`); the level the `ultrathink` keyword raises
    /// a turn to.
    Xhigh,
    Max,
    /// A level not yet known to this version of the crate.
    Unknown(String),
}

impl EffortLevel {
    /// The wire / CLI string for this level.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
            Self::Unknown(s) => s.as_str(),
        }
    }

    /// Every known level, lowest first.
    pub fn known() -> &'static [EffortLevel] {
        &[Self::Low, Self::Medium, Self::High, Self::Xhigh, Self::Max]
    }
}

impl fmt::Display for EffortLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for EffortLevel {
    fn from(s: &str) -> Self {
        match s {
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            "xhigh" => Self::Xhigh,
            "max" => Self::Max,
            other => Self::Unknown(other.to_string()),
        }
    }
}

impl From<EffortLevel> for String {
    fn from(level: EffortLevel) -> Self {
        level.as_str().to_string()
    }
}

impl Serialize for EffortLevel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EffortLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[cfg(test)]
mod effort_tests {
    use super::EffortLevel;

    #[test]
    fn effort_level_round_trips_known_and_unknown() {
        for level in EffortLevel::known() {
            assert_eq!(&EffortLevel::from(level.as_str()), level);
            let json = serde_json::to_string(level).unwrap();
            assert_eq!(&serde_json::from_str::<EffortLevel>(&json).unwrap(), level);
        }
        let future: EffortLevel = serde_json::from_str(r#""ultra""#).unwrap();
        assert_eq!(future, EffortLevel::Unknown("ultra".to_string()));
        assert_eq!(serde_json::to_string(&future).unwrap(), r#""ultra""#);
    }
}

#[cfg(test)]
mod tests {
    use super::ClaudeModel;

    #[test]
    fn test_cli_arg_round_trip() {
        for model in ClaudeModel::known() {
            assert_eq!(&ClaudeModel::from(model.cli_arg()), model);
        }
        assert_eq!(
            ClaudeModel::from("claude-nova-7"),
            ClaudeModel::Custom("claude-nova-7".to_string())
        );
        assert_eq!(
            ClaudeModel::from("claude-nova-7").cli_arg(),
            "claude-nova-7"
        );
    }

    #[test]
    fn test_into_string_matches_cli_arg() {
        let s: String = ClaudeModel::Sonnet5.into();
        assert_eq!(s, "claude-sonnet-5");
        let s: String = ClaudeModel::Opus1m.into();
        assert_eq!(s, "opus[1m]");
    }

    #[test]
    fn test_display_names() {
        assert_eq!(ClaudeModel::Opus5.display_name(), "Opus 5");
        assert_eq!(ClaudeModel::Opus5.cli_arg(), "claude-opus-5");
        assert_eq!(ClaudeModel::Fable5.display_name(), "Fable 5");
        assert_eq!(ClaudeModel::Opus48.display_name(), "Opus 4.8");
        assert_eq!(ClaudeModel::Sonnet.display_name(), "Sonnet (latest)");
        assert!(ClaudeModel::Sonnet.is_alias());
        assert!(!ClaudeModel::Sonnet5.is_alias());
    }

    #[test]
    fn test_serde_round_trip() {
        let json = serde_json::to_string(&ClaudeModel::Haiku45).unwrap();
        assert_eq!(json, "\"claude-haiku-4-5\"");
        let back: ClaudeModel = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ClaudeModel::Haiku45);

        let json = serde_json::to_string(&ClaudeModel::Haiku55).unwrap();
        assert_eq!(json, "\"claude-haiku-5-5\"");
        let back: ClaudeModel = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ClaudeModel::Haiku55);
        assert_eq!(ClaudeModel::Haiku55.display_name(), "Haiku 5.5");
        assert!(!ClaudeModel::Haiku55.is_alias());
    }

    /// CLI 2.1.354 adds `claude-opus-5-6` and `claude-sonnet-5-6`.
    #[test]
    fn test_cli_2_1_354_models() {
        for (model, id, label) in [
            (ClaudeModel::Opus56, "claude-opus-5-6", "Opus 5.6"),
            (ClaudeModel::Sonnet56, "claude-sonnet-5-6", "Sonnet 5.6"),
        ] {
            assert_eq!(model.cli_arg(), id);
            assert_eq!(model.display_name(), label);
            assert!(!model.is_alias());
            assert!(ClaudeModel::known().contains(&model));
            let json = serde_json::to_string(&model).unwrap();
            assert_eq!(json, format!("\"{id}\""));
            assert_eq!(serde_json::from_str::<ClaudeModel>(&json).unwrap(), model);
        }
    }
}
