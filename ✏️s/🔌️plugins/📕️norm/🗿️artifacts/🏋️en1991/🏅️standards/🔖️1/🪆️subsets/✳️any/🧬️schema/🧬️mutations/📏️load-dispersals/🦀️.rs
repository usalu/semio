//! 📏 EN 1991 load dispersals mutation leaves: load dispersal, load dispersal pavement thickness, load dispersal slab thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-load-dispersal-wheel-length/🦀️.rs"]
pub mod change_load_dispersal_wheel_length;
#[path = "../📏️change-load-dispersal-wheel-width/🦀️.rs"]
pub mod change_load_dispersal_wheel_width;
#[path = "../📏️change-load-dispersal-paving-thickness/🦀️.rs"]
pub mod change_load_dispersal_paving_thickness;
#[path = "../📏️change-load-dispersal-slab-thickness/🦀️.rs"]
pub mod change_load_dispersal_slab_thickness;
#[path = "../📏️insert-load-dispersal/🦀️.rs"]
pub mod insert_load_dispersal;
#[path = "../📏️remove-load-dispersal/🦀️.rs"]
pub mod remove_load_dispersal;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the load dispersals mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum LoadDispersalsMutation {
    ChangeLoadDispersalWheelLength(change_load_dispersal_wheel_length::ChangeLoadDispersalWheelLength),
    ChangeLoadDispersalWheelWidth(change_load_dispersal_wheel_width::ChangeLoadDispersalWheelWidth),
    ChangeLoadDispersalPavingThickness(change_load_dispersal_paving_thickness::ChangeLoadDispersalPavingThickness),
    ChangeLoadDispersalSlabThickness(change_load_dispersal_slab_thickness::ChangeLoadDispersalSlabThickness),
    InsertLoadDispersal(insert_load_dispersal::InsertLoadDispersal),
    RemoveLoadDispersal(remove_load_dispersal::RemoveLoadDispersal),
}
