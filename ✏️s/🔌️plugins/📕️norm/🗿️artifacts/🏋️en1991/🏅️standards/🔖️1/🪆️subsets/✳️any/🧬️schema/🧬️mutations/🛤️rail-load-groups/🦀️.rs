//! 🛤️ RailLoadGroup mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⚙️insert-rail-load-group/🦀️.rs"]
pub mod insert_rail_load_group;
#[path = "../⚙️remove-rail-load-group/🦀️.rs"]
pub mod remove_rail_load_group;
#[path = "../⚙️change-rail-load-group-assumed-lateral/🦀️.rs"]
pub mod change_rail_load_group_assumed_lateral;
#[path = "../⚙️change-rail-load-group-assumed-longitudinal/🦀️.rs"]
pub mod change_rail_load_group_assumed_longitudinal;
#[path = "../⚙️change-rail-load-group-assumed-udl/🦀️.rs"]
pub mod change_rail_load_group_assumed_udl;
#[path = "../⚙️change-rail-load-group-assumed-axle-load/🦀️.rs"]
pub mod change_rail_load_group_assumed_axle_load;
#[path = "../⚙️change-rail-load-group-factor-lateral/🦀️.rs"]
pub mod change_rail_load_group_factor_lateral;
#[path = "../⚙️change-rail-load-group-factor-longitudinal/🦀️.rs"]
pub mod change_rail_load_group_factor_longitudinal;
#[path = "../⚙️change-rail-load-group-factor-vertical/🦀️.rs"]
pub mod change_rail_load_group_factor_vertical;
#[path = "../🛤️change-rail-load-group-load-group/🦀️.rs"]
pub mod change_rail_load_group_load_group;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the rail load groups mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum RailLoadGroupsMutation {
    ChangeRailLoadGroupLoadGroup(change_rail_load_group_load_group::ChangeRailLoadGroupLoadGroup),
    ChangeRailLoadGroupAssumedLateral(change_rail_load_group_assumed_lateral::ChangeRailLoadGroupAssumedLateral),
    ChangeRailLoadGroupAssumedLongitudinal(change_rail_load_group_assumed_longitudinal::ChangeRailLoadGroupAssumedLongitudinal),
    ChangeRailLoadGroupAssumedUdl(change_rail_load_group_assumed_udl::ChangeRailLoadGroupAssumedUdl),
    ChangeRailLoadGroupAssumedAxleLoad(change_rail_load_group_assumed_axle_load::ChangeRailLoadGroupAssumedAxleLoad),
    ChangeRailLoadGroupFactorLateral(change_rail_load_group_factor_lateral::ChangeRailLoadGroupFactorLateral),
    ChangeRailLoadGroupFactorLongitudinal(change_rail_load_group_factor_longitudinal::ChangeRailLoadGroupFactorLongitudinal),
    ChangeRailLoadGroupFactorVertical(change_rail_load_group_factor_vertical::ChangeRailLoadGroupFactorVertical),
    InsertRailLoadGroup(insert_rail_load_group::InsertRailLoadGroup),
    RemoveRailLoadGroup(remove_rail_load_group::RemoveRailLoadGroup),
}
