//! 🏠 EN 1991 roof surfaces mutation leaves: roof surface extent, roof surface face, roof surface pitch deg and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏠️change-roof-surface-face/🦀️.rs"]
pub mod change_roof_surface_face;
#[path = "../🏠️change-roof-surface-shape/🦀️.rs"]
pub mod change_roof_surface_shape;
#[path = "../🏠️change-roof-surface-pitch-deg/🦀️.rs"]
pub mod change_roof_surface_pitch_deg;
#[path = "../🏠️change-roof-surface-extent/🦀️.rs"]
pub mod change_roof_surface_extent;
#[path = "../🏠️insert-roof-surface/🦀️.rs"]
pub mod insert_roof_surface;
#[path = "../🏠️remove-roof-surface/🦀️.rs"]
pub mod remove_roof_surface;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the roof surfaces mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RoofSurfacesMutation {
    ChangeRoofSurfaceFace(change_roof_surface_face::ChangeRoofSurfaceFace),
    ChangeRoofSurfaceShape(change_roof_surface_shape::ChangeRoofSurfaceShape),
    ChangeRoofSurfacePitchDeg(change_roof_surface_pitch_deg::ChangeRoofSurfacePitchDeg),
    ChangeRoofSurfaceExtent(change_roof_surface_extent::ChangeRoofSurfaceExtent),
    InsertRoofSurface(insert_roof_surface::InsertRoofSurface),
    RemoveRoofSurface(remove_roof_surface::RemoveRoofSurface),
}
