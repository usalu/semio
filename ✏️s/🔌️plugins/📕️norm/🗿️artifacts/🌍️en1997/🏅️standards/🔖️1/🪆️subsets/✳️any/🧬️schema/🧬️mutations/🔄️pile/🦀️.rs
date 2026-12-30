//! 🔄️ EN 1997 pile mutation leaves: pile type, diameter, alpha s and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔄️change-pile-pile-type/🦀️.rs"]
pub mod change_pile_pile_type;
#[path = "../🔄️change-pile-diameter/🦀️.rs"]
pub mod change_pile_diameter;
#[path = "../🔄️change-pile-alpha-s/🦀️.rs"]
pub mod change_pile_alpha_s;
#[path = "../🔄️change-pile-unit-shaft-resistance/🦀️.rs"]
pub mod change_pile_unit_shaft_resistance;
#[path = "../🔄️change-pile-unit-base-resistance/🦀️.rs"]
pub mod change_pile_unit_base_resistance;
#[path = "../🔄️change-pile-concrete-class/🦀️.rs"]
pub mod change_pile_concrete_class;
#[path = "../🔄️change-pile-shaft-mobilisation/🦀️.rs"]
pub mod change_pile_shaft_mobilisation;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1997_mut_pile_lateral::{change_pile_compression_permanent, change_pile_action_category, change_pile_action_compression, change_pile_bending_stiffness_ei, change_pile_horiz_bed_modulus, change_pile_lateral_head_load};

pub use semio_s_artifact_norm_en1997_mut_pile_dynamic::{change_pile_elastic_modulus, change_pile_settling_thickness, change_pile_neg_friction_beta, change_pile_dynamic_test_count, change_pile_dynamic_res_mean, change_pile_dynamic_res_min, change_pile_hammer_weight};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `🔄️pile` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum PileMutation {
    ChangePilePileType(change_pile_pile_type::ChangePilePileType),
    ChangePileDiameter(change_pile_diameter::ChangePileDiameter),
    ChangePileAlphaS(change_pile_alpha_s::ChangePileAlphaS),
    ChangePileUnitShaftResistance(change_pile_unit_shaft_resistance::ChangePileUnitShaftResistance),
    ChangePileUnitBaseResistance(change_pile_unit_base_resistance::ChangePileUnitBaseResistance),
    ChangePileConcreteClass(change_pile_concrete_class::ChangePileConcreteClass),
    ChangePileShaftMobilisation(change_pile_shaft_mobilisation::ChangePileShaftMobilisation),
}
//#endregion 🔖️Group
