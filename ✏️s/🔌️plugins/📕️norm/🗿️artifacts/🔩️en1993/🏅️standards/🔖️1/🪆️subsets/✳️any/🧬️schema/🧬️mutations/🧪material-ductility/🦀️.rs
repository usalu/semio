//! 🧪 MaterialDuctility mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-material-ductility-material-id/🦀️.rs"]
pub mod change_material_ductility_material_id;
#[path = "../🧱️change-material-ductility-ultimate-strain/🦀️.rs"]
pub mod change_material_ductility_ultimate_strain;
#[path = "../🧱️change-material-ductility-elongation/🦀️.rs"]
pub mod change_material_ductility_elongation;
#[path = "../➕️insert-material-ductility/🦀️.rs"]
pub mod insert_material_ductility;
#[path = "../➖️remove-material-ductility/🦀️.rs"]
pub mod remove_material_ductility;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧪material-ductility` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MaterialDuctilityMutation {
    InsertMaterialDuctility(insert_material_ductility::InsertMaterialDuctility),
    RemoveMaterialDuctility(remove_material_ductility::RemoveMaterialDuctility),
    ChangeMaterialDuctilityMaterialId(change_material_ductility_material_id::ChangeMaterialDuctilityMaterialId),
    ChangeMaterialDuctilityUltimateStrain(change_material_ductility_ultimate_strain::ChangeMaterialDuctilityUltimateStrain),
    ChangeMaterialDuctilityElongation(change_material_ductility_elongation::ChangeMaterialDuctilityElongation),
}
//#endregion 🔖️Group
