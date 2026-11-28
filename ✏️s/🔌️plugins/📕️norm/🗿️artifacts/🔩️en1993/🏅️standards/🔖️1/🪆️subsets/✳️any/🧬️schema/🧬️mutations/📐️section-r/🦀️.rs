//! 📐️ EN 1993 section mutation leaves: r, area, shear area y and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📐️change-section-r/🦀️.rs"]
pub mod change_section_r;
#[path = "../📐️change-section-area/🦀️.rs"]
pub mod change_section_area;
#[path = "../📐️change-section-shear-area-y/🦀️.rs"]
pub mod change_section_shear_area_y;
#[path = "../📐️change-section-shear-area-z/🦀️.rs"]
pub mod change_section_shear_area_z;
#[path = "../📐️change-section-iy/🦀️.rs"]
pub mod change_section_iy;
#[path = "../📐️change-section-iz/🦀️.rs"]
pub mod change_section_iz;
#[path = "../📐️change-section-it/🦀️.rs"]
pub mod change_section_it;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📐️section-r` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum SectionRMutation {
    ChangeSectionR(change_section_r::ChangeSectionR),
    ChangeSectionArea(change_section_area::ChangeSectionArea),
    ChangeSectionShearAreaY(change_section_shear_area_y::ChangeSectionShearAreaY),
    ChangeSectionShearAreaZ(change_section_shear_area_z::ChangeSectionShearAreaZ),
    ChangeSectionIy(change_section_iy::ChangeSectionIy),
    ChangeSectionIz(change_section_iz::ChangeSectionIz),
    ChangeSectionIt(change_section_it::ChangeSectionIt),
}
//#endregion 🔖️Group
