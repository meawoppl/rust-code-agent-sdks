//! Convenience enum for the models the Codex CLI exposes.
//!
//! Variants are keyed by human-friendly model names; [`CodexModel::cli_arg`]
//! returns the model slug to pass to `codex -m` / `--model`, to
//! `ThreadStartParams.model`, or to an `AppServerBuilder::config_override`
//! of `model`.
//!
//! The catalog was taken from `openai/codex@main`'s bundled
//! `models-manager/models.json` (2026-07-11). The server catalog evolves
//! faster than this crate; GPT-6.1 Sol was verified against the live Codex
//! catalog and official model documentation (2026-10-04); GPT-6-Sol and
//! GPT-6-Luna were added from the bundled catalog at `openai/codex@d63a9b83`
//! (2026-10-06); GPT-6.1 Terra from `openai/codex@126a0ee9` (2026-10-27);
//! GPT-6.2-Sol and GPT-6.2-Astra from `openai/codex@6c0cee50` (2026-11-17);
//! GPT-6.3-Astra from `openai/codex@219674a3` (2026-12-11); GPT-Reserve from
//! the live catalog served to Codex CLI 0.179.0 (2026-12-18), which the
//! bundled catalog does not list. Unknown slugs round-trip through [`CodexModel::Custom`].

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A model slug accepted by the Codex CLI and app-server.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CodexModel {
    /// GPT-6.3-Astra (`gpt-6.3-astra`) — the catalog's most capable model
    /// (272k context). Availability depends on the server/account.
    Gpt63Astra,
    /// GPT-6.2-Sol (`gpt-6.2-sol`) — the catalog's fast, go-to model for
    /// coding and everyday work. Availability depends on the server/account.
    Gpt62Sol,
    /// GPT-6.2-Astra (`gpt-6.2-astra`) — previous-generation model for
    /// complex coding and professional work. Availability depends on the
    /// server/account.
    Gpt62Astra,
    /// GPT-6.1 Sol (`gpt-6.1-sol`). Availability depends on the server/account.
    Gpt61Sol,
    /// GPT-6.1 Terra (`gpt-6.1-terra`). Availability depends on the
    /// server/account.
    Gpt61Terra,
    /// GPT-6-Astra (`gpt-6-astra`) — first GPT-6-family model in the
    /// catalog (272k context). Live-probed 2026-09-04: the backend
    /// recognizes the slug but rejects it for ChatGPT-plan auth
    /// ("not supported when using Codex with a ChatGPT account").
    Gpt6Astra,
    /// GPT-6-Sol (`gpt-6-sol`). Availability depends on the server/account.
    Gpt6Sol,
    /// GPT-6-Luna (`gpt-6-luna`). Availability depends on the server/account.
    Gpt6Luna,
    /// Daybreak Blue (`gpt-daybreak-blue-latest`) — the cyber-access
    /// program models (see `CyberAccessProgram`); server-side gated.
    DaybreakBlue,
    /// Daybreak Red (`gpt-daybreak-red-latest`) — cyber-access program,
    /// 372k context; server-side gated.
    DaybreakRed,
    /// GPT-Reserve (`gpt-reserve`) — hidden from the picker and gated by
    /// the cyber-access program (enrollment required); server-side only.
    GptReserve,
    /// GPT-5.6-Sol (`gpt-5.6-sol`).
    Gpt56Sol,
    /// GPT-5.6-Terra (`gpt-5.6-terra`).
    Gpt56Terra,
    /// GPT-5.6-Luna (`gpt-5.6-luna`).
    Gpt56Luna,
    /// GPT-5.5 (`gpt-5.5`).
    Gpt55,
    /// GPT-5.4 (`gpt-5.4`).
    Gpt54,
    /// GPT-5.4-Mini (`gpt-5.4-mini`).
    Gpt54Mini,
    /// GPT-5.2 (`gpt-5.2`).
    Gpt52,
    /// Codex Auto Review (`codex-auto-review`) — hidden from the picker but
    /// accepted by the API.
    CodexAutoReview,
    /// A model slug not yet known to this version of the crate. Passed
    /// through verbatim.
    Custom(String),
}

