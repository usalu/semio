//! 🌬 EN 1991 wind face coefficients mutation leaves: wind face c d, wind face c pe1, wind face c pe10 and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌬️change-wind-face-zone/🦀️.rs"]
pub mod change_wind_face_zone;
#[path = "../🌬️change-wind-face-c-pe10/🦀️.rs"]
pub mod change_wind_face_c_pe10;
#[path = "../🌬️change-wind-face-c-pe1/🦀️.rs"]
pub mod change_wind_face_c_pe1;
#[path = "../🌬️change-wind-face-c-pi/🦀️.rs"]
pub mod change_wind_face_c_pi;
#[path = "../🌬️change-wind-face-cs/🦀️.rs"]
pub mod change_wind_face_c_s;
#[path = "../🌬️change-wind-face-cd/🦀️.rs"]
pub mod change_wind_face_c_d;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the wind face coefficients mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum WindFaceCoefficientsMutation {
    ChangeWindFaceZone(change_wind_face_zone::ChangeWindFaceZone),
    ChangeWindFaceCPe10(change_wind_face_c_pe10::ChangeWindFaceCPe10),
    ChangeWindFaceCPe1(change_wind_face_c_pe1::ChangeWindFaceCPe1),
    ChangeWindFaceCPi(change_wind_face_c_pi::ChangeWindFaceCPi),
    ChangeWindFaceCS(change_wind_face_c_s::ChangeWindFaceCS),
    ChangeWindFaceCD(change_wind_face_c_d::ChangeWindFaceCD),
}
