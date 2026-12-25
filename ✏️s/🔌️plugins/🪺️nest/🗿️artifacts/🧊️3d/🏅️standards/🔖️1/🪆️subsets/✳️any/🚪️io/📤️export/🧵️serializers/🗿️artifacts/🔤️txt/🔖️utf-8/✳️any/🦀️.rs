//! 🔤️ nest3d → `s.stdio.txt@utf-8`, the readable packing report.

use super::super::mesh_formats::{report_text, Locale};
use super::{report, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 📤️ The report in English or German.
pub fn serialize(document: &Nest3dSnapshot, locale: Locale) -> Result<String, ExportError> {
    Ok(report_text(&report(document)?, locale))
}
