//! 🧵️ EN 1999 weld run mutation leaves: t junction, direction, haz extent.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧵️change-weld-run-t-junction/🦀️.rs"]
pub mod change_weld_run_t_junction;
#[path = "../🧵️change-weld-run-direction/🦀️.rs"]
pub mod change_weld_run_direction;
#[path = "../🧵️change-weld-run-haz-extent/🦀️.rs"]
pub mod change_weld_run_haz_extent;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the weld run process mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum WeldRunProcessMutation {
    ChangeWeldRunTJunction(change_weld_run_t_junction::ChangeWeldRunTJunction),
    ChangeWeldRunDirection(change_weld_run_direction::ChangeWeldRunDirection),
    ChangeWeldRunHazExtent(change_weld_run_haz_extent::ChangeWeldRunHazExtent),
}
