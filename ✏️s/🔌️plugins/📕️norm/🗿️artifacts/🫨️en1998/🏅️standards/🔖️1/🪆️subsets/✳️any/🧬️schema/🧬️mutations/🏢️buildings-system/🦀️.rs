//! 🏢️ EN 1998 buildings mutation leaves: system.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-system-direction/🦀️.rs"]
pub mod change_system_direction;
#[path = "../✏️change-system-system-type/🦀️.rs"]
pub mod change_system_system_type;
#[path = "../✏️change-system-material/🦀️.rs"]
pub mod change_system_material;
#[path = "../✏️change-system-ductility-class/🦀️.rs"]
pub mod change_system_ductility_class;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_buildings_system_more::{change_system_q0, change_system_alpha_u_over_alpha_1, change_system_k_w, insert_system, remove_system};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings system mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsSystemMutation {
    ChangeSystemDirection(change_system_direction::ChangeSystemDirection),
    ChangeSystemSystemType(change_system_system_type::ChangeSystemSystemType),
    ChangeSystemMaterial(change_system_material::ChangeSystemMaterial),
    ChangeSystemDuctilityClass(change_system_ductility_class::ChangeSystemDuctilityClass),
}
