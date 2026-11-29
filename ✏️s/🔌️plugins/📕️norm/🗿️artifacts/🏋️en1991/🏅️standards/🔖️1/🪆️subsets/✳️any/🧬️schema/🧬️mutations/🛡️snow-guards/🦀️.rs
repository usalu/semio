//! 🛡️ SnowGuard mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️change-snow-guard-assumed-force/🦀️.rs"]
pub mod change_snow_guard_assumed_force;
#[path = "../⚙️change-snow-guard-slope-length/🦀️.rs"]
pub mod change_snow_guard_slope_length;
#[path = "../⚙️insert-snow-guard/🦀️.rs"]
pub mod insert_snow_guard;
#[path = "../⚙️remove-snow-guard/🦀️.rs"]
pub mod remove_snow_guard;
#[path = "../🛤️change-snow-guard-roof-id/🦀️.rs"]
pub mod change_snow_guard_roof_id;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the snow guards mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum SnowGuardsMutation {
    ChangeSnowGuardRoofId(change_snow_guard_roof_id::ChangeSnowGuardRoofId),
    ChangeSnowGuardAssumedForce(change_snow_guard_assumed_force::ChangeSnowGuardAssumedForce),
    ChangeSnowGuardSlopeLength(change_snow_guard_slope_length::ChangeSnowGuardSlopeLength),
    InsertSnowGuard(insert_snow_guard::InsertSnowGuard),
    RemoveSnowGuard(remove_snow_guard::RemoveSnowGuard),
}
