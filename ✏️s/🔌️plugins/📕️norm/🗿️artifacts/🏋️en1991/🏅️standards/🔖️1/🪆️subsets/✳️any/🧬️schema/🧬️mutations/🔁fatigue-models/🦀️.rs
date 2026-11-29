//! 🔁 FatigueModel mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️change-fatigue-model-assumed-udl/🦀️.rs"]
pub mod change_fatigue_model_assumed_udl;
#[path = "../⚙️change-fatigue-model-assumed-axle-load/🦀️.rs"]
pub mod change_fatigue_model_assumed_axle_load;
#[path = "../⚙️insert-fatigue-model/🦀️.rs"]
pub mod insert_fatigue_model;
#[path = "../⚙️remove-fatigue-model/🦀️.rs"]
pub mod remove_fatigue_model;
#[path = "../🏗️change-fatigue-model-lane/🦀️.rs"]
pub mod change_fatigue_model_lane;
#[path = "../🛤️change-fatigue-model-model/🦀️.rs"]
pub mod change_fatigue_model_model;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the fatigue models mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum FatigueModelsMutation {
    ChangeFatigueModelLane(change_fatigue_model_lane::ChangeFatigueModelLane),
    ChangeFatigueModelModel(change_fatigue_model_model::ChangeFatigueModelModel),
    ChangeFatigueModelAssumedUdl(change_fatigue_model_assumed_udl::ChangeFatigueModelAssumedUdl),
    ChangeFatigueModelAssumedAxleLoad(change_fatigue_model_assumed_axle_load::ChangeFatigueModelAssumedAxleLoad),
    InsertFatigueModel(insert_fatigue_model::InsertFatigueModel),
    RemoveFatigueModel(remove_fatigue_model::RemoveFatigueModel),
}
