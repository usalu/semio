//! 🌾 EN 1991 bulk solids mutation leaves: bulk solid, bulk solid internal friction.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌾️change-bulk-solid-internal-friction/🦀️.rs"]
pub mod change_bulk_solid_internal_friction;
#[path = "../🌾️insert-bulk-solid/🦀️.rs"]
pub mod insert_bulk_solid;
#[path = "../🌾️remove-bulk-solid/🦀️.rs"]
pub mod remove_bulk_solid;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the bulk solids mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum BulkSolidsMutation {
    ChangeBulkSolidInternalFriction(change_bulk_solid_internal_friction::ChangeBulkSolidInternalFriction),
    InsertBulkSolid(insert_bulk_solid::InsertBulkSolid),
    RemoveBulkSolid(remove_bulk_solid::RemoveBulkSolid),
}
