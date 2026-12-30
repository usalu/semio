//! 🧱️ EN 1998 diaphragms core mutation leaves: building id, storey id, material.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-diaphragm-building-id/🦀️.rs"]
pub mod change_diaphragm_building_id;
#[path = "../✏️change-diaphragm-storey-id/🦀️.rs"]
pub mod change_diaphragm_storey_id;
#[path = "../✏️change-diaphragm-material/🦀️.rs"]
pub mod change_diaphragm_material;
#[path = "../✏️change-diaphragm-thickness-m/🦀️.rs"]
pub mod change_diaphragm_thickness_m;
#[path = "../➕️insert-diaphragm/🦀️.rs"]
pub mod insert_diaphragm;
#[path = "../➖️remove-diaphragm/🦀️.rs"]
pub mod remove_diaphragm;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the diaphragms core mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum DiaphragmsCoreMutation {
    ChangeDiaphragmBuildingId(change_diaphragm_building_id::ChangeDiaphragmBuildingId),
    ChangeDiaphragmStoreyId(change_diaphragm_storey_id::ChangeDiaphragmStoreyId),
    ChangeDiaphragmMaterial(change_diaphragm_material::ChangeDiaphragmMaterial),
    ChangeDiaphragmThicknessM(change_diaphragm_thickness_m::ChangeDiaphragmThicknessM),
    InsertDiaphragm(insert_diaphragm::InsertDiaphragm),
    RemoveDiaphragm(remove_diaphragm::RemoveDiaphragm),
}
