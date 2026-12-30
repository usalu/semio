//! 🪜️ EN 1998 building lifecycle mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-elevation-regular/🦀️.rs"]
pub mod change_elevation_regular;
#[path = "../⚖️change-storey-permanent-gk-n/🦀️.rs"]
pub mod change_storey_permanent_gk_n;
#[path = "../💪️change-system-v-rd-n/🦀️.rs"]
pub mod change_system_v_rd_n;
#[path = "../➕️insert-building/🦀️.rs"]
pub mod insert_building;
#[path = "../➖️remove-building/🦀️.rs"]
pub mod remove_building;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings lifecycle mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsLifecycleMutation {
    InsertBuilding(insert_building::InsertBuilding),
    RemoveBuilding(remove_building::RemoveBuilding),
    ChangeSystemVRdN(change_system_v_rd_n::ChangeSystemVRdN),
    ChangeStoreyPermanentGkN(change_storey_permanent_gk_n::ChangeStoreyPermanentGkN),
    ChangeElevationRegular(change_elevation_regular::ChangeElevationRegular),
}
