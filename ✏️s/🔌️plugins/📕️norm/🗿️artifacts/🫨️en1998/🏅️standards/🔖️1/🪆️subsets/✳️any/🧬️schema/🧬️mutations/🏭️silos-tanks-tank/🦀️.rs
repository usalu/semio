//! 🏭️ EN 1998 silos-tanks mutation leaves: tank.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛢️insert-tank/🦀️.rs"]
pub mod insert_tank;
#[path = "../➖️remove-tank/🦀️.rs"]
pub mod remove_tank;
#[path = "../✏️change-tank-height-m/🦀️.rs"]
pub mod change_tank_height_m;
#[path = "../✏️change-tank-radius-m/🦀️.rs"]
pub mod change_tank_radius_m;
#[path = "../✏️change-tank-permanent-gk-n/🦀️.rs"]
pub mod change_tank_permanent_gk_n;
#[path = "../✏️change-tank-content-qk-n/🦀️.rs"]
pub mod change_tank_content_qk_n;
#[path = "../✏️change-tank-content-category/🦀️.rs"]
pub mod change_tank_content_category;
#[path = "🛢️shell-events.rs"]
pub mod shell_events;
#[path = "../🛢️open-tank-shell-assessment/🦀️.rs"]
pub mod open_tank_shell_assessment;
#[path = "../🛢️withdraw-tank-shell-assessment/🦀️.rs"]
pub mod withdraw_tank_shell_assessment;
#[path = "../🛢️document-tank-shell-section/🦀️.rs"]
pub mod document_tank_shell_section;
#[path = "../🛢️withdraw-tank-shell-section/🦀️.rs"]
pub mod withdraw_tank_shell_section;
#[path = "../🛢️record-tank-shell-basis/🦀️.rs"]
pub mod record_tank_shell_basis;
#[path = "../🛢️record-tank-shell-roster-evidence/🦀️.rs"]
pub mod record_tank_shell_roster_evidence;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the silos tanks tank mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum SilosTanksTankMutation {
    OpenTankShellAssessment(open_tank_shell_assessment::OpenTankShellAssessment),
    WithdrawTankShellAssessment(withdraw_tank_shell_assessment::WithdrawTankShellAssessment),
    DocumentTankShellSection(document_tank_shell_section::DocumentTankShellSection),
    WithdrawTankShellSection(withdraw_tank_shell_section::WithdrawTankShellSection),
    RecordTankShellBasis(record_tank_shell_basis::RecordTankShellBasis),
    RecordTankShellRosterEvidence(record_tank_shell_roster_evidence::RecordTankShellRosterEvidence),
    InsertTank(insert_tank::InsertTank),
    RemoveTank(remove_tank::RemoveTank),
    ChangeTankHeightM(change_tank_height_m::ChangeTankHeightM),
    ChangeTankRadiusM(change_tank_radius_m::ChangeTankRadiusM),
    ChangeTankPermanentGkN(change_tank_permanent_gk_n::ChangeTankPermanentGkN),
    ChangeTankContentQkN(change_tank_content_qk_n::ChangeTankContentQkN),
    ChangeTankContentCategory(change_tank_content_category::ChangeTankContentCategory),
}
