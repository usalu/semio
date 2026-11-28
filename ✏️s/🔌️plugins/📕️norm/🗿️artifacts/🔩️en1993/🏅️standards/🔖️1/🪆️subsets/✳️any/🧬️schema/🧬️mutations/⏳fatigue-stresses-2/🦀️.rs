//! (part 2) ⏳ FatigueStress mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-fatigue-stress-concentration/🦀️.rs"]
pub mod change_fatigue_stress_concentration;
#[path = "../🧱️change-fatigue-stress-fibre-y/🦀️.rs"]
pub mod change_fatigue_stress_fibre_y;
#[path = "../🧱️change-fatigue-stress-fibre-z/🦀️.rs"]
pub mod change_fatigue_stress_fibre_z;
#[path = "../➕️insert-fatigue-stress/🦀️.rs"]
pub mod insert_fatigue_stress;
#[path = "../➖️remove-fatigue-stress/🦀️.rs"]
pub mod remove_fatigue_stress;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `⏳fatigue-stresses-2` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FatigueStresses2Mutation {
    InsertFatigueStress(insert_fatigue_stress::InsertFatigueStress),
    RemoveFatigueStress(remove_fatigue_stress::RemoveFatigueStress),
    ChangeFatigueStressConcentration(change_fatigue_stress_concentration::ChangeFatigueStressConcentration),
    ChangeFatigueStressFibreY(change_fatigue_stress_fibre_y::ChangeFatigueStressFibreY),
    ChangeFatigueStressFibreZ(change_fatigue_stress_fibre_z::ChangeFatigueStressFibreZ),
}
//#endregion 🔖️Group
