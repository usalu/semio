//! 🥶️ EN 1993 thin walled mutation leaves.

//#region 🪢️Mounts
#![allow(async_fn_in_trait)]
#[path = "../➕️insert-cold-formed-member/🦀️.rs"]
pub mod insert_cold_formed_member;
#[path = "../➕️insert-plated-panel/🦀️.rs"]
pub mod insert_plated_panel;
#[path = "../➕️insert-silo-shell/🦀️.rs"]
pub mod insert_silo_shell;
#[path = "../➖️remove-cold-formed-member/🦀️.rs"]
pub mod remove_cold_formed_member;
#[path = "../➖️remove-plated-panel/🦀️.rs"]
pub mod remove_plated_panel;
#[path = "../➖️remove-silo-shell/🦀️.rs"]
pub mod remove_silo_shell;
//#endregion 🪢️Mounts


extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🥶️thin-walled` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ThinWalledMutation {
    InsertColdFormedMember(insert_cold_formed_member::InsertColdFormedMember),
    RemoveColdFormedMember(remove_cold_formed_member::RemoveColdFormedMember),
    InsertPlatedPanel(insert_plated_panel::InsertPlatedPanel),
    RemovePlatedPanel(remove_plated_panel::RemovePlatedPanel),
    InsertSiloShell(insert_silo_shell::InsertSiloShell),
    RemoveSiloShell(remove_silo_shell::RemoveSiloShell),
}
//#endregion 🔖️Group