impl CodexModel {
    /// The slug to pass to `codex -m` / `ThreadStartParams.model`.
    pub fn cli_arg(&self) -> &str {
        match self {
            Self::Gpt63Astra => "gpt-6.3-astra",
            Self::Gpt62Sol => "gpt-6.2-sol",
            Self::Gpt62Astra => "gpt-6.2-astra",
            Self::Gpt61Sol => "gpt-6.1-sol",
            Self::Gpt61Terra => "gpt-6.1-terra",
            Self::Gpt6Astra => "gpt-6-astra",
            Self::Gpt6Sol => "gpt-6-sol",
            Self::Gpt6Luna => "gpt-6-luna",
            Self::DaybreakBlue => "gpt-daybreak-blue-latest",
            Self::DaybreakRed => "gpt-daybreak-red-latest",
            Self::GptReserve => "gpt-reserve",
            Self::Gpt56Sol => "gpt-5.6-sol",
            Self::Gpt56Terra => "gpt-5.6-terra",
            Self::Gpt56Luna => "gpt-5.6-luna",
            Self::Gpt55 => "gpt-5.5",
            Self::Gpt54 => "gpt-5.4",
            Self::Gpt54Mini => "gpt-5.4-mini",
            Self::Gpt52 => "gpt-5.2",
            Self::CodexAutoReview => "codex-auto-review",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// Alias for [`cli_arg`](Self::cli_arg), matching the crate's string-enum
    /// convention.
    pub fn as_str(&self) -> &str {
        self.cli_arg()
    }

    /// Human-friendly display name, matching the catalog's `display_name`.
    pub fn display_name(&self) -> &str {
        match self {
            Self::Gpt63Astra => "GPT-6.3-Astra",
            Self::Gpt62Sol => "GPT-6.2-Sol",
            Self::Gpt62Astra => "GPT-6.2-Astra",
            Self::Gpt61Sol => "GPT-6.1-Sol",
            Self::Gpt61Terra => "GPT-6.1 Terra",
            Self::Gpt6Astra => "GPT-6-Astra",
            Self::Gpt6Sol => "GPT-6-Sol",
            Self::Gpt6Luna => "GPT-6-Luna",
            Self::DaybreakBlue => "Daybreak Blue",
            Self::DaybreakRed => "Daybreak Red",
            Self::GptReserve => "GPT-Reserve",
            Self::Gpt56Sol => "GPT-5.6-Sol",
            Self::Gpt56Terra => "GPT-5.6-Terra",
            Self::Gpt56Luna => "GPT-5.6-Luna",
            Self::Gpt55 => "GPT-5.5",
            Self::Gpt54 => "GPT-5.4",
            Self::Gpt54Mini => "GPT-5.4-Mini",
            Self::Gpt52 => "GPT-5.2",
            Self::CodexAutoReview => "Codex Auto Review",
            Self::Custom(s) => s.as_str(),
        }
    }

    /// Every model known to this version of the crate.
    pub fn known() -> &'static [CodexModel] {
        &[
            Self::Gpt63Astra,
            Self::Gpt62Sol,
            Self::Gpt62Astra,
            Self::Gpt61Sol,
            Self::Gpt61Terra,
            Self::Gpt6Astra,
            Self::Gpt6Sol,
            Self::Gpt6Luna,
            Self::DaybreakBlue,
            Self::DaybreakRed,
            Self::GptReserve,
            Self::Gpt56Sol,
            Self::Gpt56Terra,
            Self::Gpt56Luna,
            Self::Gpt55,
            Self::Gpt54,
            Self::Gpt54Mini,
            Self::Gpt52,
            Self::CodexAutoReview,
        ]
    }
}

impl fmt::Display for CodexModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.cli_arg())
    }
}

impl From<&str> for CodexModel {
    fn from(s: &str) -> Self {
        match s {
            "gpt-6.3-astra" => Self::Gpt63Astra,
            "gpt-6.2-sol" => Self::Gpt62Sol,
            "gpt-6.2-astra" => Self::Gpt62Astra,
            "gpt-6.1-sol" => Self::Gpt61Sol,
            "gpt-6.1-terra" => Self::Gpt61Terra,
            "gpt-6-astra" => Self::Gpt6Astra,
            "gpt-6-sol" => Self::Gpt6Sol,
            "gpt-6-luna" => Self::Gpt6Luna,
            "gpt-daybreak-blue-latest" => Self::DaybreakBlue,
            "gpt-daybreak-red-latest" => Self::DaybreakRed,
            "gpt-reserve" => Self::GptReserve,
            "gpt-5.6-sol" => Self::Gpt56Sol,
            "gpt-5.6-terra" => Self::Gpt56Terra,
            "gpt-5.6-luna" => Self::Gpt56Luna,
            "gpt-5.5" => Self::Gpt55,
            "gpt-5.4" => Self::Gpt54,
            "gpt-5.4-mini" => Self::Gpt54Mini,
            "gpt-5.2" => Self::Gpt52,
            "codex-auto-review" => Self::CodexAutoReview,
            other => Self::Custom(other.to_string()),
        }
    }
}

