//! 💥 DustExplosion mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️insert-dust-explosion/🦀️.rs"]
pub mod insert_dust_explosion;
#[path = "../⚙️remove-dust-explosion/🦀️.rs"]
pub mod remove_dust_explosion;
#[path = "../⚙️change-dust-explosion-design-pressure/🦀️.rs"]
pub mod change_dust_explosion_design_pressure;
#[path = "../⚙️change-dust-explosion-static-opening-pressure/🦀️.rs"]
pub mod change_dust_explosion_static_opening_pressure;
#[path = "../⚙️change-dust-explosion-vent-area/🦀️.rs"]
pub mod change_dust_explosion_vent_area;
#[path = "../⚙️change-dust-explosion-volume/🦀️.rs"]
pub mod change_dust_explosion_volume;
#[path = "../⚙️change-dust-explosion-p-max/🦀️.rs"]
pub mod change_dust_explosion_p_max;
#[path = "../⚙️change-dust-explosion-kst/🦀️.rs"]
pub mod change_dust_explosion_kst;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the dust explosions mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum DustExplosionsMutation {
    ChangeDustExplosionDesignPressure(change_dust_explosion_design_pressure::ChangeDustExplosionDesignPressure),
    ChangeDustExplosionStaticOpeningPressure(change_dust_explosion_static_opening_pressure::ChangeDustExplosionStaticOpeningPressure),
    ChangeDustExplosionVentArea(change_dust_explosion_vent_area::ChangeDustExplosionVentArea),
    ChangeDustExplosionVolume(change_dust_explosion_volume::ChangeDustExplosionVolume),
    ChangeDustExplosionPMax(change_dust_explosion_p_max::ChangeDustExplosionPMax),
    ChangeDustExplosionKst(change_dust_explosion_kst::ChangeDustExplosionKst),
    InsertDustExplosion(insert_dust_explosion::InsertDustExplosion),
    RemoveDustExplosion(remove_dust_explosion::RemoveDustExplosion),
}
