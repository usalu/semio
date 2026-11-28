//! ⏳ FatigueStress mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-fatigue-stress-relief/🦀️.rs"]
pub mod change_fatigue_stress_relief;
#[path = "../🧱️change-fatigue-stress-min-case-id/🦀️.rs"]
pub mod change_fatigue_stress_min_case_id;
#[path = "../🧱️change-fatigue-stress-max-case-id/🦀️.rs"]
pub mod change_fatigue_stress_max_case_id;
#[path = "../🧱️change-fatigue-stress-detail-id/🦀️.rs"]
pub mod change_fatigue_stress_detail_id;
#[path = "../🧱️change-fatigue-stress-cycles/🦀️.rs"]
pub mod change_fatigue_stress_cycles;
#[path = "../🧱️change-fatigue-stress-thickness/🦀️.rs"]
pub mod change_fatigue_stress_thickness;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_fatigue_stresses_2::{change_fatigue_stress_concentration, change_fatigue_stress_fibre_y, change_fatigue_stress_fibre_z, insert_fatigue_stress, remove_fatigue_stress};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `⏳fatigue-stresses` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FatigueStressesMutation {
    ChangeFatigueStressRelief(change_fatigue_stress_relief::ChangeFatigueStressRelief),
    ChangeFatigueStressMinCaseId(change_fatigue_stress_min_case_id::ChangeFatigueStressMinCaseId),
    ChangeFatigueStressMaxCaseId(change_fatigue_stress_max_case_id::ChangeFatigueStressMaxCaseId),
    ChangeFatigueStressDetailId(change_fatigue_stress_detail_id::ChangeFatigueStressDetailId),
    ChangeFatigueStressCycles(change_fatigue_stress_cycles::ChangeFatigueStressCycles),
    ChangeFatigueStressThickness(change_fatigue_stress_thickness::ChangeFatigueStressThickness),
}
//#endregion 🔖️Group
