//! 🪨️ EN 1997 ground mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌀️change-layer-oedometric-modulus/🦀️.rs"]
pub mod change_layer_oedometric_modulus;
#[path = "../📐️change-layer-phi-prime/🦀️.rs"]
pub mod change_layer_phi_prime;
#[path = "../⛰️change-slope-angle/🦀️.rs"]
pub mod change_slope_angle;
#[path = "../➕️insert-layer/🦀️.rs"]
pub mod insert_layer;
#[path = "../➖️remove-layer/🦀️.rs"]
pub mod remove_layer;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🪨️ground` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum GroundMutation {
    ChangeSlopeAngle(change_slope_angle::ChangeSlopeAngle),
    ChangeLayerPhiPrime(change_layer_phi_prime::ChangeLayerPhiPrime),
    ChangeLayerOedometricModulus(change_layer_oedometric_modulus::ChangeLayerOedometricModulus),
    InsertLayer(insert_layer::InsertLayer),
    RemoveLayer(remove_layer::RemoveLayer),
}
//#endregion 🔖️Group
