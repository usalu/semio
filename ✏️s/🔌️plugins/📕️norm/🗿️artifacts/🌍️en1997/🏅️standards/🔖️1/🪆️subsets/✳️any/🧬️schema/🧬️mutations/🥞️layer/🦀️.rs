//! 🥞️ EN 1997 soil layer mutation leaves: soil type, depth top, depth bottom and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🥞️change-layer-soil-type/🦀️.rs"]
pub mod change_layer_soil_type;
#[path = "../🥞️change-layer-depth-top/🦀️.rs"]
pub mod change_layer_depth_top;
#[path = "../🥞️change-layer-depth-bottom/🦀️.rs"]
pub mod change_layer_depth_bottom;
#[path = "../🥞️change-layer-gamma/🦀️.rs"]
pub mod change_layer_gamma;
#[path = "../🥞️change-layer-gamma-prime/🦀️.rs"]
pub mod change_layer_gamma_prime;
#[path = "../🥞️change-layer-cohesion-effective/🦀️.rs"]
pub mod change_layer_cohesion_effective;
#[path = "../🥞️change-layer-cohesion-undrained/🦀️.rs"]
pub mod change_layer_cohesion_undrained;
#[path = "../🥞️change-layer-cpt-nkt/🦀️.rs"]
pub mod change_layer_cpt_nkt;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🥞️layer` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum LayerMutation {
    ChangeLayerSoilType(change_layer_soil_type::ChangeLayerSoilType),
    ChangeLayerDepthTop(change_layer_depth_top::ChangeLayerDepthTop),
    ChangeLayerDepthBottom(change_layer_depth_bottom::ChangeLayerDepthBottom),
    ChangeLayerGamma(change_layer_gamma::ChangeLayerGamma),
    ChangeLayerGammaPrime(change_layer_gamma_prime::ChangeLayerGammaPrime),
    ChangeLayerCohesionEffective(change_layer_cohesion_effective::ChangeLayerCohesionEffective),
    ChangeLayerCohesionUndrained(change_layer_cohesion_undrained::ChangeLayerCohesionUndrained),
    ChangeLayerCptNkt(change_layer_cpt_nkt::ChangeLayerCptNkt),
}
//#endregion 🔖️Group
