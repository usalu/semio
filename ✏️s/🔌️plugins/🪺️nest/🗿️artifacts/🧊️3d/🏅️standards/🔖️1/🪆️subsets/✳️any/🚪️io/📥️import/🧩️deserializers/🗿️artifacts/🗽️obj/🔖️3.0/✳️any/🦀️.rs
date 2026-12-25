//! 🗽️ nest3d ← `s.stdio.obj@3.0`.

use super::{part_from_mesh, ImportError, ImportOptions};
use crate::schema::snapshot::Part3d;

/// 📥️ One part from an OBJ file; all objects in it form one mesh.
pub fn deserialize(bytes: &[u8], options: &ImportOptions) -> Result<Part3d, ImportError> {
    part_from_mesh(super::super::mesh_formats::import_obj(bytes)?, options)
}
