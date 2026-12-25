//! 📊️ nest3d → `s.stdio.csv@rfc4180`, the packing list.

use super::super::mesh_formats::{export_packing_csv, Locale};
use super::{placed_items, ExportError};
use crate::schema::snapshot::Nest3dSnapshot;

/// 📤️ One row per placed copy, headed in the stated language.
pub fn serialize(document: &Nest3dSnapshot, locale: Locale) -> Result<String, ExportError> {
    Ok(export_packing_csv(&placed_items(document)?, locale)?)
}
