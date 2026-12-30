//! 0️⃣ The site entries where 0 can be a true value, and the statements a document makes about them.

use super::En1998Snapshot;
use semio_framework_value::{DslValue, ToValue};
use semio_s_plugin_norm_compliance::{AnnexChoice, StatedZero, ZeroPath};

/// 🗺️ The plateau acceleration of the German annex, 0 in seismic zone 0.
const fn plateau(used: bool) -> ZeroPath {
    ZeroPath { template: "site.sApR", member: None, used, hint: ("the source that places the site in zone 0, such as the seismic zone map or the zone entry of the municipality", "die Quelle, nach der der Standort in Zone 0 liegt, etwa die Karte der Erdbebenzonen oder die Zonenangabe der Gemeinde") }
}

/// 🗺️ The reference ground acceleration of the other annexes, 0 where the national map gives none.
const fn ground(used: bool) -> ZeroPath {
    ZeroPath { template: "site.aGr", member: None, used, hint: ("the source that gives no seismic action for the site, such as the national seismic zone map", "die Quelle, nach der am Standort keine Erdbebeneinwirkung anzusetzen ist, etwa die nationale Karte der Erdbebenzonen") }
}

const DE_PATHS: &[ZeroPath] = &[plateau(true), ground(false)];
const EN_PATHS: &[ZeroPath] = &[plateau(false), ground(true)];

/// 🧭️ Where 0 can be true under `annex`; the acceleration the annex does not read is accepted but unused.
pub fn zero_paths(annex: AnnexChoice) -> &'static [ZeroPath] {
    if matches!(annex, AnnexChoice::De) { DE_PATHS } else { EN_PATHS }
}

impl En1998Snapshot {
    /// 0️⃣ The stated zeros of the document, sorted by path.
    pub fn stated(&self) -> &[StatedZero] {
        self.stated_zeros.as_deref().unwrap_or_default()
    }

    /// 🌳️ The entries [`zero_paths`] names, at their document paths.
    pub fn zero_entries(&self) -> DslValue {
        DslValue::Object(vec![("site".to_owned(), DslValue::Object(vec![("sApR".to_owned(), self.site.s_ap_r.to_value()), ("aGr".to_owned(), self.site.a_gr.to_value())]))])
    }

    /// 🚫️ Why this document cannot be imported: a list of stated zeros that is not in its one written form.
    pub fn import_refusal(&self) -> Option<semio_s_plugin_norm_compliance::LocalizedCopy> {
        semio_s_plugin_norm_compliance::statements_refusal(self.stated_zeros.as_deref())
    }
}
