//! 🧱️ EN 1993 plated panel action element mutation kinds.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-plated-action/🦀️.rs"]
pub mod insert_plated_action;
#[path = "../➖️remove-plated-action/🦀️.rs"]
pub mod remove_plated_action;
#[path = "../🧱️change-plated-action-load-case-id/🦀️.rs"]
pub mod change_plated_action_load_case_id;
#[path = "../🧱️change-plated-action-force/🦀️.rs"]
pub mod change_plated_action_force;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-actions` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedActionsMutation {
    InsertPlatedAction(insert_plated_action::InsertPlatedAction),
    RemovePlatedAction(remove_plated_action::RemovePlatedAction),
    ChangePlatedActionLoadCaseId(change_plated_action_load_case_id::ChangePlatedActionLoadCaseId),
    ChangePlatedActionForce(change_plated_action_force::ChangePlatedActionForce),
}
//#endregion 🔖️Group
