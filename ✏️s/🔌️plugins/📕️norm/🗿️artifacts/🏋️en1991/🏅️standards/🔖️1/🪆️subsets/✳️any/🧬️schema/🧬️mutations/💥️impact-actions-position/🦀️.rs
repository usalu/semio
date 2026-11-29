//! 💥 EN 1991 impact actions position mutation leaves: impact action assumed force, impact action height, impact action x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../💥️change-impact-action-height/🦀️.rs"]
pub mod change_impact_action_height;
#[path = "../💥️change-impact-action-x/🦀️.rs"]
pub mod change_impact_action_x;
#[path = "../💥️change-impact-action-y/🦀️.rs"]
pub mod change_impact_action_y;
#[path = "../💥️change-impact-action-assumed-force/🦀️.rs"]
pub mod change_impact_action_assumed_force;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the impact actions position mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ImpactActionsPositionMutation {
    ChangeImpactActionHeight(change_impact_action_height::ChangeImpactActionHeight),
    ChangeImpactActionX(change_impact_action_x::ChangeImpactActionX),
    ChangeImpactActionY(change_impact_action_y::ChangeImpactActionY),
    ChangeImpactActionAssumedForce(change_impact_action_assumed_force::ChangeImpactActionAssumedForce),
}
