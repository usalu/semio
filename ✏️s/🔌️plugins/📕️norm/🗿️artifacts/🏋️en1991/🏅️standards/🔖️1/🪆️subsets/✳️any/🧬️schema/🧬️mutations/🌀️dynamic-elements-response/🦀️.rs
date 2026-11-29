//! 🌀 EN 1991 dynamic elements response mutation leaves: dynamic assumed cscd, dynamic element strouhal, dynamic mass per length.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌀️change-dynamic-mass-per-length/🦀️.rs"]
pub mod change_dynamic_mass_per_length;
#[path = "../🌀️change-dynamic-element-strouhal/🦀️.rs"]
pub mod change_dynamic_element_strouhal;
#[path = "../🌀️change-dynamic-assumed-cscd/🦀️.rs"]
pub mod change_dynamic_assumed_cscd;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the dynamic response mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum DynamicResponseMutation {
    ChangeDynamicMassPerLength(change_dynamic_mass_per_length::ChangeDynamicMassPerLength),
    ChangeDynamicElementStrouhal(change_dynamic_element_strouhal::ChangeDynamicElementStrouhal),
    ChangeDynamicAssumedCscd(change_dynamic_assumed_cscd::ChangeDynamicAssumedCscd),
}
