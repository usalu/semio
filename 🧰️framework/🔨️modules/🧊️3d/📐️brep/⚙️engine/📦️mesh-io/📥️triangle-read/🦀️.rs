//! 📥️ STL and OBJ text or bytes read into one triangle mesh, a bounded number of records per turn.

use super::*;

/// 📖️ One resumable read over its own source; [`import_stl`] and [`import_obj`] are its one-turn drains.
pub enum TriangleRead {
    Binary { data: Vec<u8>, reader: BinaryStlReader },
    Ascii { text: String, offset: usize, mesh: TriangleMesh, normal: Vec3 },
    Obj { text: String, reader: Box<ObjTextReader> },
}

impl TriangleRead {
    /// 🔺️ Reads STL, binary or ASCII as its bytes say.
    pub fn stl(data: Vec<u8>) -> Result<Self, KernelError> {
        if is_ascii_stl(&data) {
            let text = String::from_utf8(data).map_err(|e| KernelError::Operation(format!("ascii stl utf-8: {e}")))?;
            Ok(Self::Ascii { text, offset: 0, mesh: TriangleMesh::default(), normal: Vec3::Z })
        } else {
            let reader = BinaryStlReader::new(&data, usize::MAX).map_err(KernelError::Operation)?;
            Ok(Self::Binary { data, reader })
        }
    }

    /// 🔤️ Reads OBJ text.
    pub fn obj(text: String) -> Self {
        Self::Obj { text, reader: Box::default() }
    }

    /// 👣️ Advances by at most `budget` records; answers the mesh once.
    pub fn step(&mut self, budget: usize) -> Result<Option<TriangleMesh>, KernelError> {
        match self {
            Self::Binary { data, reader } => reader.step(data, budget).map(|mesh| mesh.map(|mesh| mesh_from_mesh_data(&mesh))).map_err(KernelError::Operation),
            Self::Obj { text, reader } => reader.step(text, budget).map(|mesh| mesh.map(|mesh| mesh_from_mesh_data(&mesh))).map_err(KernelError::Operation),
            Self::Ascii { text, offset, mesh, normal } => {
                for line in text[*offset..].split_inclusive('\n').take(budget) {
                    *offset += line.len();
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("facet normal") {
                        *normal = parse_vec3_token(rest)?;
                    } else if let Some(rest) = trimmed.strip_prefix("vertex") {
                        mesh.indices.push(mesh.positions.len() as u32);
                        mesh.positions.push(parse_point3_token(rest)?);
                        mesh.normals.push(*normal);
                    }
                }
                if *offset < text.len() {
                    return Ok(None);
                }
                if mesh.positions.is_empty() {
                    return Err(KernelError::Operation("ascii stl has no vertices".into()));
                }
                Ok(Some(std::mem::take(mesh)))
            }
        }
    }
}
