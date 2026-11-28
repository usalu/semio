//! 📐️ EN 1993 section mutation leaves: iw, w el y, w el z and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📐️change-section-iw/🦀️.rs"]
pub mod change_section_iw;
#[path = "../📐️change-section-w-el-y/🦀️.rs"]
pub mod change_section_w_el_y;
#[path = "../📐️change-section-w-el-z/🦀️.rs"]
pub mod change_section_w_el_z;
#[path = "../📐️change-section-w-pl-y/🦀️.rs"]
pub mod change_section_w_pl_y;
#[path = "../📐️change-section-w-pl-z/🦀️.rs"]
pub mod change_section_w_pl_z;
#[path = "../📐️change-section-area-net/🦀️.rs"]
pub mod change_section_area_net;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📐️section-iw` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SectionIwMutation {
    ChangeSectionIw(change_section_iw::ChangeSectionIw),
    ChangeSectionWElY(change_section_w_el_y::ChangeSectionWElY),
    ChangeSectionWElZ(change_section_w_el_z::ChangeSectionWElZ),
    ChangeSectionWPlY(change_section_w_pl_y::ChangeSectionWPlY),
    ChangeSectionWPlZ(change_section_w_pl_z::ChangeSectionWPlZ),
    ChangeSectionAreaNet(change_section_area_net::ChangeSectionAreaNet),
}
//#endregion 🔖️Group
