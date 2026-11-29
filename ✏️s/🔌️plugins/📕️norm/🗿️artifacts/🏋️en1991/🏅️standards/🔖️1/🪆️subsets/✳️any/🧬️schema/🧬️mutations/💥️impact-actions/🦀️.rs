//! 💥 EN 1991 impact actions mutation leaves: impact action, impact action kind, impact action mass and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../💥️change-impact-action-kind/🦀️.rs"]
pub mod change_impact_action_kind;
#[path = "../💥️change-impact-action-mass/🦀️.rs"]
pub mod change_impact_action_mass;
#[path = "../💥️change-impact-action-speed/🦀️.rs"]
pub mod change_impact_action_speed;
#[path = "../💥️change-impact-action-stiffness/🦀️.rs"]
pub mod change_impact_action_stiffness;
#[path = "../💥️insert-impact-action/🦀️.rs"]
pub mod insert_impact_action;
#[path = "../💥️remove-impact-action/🦀️.rs"]
pub mod remove_impact_action;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the impact actions mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ImpactActionsMutation {
    ChangeImpactActionKind(change_impact_action_kind::ChangeImpactActionKind),
    ChangeImpactActionMass(change_impact_action_mass::ChangeImpactActionMass),
    ChangeImpactActionSpeed(change_impact_action_speed::ChangeImpactActionSpeed),
    ChangeImpactActionStiffness(change_impact_action_stiffness::ChangeImpactActionStiffness),
    InsertImpactAction(insert_impact_action::InsertImpactAction),
    RemoveImpactAction(remove_impact_action::RemoveImpactAction),
}
