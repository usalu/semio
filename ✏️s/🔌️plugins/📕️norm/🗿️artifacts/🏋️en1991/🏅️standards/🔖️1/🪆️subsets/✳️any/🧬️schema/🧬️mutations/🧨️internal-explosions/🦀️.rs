//! 🧨 EN 1991 internal explosions mutation leaves: explosion assumed pressure, explosion vent area, explosion vent pressure and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧨️change-internal-explosion-volume/🦀️.rs"]
pub mod change_internal_explosion_volume;
#[path = "../🧨️change-explosion-vent-area/🦀️.rs"]
pub mod change_explosion_vent_area;
#[path = "../🧨️change-explosion-vent-pressure/🦀️.rs"]
pub mod change_explosion_vent_pressure;
#[path = "../🧨️change-explosion-assumed-pressure/🦀️.rs"]
pub mod change_explosion_assumed_pressure;
#[path = "../🧨️insert-internal-explosion/🦀️.rs"]
pub mod insert_internal_explosion;
#[path = "../🧨️remove-internal-explosion/🦀️.rs"]
pub mod remove_internal_explosion;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the internal explosions mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum InternalExplosionsMutation {
    ChangeInternalExplosionVolume(change_internal_explosion_volume::ChangeInternalExplosionVolume),
    ChangeExplosionVentArea(change_explosion_vent_area::ChangeExplosionVentArea),
    ChangeExplosionVentPressure(change_explosion_vent_pressure::ChangeExplosionVentPressure),
    ChangeExplosionAssumedPressure(change_explosion_assumed_pressure::ChangeExplosionAssumedPressure),
    InsertInternalExplosion(insert_internal_explosion::InsertInternalExplosion),
    RemoveInternalExplosion(remove_internal_explosion::RemoveInternalExplosion),
}
