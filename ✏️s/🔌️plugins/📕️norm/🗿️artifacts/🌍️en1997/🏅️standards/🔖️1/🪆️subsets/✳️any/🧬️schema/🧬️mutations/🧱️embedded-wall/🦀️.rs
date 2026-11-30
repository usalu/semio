//! 🧱 EN 1997 embedded wall mutation leaves: kind, retained height, embedment and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-emb-wall-kind/🦀️.rs"]
pub mod change_emb_wall_kind;
#[path = "../🧱️change-emb-wall-retained-height/🦀️.rs"]
pub mod change_emb_wall_retained_height;
#[path = "../🧱️change-emb-wall-embedment/🦀️.rs"]
pub mod change_emb_wall_embedment;
#[path = "../🧱️change-emb-wall-prop-depth/🦀️.rs"]
pub mod change_emb_wall_prop_depth;
#[path = "../🧱️change-emb-wall-thickness/🦀️.rs"]
pub mod change_emb_wall_thickness;
#[path = "../🧱️change-emb-wall-backfill-gamma/🦀️.rs"]
pub mod change_emb_wall_backfill_gamma;
#[path = "../🧱️change-emb-wall-phi-deg/🦀️.rs"]
pub mod change_emb_wall_phi_deg;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🧱️embedded-wall` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum EmbeddedWallMutation {
    ChangeEmbWallKind(change_emb_wall_kind::ChangeEmbWallKind),
    ChangeEmbWallRetainedHeight(change_emb_wall_retained_height::ChangeEmbWallRetainedHeight),
    ChangeEmbWallEmbedment(change_emb_wall_embedment::ChangeEmbWallEmbedment),
    ChangeEmbWallPropDepth(change_emb_wall_prop_depth::ChangeEmbWallPropDepth),
    ChangeEmbWallThickness(change_emb_wall_thickness::ChangeEmbWallThickness),
    ChangeEmbWallBackfillGamma(change_emb_wall_backfill_gamma::ChangeEmbWallBackfillGamma),
    ChangeEmbWallPhiDeg(change_emb_wall_phi_deg::ChangeEmbWallPhiDeg),
}
//#endregion 🔖️Group
