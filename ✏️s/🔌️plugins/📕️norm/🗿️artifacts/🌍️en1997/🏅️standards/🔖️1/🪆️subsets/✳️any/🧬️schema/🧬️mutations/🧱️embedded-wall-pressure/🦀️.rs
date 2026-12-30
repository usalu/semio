//! 🧱 EN 1997 embedded wall mutation leaves: delta active deg, delta passive deg, surcharge and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-emb-wall-delta-active-deg/🦀️.rs"]
pub mod change_emb_wall_delta_active_deg;
#[path = "../🧱️change-emb-wall-delta-passive-deg/🦀️.rs"]
pub mod change_emb_wall_delta_passive_deg;
#[path = "../🧱️change-emb-wall-surcharge/🦀️.rs"]
pub mod change_emb_wall_surcharge;
#[path = "../🧱️change-emb-wall-undr-strength/🦀️.rs"]
pub mod change_emb_wall_undr_strength;
#[path = "../🧱️change-emb-wall-mobilisation/🦀️.rs"]
pub mod change_emb_wall_mobilisation;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🧱️embedded-wall-pressure` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum EmbeddedWallPressureMutation {
    ChangeEmbWallDeltaActiveDeg(change_emb_wall_delta_active_deg::ChangeEmbWallDeltaActiveDeg),
    ChangeEmbWallDeltaPassiveDeg(change_emb_wall_delta_passive_deg::ChangeEmbWallDeltaPassiveDeg),
    ChangeEmbWallSurcharge(change_emb_wall_surcharge::ChangeEmbWallSurcharge),
    ChangeEmbWallUndrStrength(change_emb_wall_undr_strength::ChangeEmbWallUndrStrength),
    ChangeEmbWallMobilisation(change_emb_wall_mobilisation::ChangeEmbWallMobilisation),
}
//#endregion 🔖️Group
