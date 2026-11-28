//! ⚗️ EN 1993 material mutation leaves: grade, fy, fu and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚗️change-material-grade/🦀️.rs"]
pub mod change_material_grade;
#[path = "../⚗️change-material-fy/🦀️.rs"]
pub mod change_material_fy;
#[path = "../⚗️change-material-fu/🦀️.rs"]
pub mod change_material_fu;
#[path = "../⚗️change-material-e-modulus/🦀️.rs"]
pub mod change_material_e_modulus;
#[path = "../⚗️change-material-g-modulus/🦀️.rs"]
pub mod change_material_g_modulus;
#[path = "../⚗️change-material-subgrade/🦀️.rs"]
pub mod change_material_subgrade;
#[path = "../⚗️change-material-kind/🦀️.rs"]
pub mod change_material_kind;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `⚗️material` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MaterialMutation {
    ChangeMaterialGrade(change_material_grade::ChangeMaterialGrade),
    ChangeMaterialFy(change_material_fy::ChangeMaterialFy),
    ChangeMaterialFu(change_material_fu::ChangeMaterialFu),
    ChangeMaterialEModulus(change_material_e_modulus::ChangeMaterialEModulus),
    ChangeMaterialGModulus(change_material_g_modulus::ChangeMaterialGModulus),
    ChangeMaterialSubgrade(change_material_subgrade::ChangeMaterialSubgrade),
    ChangeMaterialKind(change_material_kind::ChangeMaterialKind),
}
//#endregion 🔖️Group
