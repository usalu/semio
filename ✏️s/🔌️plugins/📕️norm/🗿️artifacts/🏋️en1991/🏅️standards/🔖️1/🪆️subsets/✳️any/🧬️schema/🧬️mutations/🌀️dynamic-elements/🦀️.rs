//! 🌀 EN 1991 dynamic elements mutation leaves: dynamic element, dynamic element height, dynamic element width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌀️change-dynamic-element-height/🦀️.rs"]
pub mod change_dynamic_element_height;
#[path = "../🌀️change-dynamic-element-width/🦀️.rs"]
pub mod change_dynamic_element_width;
#[path = "../🌀️change-dynamic-first-frequency/🦀️.rs"]
pub mod change_dynamic_first_frequency;
#[path = "../🌀️change-dynamic-log-decrement/🦀️.rs"]
pub mod change_dynamic_log_decrement;
#[path = "../🌀️insert-dynamic-element/🦀️.rs"]
pub mod insert_dynamic_element;
#[path = "../🌀️remove-dynamic-element/🦀️.rs"]
pub mod remove_dynamic_element;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the dynamic elements mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum DynamicElementsMutation {
    ChangeDynamicElementHeight(change_dynamic_element_height::ChangeDynamicElementHeight),
    ChangeDynamicElementWidth(change_dynamic_element_width::ChangeDynamicElementWidth),
    ChangeDynamicFirstFrequency(change_dynamic_first_frequency::ChangeDynamicFirstFrequency),
    ChangeDynamicLogDecrement(change_dynamic_log_decrement::ChangeDynamicLogDecrement),
    InsertDynamicElement(insert_dynamic_element::InsertDynamicElement),
    RemoveDynamicElement(remove_dynamic_element::RemoveDynamicElement),
}
