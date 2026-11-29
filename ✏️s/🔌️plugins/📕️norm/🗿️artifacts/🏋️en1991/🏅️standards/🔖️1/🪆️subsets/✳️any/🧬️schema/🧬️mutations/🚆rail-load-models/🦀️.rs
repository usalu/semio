//! 🚆 EN 1991 rail load-model mutation leaves (EN 1991-2 §6).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚆change-rail-alpha/🦀️.rs"]
pub mod change_rail_alpha;
#[path = "../🚆change-assumed-rail-lm71/🦀️.rs"]
pub mod change_assumed_rail_lm71;
#[path = "../🚆change-assumed-rail-lm71-udl/🦀️.rs"]
pub mod change_assumed_rail_lm71_udl;
#[path = "../🚆change-assumed-rail-sw0/🦀️.rs"]
pub mod change_assumed_rail_sw0;
#[path = "../🚆change-assumed-rail-sw2/🦀️.rs"]
pub mod change_assumed_rail_sw2;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the rail load models mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RailLoadModelsMutation {
    ChangeRailAlpha(change_rail_alpha::ChangeRailAlpha),
    ChangeAssumedRailLm71(change_assumed_rail_lm71::ChangeAssumedRailLm71),
    ChangeAssumedRailLm71Udl(change_assumed_rail_lm71_udl::ChangeAssumedRailLm71Udl),
    ChangeAssumedRailSw0(change_assumed_rail_sw0::ChangeAssumedRailSw0),
    ChangeAssumedRailSw2(change_assumed_rail_sw2::ChangeAssumedRailSw2),
}
