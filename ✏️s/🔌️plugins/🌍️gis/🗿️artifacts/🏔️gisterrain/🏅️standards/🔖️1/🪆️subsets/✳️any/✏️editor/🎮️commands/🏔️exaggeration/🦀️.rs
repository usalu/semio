//! 🏔️ GIS 3D play app command — vertical exaggeration, the terrain's one editable document property.

use crate::standards::v1::subsets::any::schema::mutations::GisTerrainMutation;
use crate::GisTerrainSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetExaggeration
/// 🎚️ The exaggeration slider's leaf constructor: the ABSOLUTE `change-exaggeration` of the value. A slider press is the
/// framework scrub (design §13.1 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): ticks preview, the release commits
/// ONE transaction, a cancel leaves zero trace — the handler never sees the press.
pub mod set_exaggeration {
    use super::*;
    use semio_plugin::{FaultCode, FaultOrigin};
    use semio_ui_locale::LocalizedLabel;

    pub const OUT_OF_RANGE: &str = "gis.terrain.exaggeration.range";

    /// 🔔️ Registers the range refusal in both supported locales.
    pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&'static str, LocalizedLabel); 1]> = std::sync::LazyLock::new(|| {
            [(OUT_OF_RANGE, LocalizedLabel::native("Choose an exaggeration from 0.5 to 5.", "Wähle eine Überhöhung von 0,5 bis 5."))]
        });
        NOTICES.as_slice()
    }

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "exaggeration")]
    pub struct SetExaggeration {
        pub exaggeration: f64,
    }

    pub fn handle(payload: &SetExaggeration, _doc: &ArtifactView<'_, GisTerrainSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<GisTerrainMutation, NoConfigMutation>, Fault> {
        use crate::mutations::change_exaggeration::ChangeExaggeration;
        if !crate::schema::snapshot::exaggeration_in_range(payload.exaggeration) {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new(OUT_OF_RANGE), "Choose an exaggeration from 0.5 to 5."));
        }
        Ok(Emit::mutations(vec![GisTerrainMutation::ChangeExaggeration(ChangeExaggeration { new_exaggeration: payload.exaggeration })]))
    }
}
//#endregion 🔖️SetExaggeration

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
