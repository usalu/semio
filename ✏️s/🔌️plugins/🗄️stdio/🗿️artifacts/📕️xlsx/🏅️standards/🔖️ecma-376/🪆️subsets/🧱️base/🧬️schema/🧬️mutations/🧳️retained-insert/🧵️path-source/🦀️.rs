//! 🧵️ Original worksheet-path source for a retained scalar insertion.

use super::xlsx_inferences::cell_address::XlsxCellVacancyAddress;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, retained_clone::RetainedCloneRef};

/// 🧵️ Framework-owned resumable clone, publication, recovery and retirement of the exact path.
pub type ScalarPathStage = semio_framework_replication_retained_field_prep::RetainedFieldPreparation<String>;

/// 📏️ Quotes the fixed source projection before the framework issues the path clone.
pub fn scalar_path_projection_demand() -> semio_framework_value::RetirementDemand { RetainedCloneRef::<XlsxCellVacancyAddress>::projection_demand::<String>() }

/// 📍️ Projects the exact authored worksheet path under a paid source grant.
pub fn project_scalar_path<'a>(address: RetainedCloneRef<'a, XlsxCellVacancyAddress>, grant: RetainedCloneGrant, maximum_work: u64) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, String>, RetainedCloneProgress)>> {
    address.project_paid(0, 1, maximum_work, grant, |value| RetainedWorkOutcome { result: Ok(&value.worksheet.part_path), work: 1 })
}
