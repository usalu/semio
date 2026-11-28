//! 🪢️ EN 1993 tension component mutation leaves: thread factor, rod stress area, rod fu.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪢️change-tension-thread-factor/🦀️.rs"]
pub mod change_tension_thread_factor;
#[path = "../🪢️change-tension-rod-stress-area/🦀️.rs"]
pub mod change_tension_rod_stress_area;
#[path = "../🪢️change-tension-rod-fu/🦀️.rs"]
pub mod change_tension_rod_fu;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪢️tension-thread` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum TensionThreadMutation {
    ChangeTensionThreadFactor(change_tension_thread_factor::ChangeTensionThreadFactor),
    ChangeTensionRodStressArea(change_tension_rod_stress_area::ChangeTensionRodStressArea),
    ChangeTensionRodFu(change_tension_rod_fu::ChangeTensionRodFu),
}
//#endregion 🔖️Group
