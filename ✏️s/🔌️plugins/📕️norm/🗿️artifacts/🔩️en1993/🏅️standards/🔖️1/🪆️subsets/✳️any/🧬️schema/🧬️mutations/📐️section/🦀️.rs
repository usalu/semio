//! 📐️ EN 1993 section mutation leaves: designation, kind, h and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📐️change-section-designation/🦀️.rs"]
pub mod change_section_designation;
#[path = "../📐️change-section-kind/🦀️.rs"]
pub mod change_section_kind;
#[path = "../📐️change-section-fabrication/🦀️.rs"]
pub mod change_section_fabrication;
#[path = "../📐️change-section-h/🦀️.rs"]
pub mod change_section_h;
#[path = "../📐️change-section-b/🦀️.rs"]
pub mod change_section_b;
#[path = "../📐️change-section-tw/🦀️.rs"]
pub mod change_section_tw;
#[path = "../📐️change-section-tf/🦀️.rs"]
pub mod change_section_tf;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📐️section` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SectionMutation {
    ChangeSectionDesignation(change_section_designation::ChangeSectionDesignation),
    ChangeSectionKind(change_section_kind::ChangeSectionKind),
    ChangeSectionFabrication(change_section_fabrication::ChangeSectionFabrication),
    ChangeSectionH(change_section_h::ChangeSectionH),
    ChangeSectionB(change_section_b::ChangeSectionB),
    ChangeSectionTw(change_section_tw::ChangeSectionTw),
    ChangeSectionTf(change_section_tf::ChangeSectionTf),
}
//#endregion 🔖️Group