impl From<CodexModel> for String {
    fn from(model: CodexModel) -> Self {
        model.cli_arg().to_string()
    }
}

impl Serialize for CodexModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.cli_arg())
    }
}

impl<'de> Deserialize<'de> for CodexModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from(s.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::CodexModel;

    #[test]
    fn test_gpt61_sol_catalog_and_wire_round_trip() {
        let model = CodexModel::from("gpt-6.1-sol");
        assert_eq!(model, CodexModel::Gpt61Sol);
        assert!(CodexModel::known().contains(&model));
        assert_eq!(model.display_name(), "GPT-6.1-Sol");
        assert_eq!(model.to_string(), "gpt-6.1-sol");
        let json = serde_json::to_string(&model).unwrap();
        assert_eq!(json, "\"gpt-6.1-sol\"");
        assert_eq!(serde_json::from_str::<CodexModel>(&json).unwrap(), model);
        let slug: String = model.into();
        assert_eq!(slug, "gpt-6.1-sol");
    }

    #[test]
    fn test_gpt6_family_catalog_entries() {
        for (slug, model, label) in [
            ("gpt-6-sol", CodexModel::Gpt6Sol, "GPT-6-Sol"),
            ("gpt-6-luna", CodexModel::Gpt6Luna, "GPT-6-Luna"),
            ("gpt-6.1-terra", CodexModel::Gpt61Terra, "GPT-6.1 Terra"),
            ("gpt-6.2-sol", CodexModel::Gpt62Sol, "GPT-6.2-Sol"),
            ("gpt-6.2-astra", CodexModel::Gpt62Astra, "GPT-6.2-Astra"),
            ("gpt-6.3-astra", CodexModel::Gpt63Astra, "GPT-6.3-Astra"),
        ] {
            assert_eq!(CodexModel::from(slug), model);
            assert!(CodexModel::known().contains(&model));
            assert_eq!(model.display_name(), label);
            let json = serde_json::to_string(&model).unwrap();
            assert_eq!(json, format!("\"{slug}\""));
            assert_eq!(serde_json::from_str::<CodexModel>(&json).unwrap(), model);
        }
    }

    #[test]
    fn test_gpt_reserve_live_catalog_entry() {
        let model = CodexModel::from("gpt-reserve");
        assert_eq!(model, CodexModel::GptReserve);
        assert!(CodexModel::known().contains(&model));
        assert_eq!(model.display_name(), "GPT-Reserve");
        let json = serde_json::to_string(&model).unwrap();
        assert_eq!(json, "\"gpt-reserve\"");
        assert_eq!(serde_json::from_str::<CodexModel>(&json).unwrap(), model);
    }

    #[test]
    fn test_cli_arg_round_trip() {
        for model in CodexModel::known() {
            assert_eq!(&CodexModel::from(model.cli_arg()), model);
        }
        assert_eq!(
            CodexModel::from("gpt-9-experimental"),
            CodexModel::Custom("gpt-9-experimental".to_string())
        );
    }

    #[test]
    fn test_into_string_matches_cli_arg() {
        let s: String = CodexModel::Gpt56Sol.into();
        assert_eq!(s, "gpt-5.6-sol");
    }

    #[test]
    fn test_converts_into_thread_start_model_field() {
        // ThreadStartParams.model is Option<String>; the enum feeds it via Into.
        let model: Option<String> = Some(CodexModel::Gpt55.into());
        assert_eq!(model.as_deref(), Some("gpt-5.5"));
    }

    #[test]
    fn test_serde_round_trip() {
        let json = serde_json::to_string(&CodexModel::Gpt54Mini).unwrap();
        assert_eq!(json, "\"gpt-5.4-mini\"");
        let back: CodexModel = serde_json::from_str(&json).unwrap();
        assert_eq!(back, CodexModel::Gpt54Mini);
    }
}
