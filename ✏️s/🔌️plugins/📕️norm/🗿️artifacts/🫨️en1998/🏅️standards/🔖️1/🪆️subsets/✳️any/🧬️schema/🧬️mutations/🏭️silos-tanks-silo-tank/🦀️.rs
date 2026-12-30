//! 🏭️ EN 1998 silos-tanks mutation leaves: silo, tank.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-silo-filling-ratio/🦀️.rs"]
pub mod change_silo_filling_ratio;
#[path = "../✏️change-silo-n-rd-n/🦀️.rs"]
pub mod change_silo_n_rd_n;
#[path = "../✏️change-silo-v-rd-n/🦀️.rs"]
pub mod change_silo_v_rd_n;
#[path = "../✏️change-silo-q-nominal/🦀️.rs"]
pub mod change_silo_q_nominal;
#[path = "../✏️change-tank-filling-ratio/🦀️.rs"]
pub mod change_tank_filling_ratio;
#[path = "../✏️change-tank-v-rd-n/🦀️.rs"]
pub mod change_tank_v_rd_n;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the silos tanks silo tank mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SilosTanksSiloTankMutation {
    ChangeSiloFillingRatio(change_silo_filling_ratio::ChangeSiloFillingRatio),
    ChangeSiloNRdN(change_silo_n_rd_n::ChangeSiloNRdN),
    ChangeSiloVRdN(change_silo_v_rd_n::ChangeSiloVRdN),
    ChangeSiloQNominal(change_silo_q_nominal::ChangeSiloQNominal),
    ChangeTankFillingRatio(change_tank_filling_ratio::ChangeTankFillingRatio),
    ChangeTankVRdN(change_tank_v_rd_n::ChangeTankVRdN),
}
