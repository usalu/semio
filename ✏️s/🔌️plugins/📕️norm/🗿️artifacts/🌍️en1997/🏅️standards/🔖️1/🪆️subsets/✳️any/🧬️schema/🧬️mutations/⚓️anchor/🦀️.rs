//! ⚓️ EN 1997 anchor mutation leaves: wall id, tendon, head depth and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚓️change-anchor-wall-id/🦀️.rs"]
pub mod change_anchor_wall_id;
#[path = "../⚓️change-anchor-tendon/🦀️.rs"]
pub mod change_anchor_tendon;
#[path = "../⚓️change-anchor-head-depth/🦀️.rs"]
pub mod change_anchor_head_depth;
#[path = "../⚓️change-anchor-inclination-deg/🦀️.rs"]
pub mod change_anchor_inclination_deg;
#[path = "../⚓️change-anchor-free-length/🦀️.rs"]
pub mod change_anchor_free_length;
#[path = "../⚓️change-anchor-fixed-length/🦀️.rs"]
pub mod change_anchor_fixed_length;
#[path = "../⚓️change-anchor-fixed-diameter/🦀️.rs"]
pub mod change_anchor_fixed_diameter;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `⚓️anchor` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum AnchorMutation {
    ChangeAnchorWallId(change_anchor_wall_id::ChangeAnchorWallId),
    ChangeAnchorTendon(change_anchor_tendon::ChangeAnchorTendon),
    ChangeAnchorHeadDepth(change_anchor_head_depth::ChangeAnchorHeadDepth),
    ChangeAnchorInclinationDeg(change_anchor_inclination_deg::ChangeAnchorInclinationDeg),
    ChangeAnchorFreeLength(change_anchor_free_length::ChangeAnchorFreeLength),
    ChangeAnchorFixedLength(change_anchor_fixed_length::ChangeAnchorFixedLength),
    ChangeAnchorFixedDiameter(change_anchor_fixed_diameter::ChangeAnchorFixedDiameter),
}
//#endregion 🔖️Group
