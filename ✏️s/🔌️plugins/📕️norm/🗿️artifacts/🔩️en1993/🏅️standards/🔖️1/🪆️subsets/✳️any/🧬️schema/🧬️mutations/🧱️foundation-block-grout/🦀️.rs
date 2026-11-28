//! 🧱️ EN 1993 foundation block mutation leaves: grout fck, grout thickness, anchor count and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-foundation-grout-fck/🦀️.rs"]
pub mod change_foundation_grout_fck;
#[path = "../🧱️change-foundation-grout-thickness/🦀️.rs"]
pub mod change_foundation_grout_thickness;
#[path = "../🧱️change-foundation-anchor-count/🦀️.rs"]
pub mod change_foundation_anchor_count;
#[path = "../🧱️change-foundation-anchor-class/🦀️.rs"]
pub mod change_foundation_anchor_class;
#[path = "../🧱️change-foundation-anchor-diameter/🦀️.rs"]
pub mod change_foundation_anchor_diameter;
#[path = "../🧱️change-foundation-anchor-stress-area/🦀️.rs"]
pub mod change_foundation_anchor_stress_area;
#[path = "../🧱️change-foundation-anchor-embedment/🦀️.rs"]
pub mod change_foundation_anchor_embedment;
#[path = "../🧱️change-foundation-anchor-edge-distance/🦀️.rs"]
pub mod change_foundation_anchor_edge_distance;
#[path = "../🧱️change-frame-action-my/🦀️.rs"]
pub mod change_frame_action_my;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️foundation-block-grout` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FoundationBlockGroutMutation {
    ChangeFoundationGroutFck(change_foundation_grout_fck::ChangeFoundationGroutFck),
    ChangeFoundationGroutThickness(change_foundation_grout_thickness::ChangeFoundationGroutThickness),
    ChangeFoundationAnchorCount(change_foundation_anchor_count::ChangeFoundationAnchorCount),
    ChangeFoundationAnchorClass(change_foundation_anchor_class::ChangeFoundationAnchorClass),
    ChangeFoundationAnchorDiameter(change_foundation_anchor_diameter::ChangeFoundationAnchorDiameter),
    ChangeFoundationAnchorStressArea(change_foundation_anchor_stress_area::ChangeFoundationAnchorStressArea),
    ChangeFoundationAnchorEmbedment(change_foundation_anchor_embedment::ChangeFoundationAnchorEmbedment),
    ChangeFoundationAnchorEdgeDistance(change_foundation_anchor_edge_distance::ChangeFoundationAnchorEdgeDistance),
    ChangeFrameActionMy(change_frame_action_my::ChangeFrameActionMy),
}
//#endregion 🔖️Group
