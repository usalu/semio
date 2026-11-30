//! 🔄️ EN 1997 pile mutation leaves: elastic modulus, settlement, negative friction and dynamic tests.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔄️change-pile-elastic-modulus/🦀️.rs"]
pub mod change_pile_elastic_modulus;
#[path = "../🔄️change-pile-settling-thickness/🦀️.rs"]
pub mod change_pile_settling_thickness;
#[path = "../🔄️change-pile-neg-friction-beta/🦀️.rs"]
pub mod change_pile_neg_friction_beta;
#[path = "../🔄️change-pile-dynamic-test-count/🦀️.rs"]
pub mod change_pile_dynamic_test_count;
#[path = "../🔄️change-pile-dynamic-res-mean/🦀️.rs"]
pub mod change_pile_dynamic_res_mean;
#[path = "../🔄️change-pile-dynamic-res-min/🦀️.rs"]
pub mod change_pile_dynamic_res_min;
#[path = "../🔄️change-pile-hammer-weight/🦀️.rs"]
pub mod change_pile_hammer_weight;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🔄️pile-dynamic` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PileDynamicMutation {
    ChangePileElasticModulus(change_pile_elastic_modulus::ChangePileElasticModulus),
    ChangePileSettlingThickness(change_pile_settling_thickness::ChangePileSettlingThickness),
    ChangePileNegFrictionBeta(change_pile_neg_friction_beta::ChangePileNegFrictionBeta),
    ChangePileDynamicTestCount(change_pile_dynamic_test_count::ChangePileDynamicTestCount),
    ChangePileDynamicResMean(change_pile_dynamic_res_mean::ChangePileDynamicResMean),
    ChangePileDynamicResMin(change_pile_dynamic_res_min::ChangePileDynamicResMin),
    ChangePileHammerWeight(change_pile_hammer_weight::ChangePileHammerWeight),
}
//#endregion 🔖️Group
