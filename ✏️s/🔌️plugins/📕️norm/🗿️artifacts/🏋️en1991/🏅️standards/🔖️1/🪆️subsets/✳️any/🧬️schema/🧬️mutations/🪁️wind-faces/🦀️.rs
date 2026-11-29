//! 🪁️ EN 1991 wind faces mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛡️change-wind-face-assumed-wp/🦀️.rs"]
pub mod change_wind_face_assumed_wp;
#[path = "../➕️insert-wind-face/🦀️.rs"]
pub mod insert_wind_face;
#[path = "../➖️remove-wind-face/🦀️.rs"]
pub mod remove_wind_face;
#[path = "../↕️change-wind-face-z/🦀️.rs"]
pub mod change_wind_face_z;
#[path = "../🔲change-wind-face-loaded-area/🦀️.rs"]
pub mod change_wind_face_loaded_area;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the wind faces mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum WindFacesMutation {
    ChangeWindFaceAssumedWp(change_wind_face_assumed_wp::ChangeWindFaceAssumedWp),
    InsertWindFace(insert_wind_face::InsertWindFace),
    RemoveWindFace(remove_wind_face::RemoveWindFace),
    ChangeWindFaceZ(change_wind_face_z::ChangeWindFaceZ),
    ChangeWindFaceLoadedArea(change_wind_face_loaded_area::ChangeWindFaceLoadedArea),
}
