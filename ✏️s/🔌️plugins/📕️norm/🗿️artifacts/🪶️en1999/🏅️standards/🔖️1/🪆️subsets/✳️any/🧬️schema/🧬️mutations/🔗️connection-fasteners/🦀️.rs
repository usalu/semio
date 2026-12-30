//! 🔗️ EN 1999 connection mutation leaves: bolts gauge, bolts plate thickness, welds filler alloy and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-conn-bolts-gauge/🦀️.rs"]
pub mod change_conn_bolts_gauge;
#[path = "../🔗️change-conn-bolts-plate-thickness/🦀️.rs"]
pub mod change_conn_bolts_plate_thickness;
#[path = "../🔗️change-conn-welds-filler-alloy/🦀️.rs"]
pub mod change_conn_welds_filler_alloy;
#[path = "../🔗️change-conn-welds-length/🦀️.rs"]
pub mod change_conn_welds_length;
#[path = "../🔗️change-conn-welds-beta-w/🦀️.rs"]
pub mod change_conn_welds_beta_w;
#[path = "../🔗️change-conn-welds-direction/🦀️.rs"]
pub mod change_conn_welds_direction;
#[path = "../🔗️change-conn-welds-haz-extent/🦀️.rs"]
pub mod change_conn_welds_haz_extent;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the connection fasteners mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum ConnectionFastenersMutation {
    ChangeConnBoltsGauge(change_conn_bolts_gauge::ChangeConnBoltsGauge),
    ChangeConnBoltsPlateThickness(change_conn_bolts_plate_thickness::ChangeConnBoltsPlateThickness),
    ChangeConnWeldsFillerAlloy(change_conn_welds_filler_alloy::ChangeConnWeldsFillerAlloy),
    ChangeConnWeldsLength(change_conn_welds_length::ChangeConnWeldsLength),
    ChangeConnWeldsBetaW(change_conn_welds_beta_w::ChangeConnWeldsBetaW),
    ChangeConnWeldsDirection(change_conn_welds_direction::ChangeConnWeldsDirection),
    ChangeConnWeldsHazExtent(change_conn_welds_haz_extent::ChangeConnWeldsHazExtent),
}
