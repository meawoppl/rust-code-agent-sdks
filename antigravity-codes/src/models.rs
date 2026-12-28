//! Convenience enum for the Gemini models an Antigravity harness can run.
//!
//! Variants are keyed by human-friendly names; [`AntigravityModel::cli_arg`]
//! returns the exact model id to pass to
//! [`ModelBuilder::gemini`](crate::ModelBuilder::gemini) /
//! [`ModelBuilder::vertex`](crate::ModelBuilder::vertex) (and to a host's
//! `--model` flag).
//!
//! The table is the Gemini API `models.list` (checked 2026-12-28) filtered to
//! `generateContent` text models, minus ids Google retires or routes elsewhere
//! (see `antigravity-codes/tests/schemas/gemini_model_exclusions.txt`). The
//! scheduled drift agent re-runs that comparison with
//! `scripts/check_gemini_model_catalog.py`.
//! Unknown or retired ids round-trip through [`AntigravityModel::Custom`].

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A Gemini model id for an Antigravity session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AntigravityModel {
    /// Newest Pro model (floating alias `gemini-pro-latest`).
    ProLatest,
    /// Newest Flash model (floating alias `gemini-flash-latest`).
    FlashLatest,
    /// Newest Flash-Lite model (floating alias `gemini-flash-lite-latest`).
    FlashLiteLatest,
    /// Gemini Helium (`gemini-helium`), the Gemini 4 family's low-cost worker
    /// model, listed by `models.list` from 2026-12-28.
    GeminiHelium,
    /// Gemini 4 Helium (`gemini-4-helium`), the versioned id `models.list`
    /// lists next to `gemini-helium`.
    Gemini4Helium,
    /// Gemini 4 Neon (`gemini-4-neon`), released 2026-11-18.
    Gemini4Neon,
    /// Gemini 4 Hydrogen (`gemini-4-hydrogen`), released 2026-11-12.
    Gemini4Hydrogen,
    /// Gemini 4 Carbon (`gemini-4-carbon`), released 2026-11-10.
    Gemini4Carbon,
    /// Gemini 4 Argon (`gemini-4-argon`), released 2026-10-13.
    Gemini4Argon,
    /// Gemini 3.8 Flash (`gemini-3.8-flash`), stable, released 2026-09-02.
    Gemini38Flash,
    /// Gemini 3.6 Flash (`gemini-3.6-flash`), stable, released 2026-07-21.
    Gemini36Flash,
    /// Gemini 3.5 Flash-Lite (`gemini-3.5-flash-lite`), stable, released
    /// 2026-07-21.
    Gemini35FlashLite,
    /// Gemini 3.1 Pro Preview (`gemini-3.1-pro-preview`), released
    /// 2026-02-19.
    Gemini31ProPreview,
    /// Gemini 3.1 Flash-Lite (`gemini-3.1-flash-lite`), stable, released
    /// 2026-05-07; shutdown announced for 2027-05-07.
    Gemini31FlashLite,
    /// Gemini 3 Flash Preview (`gemini-3-flash-preview`), released
    /// 2025-12-17.
    Gemini3FlashPreview,
    /// A model id not in this version's table, passed through verbatim.
    Custom(String),
}

