//! 🦴️ EN 1999 transverse stiffener mutation leaves: girder id, position, width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🦴️change-transverse-girder-id/🦀️.rs"]
pub mod change_transverse_girder_id;
#[path = "../🦴️change-transverse-position/🦀️.rs"]
pub mod change_transverse_position;
#[path = "../🦴️change-transverse-width/🦀️.rs"]
pub mod change_transverse_width;
#[path = "../🦴️change-transverse-thickness/🦀️.rs"]
pub mod change_transverse_thickness;
#[path = "../🦴️change-conn-load-eccentricity/🦀️.rs"]
pub mod change_conn_load_eccentricity;
#[path = "../🦴️change-conn-hole-stagger/🦀️.rs"]
pub mod change_conn_hole_stagger;
#[path = "../🦴️change-transverse-sides/🦀️.rs"]
pub mod change_transverse_sides;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the transverse stiffener mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum TransverseStiffenerMutation {
    ChangeTransverseGirderId(change_transverse_girder_id::ChangeTransverseGirderId),
    ChangeTransversePosition(change_transverse_position::ChangeTransversePosition),
    ChangeTransverseWidth(change_transverse_width::ChangeTransverseWidth),
    ChangeTransverseThickness(change_transverse_thickness::ChangeTransverseThickness),
    ChangeConnLoadEccentricity(change_conn_load_eccentricity::ChangeConnLoadEccentricity),
    ChangeConnHoleStagger(change_conn_hole_stagger::ChangeConnHoleStagger),
    ChangeTransverseSides(change_transverse_sides::ChangeTransverseSides),
}
