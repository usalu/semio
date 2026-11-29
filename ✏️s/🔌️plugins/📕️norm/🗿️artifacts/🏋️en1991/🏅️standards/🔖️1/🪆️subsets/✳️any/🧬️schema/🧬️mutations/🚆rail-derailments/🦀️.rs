//! 🚆 RailDerailment mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️insert-rail-derailment/🦀️.rs"]
pub mod insert_rail_derailment;
#[path = "../⚙️remove-rail-derailment/🦀️.rs"]
pub mod remove_rail_derailment;
#[path = "../⚙️change-rail-derailment-offset/🦀️.rs"]
pub mod change_rail_derailment_offset;
#[path = "../⚙️change-rail-derailment-loaded-length/🦀️.rs"]
pub mod change_rail_derailment_loaded_length;
#[path = "../⚙️change-rail-derailment-assumed-line-load/🦀️.rs"]
pub mod change_rail_derailment_assumed_line_load;
#[path = "../🛤️change-rail-derailment-situation/🦀️.rs"]
pub mod change_rail_derailment_situation;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the rail derailments mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RailDerailmentsMutation {
    ChangeRailDerailmentSituation(change_rail_derailment_situation::ChangeRailDerailmentSituation),
    ChangeRailDerailmentOffset(change_rail_derailment_offset::ChangeRailDerailmentOffset),
    ChangeRailDerailmentLoadedLength(change_rail_derailment_loaded_length::ChangeRailDerailmentLoadedLength),
    ChangeRailDerailmentAssumedLineLoad(change_rail_derailment_assumed_line_load::ChangeRailDerailmentAssumedLineLoad),
    InsertRailDerailment(insert_rail_derailment::InsertRailDerailment),
    RemoveRailDerailment(remove_rail_derailment::RemoveRailDerailment),
}