impl AntigravityModel {
    /// The Gemini model id for this model.
    pub fn cli_arg(&self) -> &str {
        match self {
            Self::ProLatest => "gemini-pro-latest",
            Self::FlashLatest => "gemini-flash-latest",
            Self::FlashLiteLatest => "gemini-flash-lite-latest",
            Self::GeminiHelium => "gemini-helium",
            Self::Gemini4Helium => "gemini-4-helium",
            Self::Gemini4Neon => "gemini-4-neon",
            Self::Gemini4Hydrogen => "gemini-4-hydrogen",
            Self::Gemini4Carbon => "gemini-4-carbon",
            Self::Gemini4Argon => "gemini-4-argon",
            Self::Gemini38Flash => "gemini-3.8-flash",
            Self::Gemini36Flash => "gemini-3.6-flash",
            Self::Gemini35FlashLite => "gemini-3.5-flash-lite",
            Self::Gemini31ProPreview => "gemini-3.1-pro-preview",
            Self::Gemini31FlashLite => "gemini-3.1-flash-lite",
            Self::Gemini3FlashPreview => "gemini-3-flash-preview",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// Alias for [`cli_arg`](Self::cli_arg), matching the crate's
    /// string-enum convention.
    pub fn as_str(&self) -> &str {
        self.cli_arg()
    }

    /// Human-friendly display name (the API's `displayName`).
    pub fn display_name(&self) -> &str {
        match self {
            Self::ProLatest => "Gemini Pro Latest",
            Self::FlashLatest => "Gemini Flash Latest",
            Self::FlashLiteLatest => "Gemini Flash-Lite Latest",
            Self::GeminiHelium => "Gemini Helium",
            Self::Gemini4Helium => "Gemini 4 Helium",
            Self::Gemini4Neon => "Gemini 4 Neon",
            Self::Gemini4Hydrogen => "Gemini 4 Hydrogen",
            Self::Gemini4Carbon => "Gemini 4 Carbon",
            Self::Gemini4Argon => "Gemini 4 Argon",
            Self::Gemini38Flash => "Gemini 3.8 Flash",
            Self::Gemini36Flash => "Gemini 3.6 Flash",
            Self::Gemini35FlashLite => "Gemini 3.5 Flash Lite",
            Self::Gemini31ProPreview => "Gemini 3.1 Pro Preview",
            Self::Gemini31FlashLite => "Gemini 3.1 Flash Lite",
            Self::Gemini3FlashPreview => "Gemini 3 Flash Preview",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// True for the floating `*-latest` aliases, which Google re-points to
    /// the newest model of the family (with two weeks' email notice).
    pub fn is_alias(&self) -> bool {
        matches!(
            self,
            Self::ProLatest | Self::FlashLatest | Self::FlashLiteLatest
        )
    }

    /// The model to use when none is chosen.
    pub fn catalog_default() -> Self {
        Self::FlashLatest
    }

    /// Every model in this version's table: aliases first, then newest first.
    pub fn known() -> &'static [AntigravityModel] {
        &[
            Self::ProLatest,
            Self::FlashLatest,
            Self::FlashLiteLatest,
            Self::GeminiHelium,
            Self::Gemini4Helium,
            Self::Gemini4Neon,
            Self::Gemini4Hydrogen,
            Self::Gemini4Carbon,
            Self::Gemini4Argon,
            Self::Gemini38Flash,
            Self::Gemini36Flash,
            Self::Gemini35FlashLite,
            Self::Gemini31ProPreview,
            Self::Gemini31FlashLite,
            Self::Gemini3FlashPreview,
        ]
    }
}

impl fmt::Display for AntigravityModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.cli_arg())
    }
}

impl From<&str> for AntigravityModel {
    fn from(s: &str) -> Self {
        // Accept the API's `models/<id>` resource form too.
        let id = s.strip_prefix("models/").unwrap_or(s);
        Self::known()
            .iter()
            .find(|m| m.cli_arg() == id)
            .cloned()
            .unwrap_or_else(|| Self::Custom(id.to_string()))
    }
}

impl From<AntigravityModel> for String {
    fn from(model: AntigravityModel) -> Self {
        model.cli_arg().to_string()
    }
}

impl Serialize for AntigravityModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.cli_arg())
    }
}

impl<'de> Deserialize<'de> for AntigravityModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::AntigravityModel;

    #[test]
    fn cli_arg_round_trips_for_all_known_models() {
        for model in AntigravityModel::known() {
            assert_eq!(&AntigravityModel::from(model.cli_arg()), model);
            let json = serde_json::to_string(model).unwrap();
            assert_eq!(
                &serde_json::from_str::<AntigravityModel>(&json).unwrap(),
                model
            );
        }
    }

    #[test]
    fn retired_and_resource_ids() {
        assert_eq!(
            AntigravityModel::from("gemini-2.5-pro"),
            AntigravityModel::Custom("gemini-2.5-pro".to_string())
        );
        assert_eq!(
            AntigravityModel::from("models/gemini-3.8-flash"),
            AntigravityModel::Gemini38Flash
        );
        assert!(AntigravityModel::catalog_default().is_alias());
        assert!(!AntigravityModel::Gemini4Neon.is_alias());
    }

    #[test]
    fn helium_ids_resolve_to_their_variants() {
        assert_eq!(
            AntigravityModel::from("models/gemini-helium"),
            AntigravityModel::GeminiHelium
        );
        assert_eq!(
            AntigravityModel::from("gemini-4-helium"),
            AntigravityModel::Gemini4Helium
        );
        assert_eq!(
            AntigravityModel::GeminiHelium.display_name(),
            "Gemini Helium"
        );
        assert!(!AntigravityModel::GeminiHelium.is_alias());
        assert!(!AntigravityModel::Gemini4Helium.is_alias());
    }
}
