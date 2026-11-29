//! 🧱️ EN 1999 section element mutation leaves: width, outstand, welded and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-element-width/🦀️.rs"]
pub mod change_element_width;
#[path = "../🧱️change-element-outstand/🦀️.rs"]
pub mod change_element_outstand;
#[path = "../🧱️change-element-welded/🦀️.rs"]
pub mod change_element_welded;
#[path = "../🧱️change-element-weld-position/🦀️.rs"]
pub mod change_element_weld_position;
#[path = "../🧱️change-element-weld-process/🦀️.rs"]
pub mod change_element_weld_process;
#[path = "../🧱️change-element-weld-t-junction/🦀️.rs"]
pub mod change_element_weld_t_junction;
#[path = "../🧱️change-element-weld-direction/🦀️.rs"]
pub mod change_element_weld_direction;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the section element mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SectionElementMutation {
    ChangeElementWidth(change_element_width::ChangeElementWidth),
    ChangeElementOutstand(change_element_outstand::ChangeElementOutstand),
    ChangeElementWelded(change_element_welded::ChangeElementWelded),
    ChangeElementWeldPosition(change_element_weld_position::ChangeElementWeldPosition),
    ChangeElementWeldProcess(change_element_weld_process::ChangeElementWeldProcess),
    ChangeElementWeldTJunction(change_element_weld_t_junction::ChangeElementWeldTJunction),
    ChangeElementWeldDirection(change_element_weld_direction::ChangeElementWeldDirection),
}
