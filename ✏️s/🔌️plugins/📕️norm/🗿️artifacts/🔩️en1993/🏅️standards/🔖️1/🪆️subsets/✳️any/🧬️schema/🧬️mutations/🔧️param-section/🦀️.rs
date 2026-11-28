//! 🔧️ EN 1993 parametric section mutation leaves: section id, label, shape and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔧️change-param-section-id/🦀️.rs"]
pub mod change_param_section_id;
#[path = "../🔧️change-param-label/🦀️.rs"]
pub mod change_param_label;
#[path = "../🔧️change-param-shape/🦀️.rs"]
pub mod change_param_shape;
#[path = "../🔧️change-param-height/🦀️.rs"]
pub mod change_param_height;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_param_section_more::{change_param_width, change_param_web_thickness, change_param_flange_thickness, change_param_tolerance};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔧️param-section` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ParamSectionMutation {
    ChangeParamSectionId(change_param_section_id::ChangeParamSectionId),
    ChangeParamLabel(change_param_label::ChangeParamLabel),
    ChangeParamShape(change_param_shape::ChangeParamShape),
    ChangeParamHeight(change_param_height::ChangeParamHeight),
}
//#endregion 🔖️Group
