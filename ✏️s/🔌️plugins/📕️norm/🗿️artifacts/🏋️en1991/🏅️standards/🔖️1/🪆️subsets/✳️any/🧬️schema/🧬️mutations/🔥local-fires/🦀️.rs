//! 🔥 LocalFire mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️change-local-fire-assumed-flux/🦀️.rs"]
pub mod change_local_fire_assumed_flux;
#[path = "../⚙️change-local-fire-horizontal-distance/🦀️.rs"]
pub mod change_local_fire_horizontal_distance;
#[path = "../⚙️change-local-fire-ceiling-height/🦀️.rs"]
pub mod change_local_fire_ceiling_height;
#[path = "../⚙️change-local-fire-heat-release-rate/🦀️.rs"]
pub mod change_local_fire_heat_release_rate;
#[path = "../⚙️change-local-fire-fire-diameter/🦀️.rs"]
pub mod change_local_fire_fire_diameter;
#[path = "../⚙️insert-local-fire/🦀️.rs"]
pub mod insert_local_fire;
#[path = "../⚙️remove-local-fire/🦀️.rs"]
pub mod remove_local_fire;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the local fires mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum LocalFiresMutation {
    ChangeLocalFireAssumedFlux(change_local_fire_assumed_flux::ChangeLocalFireAssumedFlux),
    ChangeLocalFireHorizontalDistance(change_local_fire_horizontal_distance::ChangeLocalFireHorizontalDistance),
    ChangeLocalFireCeilingHeight(change_local_fire_ceiling_height::ChangeLocalFireCeilingHeight),
    ChangeLocalFireHeatReleaseRate(change_local_fire_heat_release_rate::ChangeLocalFireHeatReleaseRate),
    ChangeLocalFireFireDiameter(change_local_fire_fire_diameter::ChangeLocalFireFireDiameter),
    InsertLocalFire(insert_local_fire::InsertLocalFire),
    RemoveLocalFire(remove_local_fire::RemoveLocalFire),
}
