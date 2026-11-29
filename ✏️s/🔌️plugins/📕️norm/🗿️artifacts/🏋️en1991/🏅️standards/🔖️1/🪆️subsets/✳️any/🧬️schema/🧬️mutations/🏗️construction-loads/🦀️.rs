//! 🏗 EN 1991 construction loads mutation leaves: construction load, construction load kind, construction load magnitude and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-construction-load-stage/🦀️.rs"]
pub mod change_construction_load_stage;
#[path = "../🏗️change-construction-load-kind/🦀️.rs"]
pub mod change_construction_load_kind;
#[path = "../🏗️change-construction-load-magnitude/🦀️.rs"]
pub mod change_construction_load_magnitude;
#[path = "../🏗️insert-construction-load/🦀️.rs"]
pub mod insert_construction_load;
#[path = "../🏗️remove-construction-load/🦀️.rs"]
pub mod remove_construction_load;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the construction loads mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ConstructionLoadsMutation {
    ChangeConstructionLoadStage(change_construction_load_stage::ChangeConstructionLoadStage),
    ChangeConstructionLoadKind(change_construction_load_kind::ChangeConstructionLoadKind),
    ChangeConstructionLoadMagnitude(change_construction_load_magnitude::ChangeConstructionLoadMagnitude),
    InsertConstructionLoad(insert_construction_load::InsertConstructionLoad),
    RemoveConstructionLoad(remove_construction_load::RemoveConstructionLoad),
}
