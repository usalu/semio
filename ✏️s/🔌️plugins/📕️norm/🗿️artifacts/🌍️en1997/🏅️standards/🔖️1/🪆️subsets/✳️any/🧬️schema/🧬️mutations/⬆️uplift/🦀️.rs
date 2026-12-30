//! ⬆️ EN 1997 uplift case mutation leaves: permanent stabilizing, permanent destabilizing, variable destabilizing and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⬆️change-uplift-perm-stabilizing/🦀️.rs"]
pub mod change_uplift_perm_stabilizing;
#[path = "../⬆️change-uplift-perm-destabilizing/🦀️.rs"]
pub mod change_uplift_perm_destabilizing;
#[path = "../⬆️change-uplift-action-category/🦀️.rs"]
pub mod change_uplift_action_category;
#[path = "../⬆️change-uplift-action-destabilizing/🦀️.rs"]
pub mod change_uplift_action_destabilizing;
#[path = "../⬆️change-uplift-pore-pressure/🦀️.rs"]
pub mod change_uplift_pore_pressure;
#[path = "../⬆️change-uplift-total-stress/🦀️.rs"]
pub mod change_uplift_total_stress;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1997_diff::En1997Diff;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 🧩️ Dispatch group of the `⬆️uplift` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1997Snapshot, diff = En1997Diff, schema = "norm.en1997", reference = En1997Snapshot, reference_diff = En1997Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum UpliftMutation {
    ChangeUpliftPermStabilizing(change_uplift_perm_stabilizing::ChangeUpliftPermStabilizing),
    ChangeUpliftPermDestabilizing(change_uplift_perm_destabilizing::ChangeUpliftPermDestabilizing),
    ChangeUpliftActionCategory(change_uplift_action_category::ChangeUpliftActionCategory),
    ChangeUpliftActionDestabilizing(change_uplift_action_destabilizing::ChangeUpliftActionDestabilizing),
    ChangeUpliftPorePressure(change_uplift_pore_pressure::ChangeUpliftPorePressure),
    ChangeUpliftTotalStress(change_uplift_total_stress::ChangeUpliftTotalStress),
}
//#endregion 🔖️Group
