//! 📐️ EN 1999 section mutation leaves: kind, height, width and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📐️change-section-kind/🦀️.rs"]
pub mod change_section_kind;
#[path = "../📐️change-section-height/🦀️.rs"]
pub mod change_section_height;
#[path = "../📐️change-section-width/🦀️.rs"]
pub mod change_section_width;
#[path = "../📐️change-section-flange-thickness/🦀️.rs"]
pub mod change_section_flange_thickness;
#[path = "../📐️change-section-web-thickness/🦀️.rs"]
pub mod change_section_web_thickness;
#[path = "../📐️change-section-outer-diameter/🦀️.rs"]
pub mod change_section_outer_diameter;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the section mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SectionMutation {
    ChangeSectionKind(change_section_kind::ChangeSectionKind),
    ChangeSectionHeight(change_section_height::ChangeSectionHeight),
    ChangeSectionWidth(change_section_width::ChangeSectionWidth),
    ChangeSectionFlangeThickness(change_section_flange_thickness::ChangeSectionFlangeThickness),
    ChangeSectionWebThickness(change_section_web_thickness::ChangeSectionWebThickness),
    ChangeSectionOuterDiameter(change_section_outer_diameter::ChangeSectionOuterDiameter),
}
