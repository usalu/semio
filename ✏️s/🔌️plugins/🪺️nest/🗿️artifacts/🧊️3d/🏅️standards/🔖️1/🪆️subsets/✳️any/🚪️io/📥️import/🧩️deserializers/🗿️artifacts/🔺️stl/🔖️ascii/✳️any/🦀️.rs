//! 🔺️ nest3d ← `s.stdio.stl@ascii` (ASCII or binary bytes).

use super::{part_from_mesh, ImportError, ImportOptions};
use crate::schema::snapshot::Part3d;

/// 📥️ One part from an STL file.
pub fn deserialize(bytes: &[u8], options: &ImportOptions) -> Result<Part3d, ImportError> {
    part_from_mesh(super::super::mesh_formats::import_stl(bytes)?, options)
}
