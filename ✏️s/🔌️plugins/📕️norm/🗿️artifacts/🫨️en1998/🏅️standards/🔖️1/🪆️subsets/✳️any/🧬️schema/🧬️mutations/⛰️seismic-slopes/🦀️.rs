//! ⛰️ EN 1998 seismic slope mutation leaves: geometry, strength, amplification and the slip circle.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📍️change-seismic-slope-circle-radius/🦀️.rs"]
pub mod change_seismic_slope_circle_radius;
#[path = "../📍️change-seismic-slope-circle-centre-z/🦀️.rs"]
pub mod change_seismic_slope_circle_centre_z;
#[path = "../📍️change-seismic-slope-circle-centre-x/🦀️.rs"]
pub mod change_seismic_slope_circle_centre_x;
#[path = "../📍️change-seismic-slope-topographic-factor/🦀️.rs"]
pub mod change_seismic_slope_topographic_factor;
#[path = "../📍️change-seismic-slope-cohesion/🦀️.rs"]
pub mod change_seismic_slope_cohesion;
#[path = "../📍️change-seismic-slope-friction-angle/🦀️.rs"]
pub mod change_seismic_slope_friction_angle;
#[path = "../📍️change-seismic-slope-angle/🦀️.rs"]
pub mod change_seismic_slope_angle;
#[path = "../📍️change-seismic-slope-height/🦀️.rs"]
pub mod change_seismic_slope_height;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the seismic slopes mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SeismicSlopesMutation {
    ChangeSeismicSlopeCircleRadius(change_seismic_slope_circle_radius::ChangeSeismicSlopeCircleRadius),
    ChangeSeismicSlopeCircleCentreZ(change_seismic_slope_circle_centre_z::ChangeSeismicSlopeCircleCentreZ),
    ChangeSeismicSlopeCircleCentreX(change_seismic_slope_circle_centre_x::ChangeSeismicSlopeCircleCentreX),
    ChangeSeismicSlopeTopographicFactor(change_seismic_slope_topographic_factor::ChangeSeismicSlopeTopographicFactor),
    ChangeSeismicSlopeCohesion(change_seismic_slope_cohesion::ChangeSeismicSlopeCohesion),
    ChangeSeismicSlopeFrictionAngle(change_seismic_slope_friction_angle::ChangeSeismicSlopeFrictionAngle),
    ChangeSeismicSlopeAngle(change_seismic_slope_angle::ChangeSeismicSlopeAngle),
    ChangeSeismicSlopeHeight(change_seismic_slope_height::ChangeSeismicSlopeHeight),
}
