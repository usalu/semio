//! 🔣️ nest3d → `s.stdio.json@rfc8259`, the language-neutral packing report.

use super::super::mesh_formats::report_json;
use super::{report, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 📤️ The report as camelCase JSON.
pub fn serialize(document: &Nest3dSnapshot) -> Result<String, ExportError> {
    Ok(report_json(&report(document)?))
}
