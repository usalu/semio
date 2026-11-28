//! 🧱️ EN 1993 plated panel mutation leaves: stiffener eccentricity, patch moment resistance, transverse stiffener inertia and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-stiffener-eccentricity/🦀️.rs"]
pub mod change_plated_stiffener_eccentricity;
#[path = "../🧱️change-plated-patch-moment-resistance/🦀️.rs"]
pub mod change_plated_patch_moment_resistance;
#[path = "../🧱️change-plated-corrugation-projection/🦀️.rs"]
pub mod change_plated_corrugation_projection;
#[path = "../🧱️change-plated-stiffener-flange-width/🦀️.rs"]
pub mod change_plated_stiffener_flange_width;
#[path = "../🧱️change-panel-design-temperature/🦀️.rs"]
pub mod change_panel_design_temperature;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-stiffener-eccentricity` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedEccentricityMutation {
    ChangePlatedStiffenerEccentricity(change_plated_stiffener_eccentricity::ChangePlatedStiffenerEccentricity),
    ChangePlatedPatchMomentResistance(change_plated_patch_moment_resistance::ChangePlatedPatchMomentResistance),
    ChangePlatedCorrugationProjection(change_plated_corrugation_projection::ChangePlatedCorrugationProjection),
    ChangePlatedStiffenerFlangeWidth(change_plated_stiffener_flange_width::ChangePlatedStiffenerFlangeWidth),
    ChangePanelDesignTemperature(change_panel_design_temperature::ChangePanelDesignTemperature),
}
//#endregion 🔖️Group
