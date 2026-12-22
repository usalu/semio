//! 🧲️ `toggleSnap`: switches one snap kind (`endpoint`, `midpoint`, `face`, `extension`, ...) off or on again, as the choice `snap.<kind>` of the app config: it holds for every window,
//! survives a restart and never touches the model.

use crate::editor::bim::gestures::snaps_off;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::SnapKind;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation, Replace};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[value(default)]
#[dsl(keyword = "toggle-snap")]
pub struct ToggleSnap {
    pub kind: String,
}

/// 🎚️ The config with the snap kind `key` switched over; none for a kind that does not exist.
pub fn toggled(config: &BimConfig, key: &str) -> Option<BimConfig> {
    let kind = SnapKind::of_key(key)?;
    let off = snaps_off(&config.entries()) & kind.bit() != 0;
    Some(config.choosing("snap", key, if off { "" } else { "off" }))
}

pub fn handle(payload: &ToggleSnap, _doc: &ArtifactView<'_, ModelSnapshot>, cfg: &ConfigView<'_, BimConfig>, _ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    Ok(toggled(cfg.snapshot, &payload.kind).map_or_else(Emit::default, |config| Emit::config(vec![BimConfigMutation::Replace(Replace { config })])))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
