//! 🧰️ Airtight installed connection detail cases from DIN 4108-7.

use semio_s_plugin_norm_compliance::design_case::{CaseCatalogue, CaseEntry, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult};
use std::sync::OnceLock;

#[path = "🔌️penetration/🦀️.rs"]
mod penetration;
#[path = "🪟️window/🦀️.rs"]
mod window;

/// 🔌️ Assessment catalogue for documented airtight connections.
pub struct ConnectionCases;

impl ConnectionCases {
    /// 📋️ Return whether this case belongs to the airtight connection catalogue.
    pub fn contains(id: &str) -> bool { matches!(id, penetration::ENTRY | window::ENTRY) }
}

impl CaseCatalogue for ConnectionCases {
    fn entries() -> Vec<CaseEntry> {
        let mut entries = window::WindowRevealCases::entries();
        entries.extend(penetration::PenetrationCases::entries());
        entries
    }

    fn vocabulary() -> &'static [InputSpec] {
        static SPECS: OnceLock<Vec<InputSpec>> = OnceLock::new();
        SPECS.get_or_init(|| window::WindowRevealCases::vocabulary().iter().chain(penetration::PenetrationCases::vocabulary()).copied().collect())
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        match entry.id {
            penetration::ENTRY => penetration::PenetrationCases::evaluate(entry, annex, case),
            window::ENTRY => window::WindowRevealCases::evaluate(entry, annex, case),
            _ => Vec::new(),
        }
    }
}
