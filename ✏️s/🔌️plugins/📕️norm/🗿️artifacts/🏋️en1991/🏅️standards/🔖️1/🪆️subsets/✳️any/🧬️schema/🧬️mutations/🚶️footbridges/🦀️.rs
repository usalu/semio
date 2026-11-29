//! 🚶 EN 1991 footbridges mutation leaves: footbridge, footbridge deck width, footbridge loaded length and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚶️change-footbridge-loaded-length/🦀️.rs"]
pub mod change_footbridge_loaded_length;
#[path = "../🚶️change-footbridge-deck-width/🦀️.rs"]
pub mod change_footbridge_deck_width;
#[path = "../🚶️change-footbridge-natural-frequency/🦀️.rs"]
pub mod change_footbridge_natural_frequency;
#[path = "../🚶️change-footbridge-assumed-service-axle/🦀️.rs"]
pub mod change_footbridge_assumed_service_axle;
#[path = "../🚶️insert-footbridge/🦀️.rs"]
pub mod insert_footbridge;
#[path = "../🚶️remove-footbridge/🦀️.rs"]
pub mod remove_footbridge;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the footbridges mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum FootbridgesMutation {
    ChangeFootbridgeLoadedLength(change_footbridge_loaded_length::ChangeFootbridgeLoadedLength),
    ChangeFootbridgeDeckWidth(change_footbridge_deck_width::ChangeFootbridgeDeckWidth),
    ChangeFootbridgeNaturalFrequency(change_footbridge_natural_frequency::ChangeFootbridgeNaturalFrequency),
    ChangeFootbridgeAssumedServiceAxle(change_footbridge_assumed_service_axle::ChangeFootbridgeAssumedServiceAxle),
    InsertFootbridge(insert_footbridge::InsertFootbridge),
    RemoveFootbridge(remove_footbridge::RemoveFootbridge),
}
