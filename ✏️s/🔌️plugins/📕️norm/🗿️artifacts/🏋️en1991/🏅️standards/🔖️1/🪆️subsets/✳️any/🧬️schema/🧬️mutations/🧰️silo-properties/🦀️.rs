//! 🧰️ EN 1991 silo property mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🌀change-assumed-silo-pressure/🦀️.rs"]
pub mod change_assumed_silo_pressure;
#[path = "../🌾change-silo-bulk-density/🦀️.rs"]
pub mod change_silo_bulk_density;
#[path = "../🏷️change-silo-height/🦀️.rs"]
pub mod change_silo_height;
#[path = "../⚙️change-silo-k/🦀️.rs"]
pub mod change_silo_k;
#[path = "../🔎change-silo-mu/🦀️.rs"]
pub mod change_silo_mu;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the silo properties mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum SiloPropertiesMutation {
    ChangeSiloBulkDensity(change_silo_bulk_density::ChangeSiloBulkDensity),
    ChangeSiloHeight(change_silo_height::ChangeSiloHeight),
    ChangeSiloMu(change_silo_mu::ChangeSiloMu),
    ChangeSiloK(change_silo_k::ChangeSiloK),
    ChangeAssumedSiloPressure(change_assumed_silo_pressure::ChangeAssumedSiloPressure),
}
