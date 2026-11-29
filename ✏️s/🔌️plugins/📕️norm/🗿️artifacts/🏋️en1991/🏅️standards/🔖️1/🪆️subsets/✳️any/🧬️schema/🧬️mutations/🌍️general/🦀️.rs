//! 🌍️ EN 1991 general mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚗change-accidental-assumed-force/🦀️.rs"]
pub mod change_accidental_assumed_force;
#[path = "../🌍change-annex/🦀️.rs"]
pub mod change_annex;
#[path = "../💨change-depth/🦀️.rs"]
pub mod change_depth;
#[path = "../🧱change-height/🦀️.rs"]
pub mod change_height;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_general_more::{change_storey_count, change_structure_kind, change_width, insert_accidental_case, remove_accidental_case};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the general mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum GeneralMutation {
    ChangeAnnex(change_annex::ChangeAnnex),
    ChangeHeight(change_height::ChangeHeight),
    ChangeDepth(change_depth::ChangeDepth),
    ChangeAccidentalAssumedForce(change_accidental_assumed_force::ChangeAccidentalAssumedForce),
}
