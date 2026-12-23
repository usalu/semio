//! 📤️ Serialize `s.stdio.semio/v1/mesh` into `s.stdio.ply/1.0/*` — mirror of the sibling
//! deserializer leaf. All meshes/primitives merge into ONE `vertex` element (a real shared index
//! pool — `SemioPrimitive.indices`, when present, map straight across since PLY face indices are
//! already single-indexed against the vertex element, exactly like `SemioPrimitive`) plus ONE
//! `face` element for every `Triangles` primitive's triangles; `Points` primitives contribute
//! vertex rows with no face rows (a real, valid PLY point cloud within a mesh-shaped file).
//!
//! 🔖 Documented lossiness:
//! - `Lines`/`LineStrip`/`TriangleStrip`/`TriangleFan` topology has no PLY face-list counterpart
//!   this codec defines -> hard `Err` (never silently coerced to `Triangles`).
//! - PLY's single `vertex` element has ONE shared column set for every row — if some primitives
//!   carry `normals`/`uvs`/`colors` and others don't, there is no honest per-primitive column to
//!   emit; export requires uniform presence (all-or-none) of each attribute across every
//!   primitive and hard-errors on a real mismatch rather than zero-filling (which would look like
//!   fabricated geometry data to a downstream reader).
//! - `material_id` is dropped (PLY has no material/name-reference concept in this schema, unlike
//!   OBJ's `usemtl`).
//! - Colors are written as `uchar` `red`/`green`/`blue`[/`alpha`] (`round(channel * 255)`,
//!   clamped `[0,255]`) — the near-universal real-world PLY color convention.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioTopology};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_ply::schema::snapshot::{PlyElement, PlyFormat, PlyProperty, PlyRow, PlyScalarType, PlyValue};
use semio_s_artifact_stdio_ply::PlySnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ply", standard: StandardId("1.0"), subset: SubsetId::ANY };

//#region 🔖️UniformPresence
/// 🧭️ PLY's single `vertex` element needs one shared column set; a real, honest mismatch (some
/// primitives populate an attribute, others don't) is a hard error, never a silent zero-fill.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn check_uniform_presence(meshes: &[SemioMesh]) -> Result<(bool, bool, bool), String> {
    let mut normals: Option<bool> = None;
    let mut uvs: Option<bool> = None;
    let mut colors: Option<bool> = None;
    for mesh in meshes {
        for prim in &mesh.primitives {
            let (n, u, c) = (!prim.normals.is_empty(), !prim.uvs.is_empty(), !prim.colors.is_empty());
            for (seen, now, label) in [(&mut normals, n, "normals"), (&mut uvs, u, "uvs"), (&mut colors, c, "colors")] {
                match seen {
                    Some(existing) if *existing != now => return Err(format!("primitive {:?} disagrees with an earlier primitive on whether {label} is populated -- PLY's vertex element needs a uniform column set", prim.id)),
                    Some(_) => {}
                    None => *seen = Some(now),
                }
            }
        }
    }
    Ok((normals.unwrap_or(false), uvs.unwrap_or(false), colors.unwrap_or(false)))
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn clamp_u8(v: f32) -> u8 {
    (v * 255.0).round().clamp(0.0, 255.0) as u8
}
//#endregion 🔖️UniformPresence

pub struct SemioMeshToPly;

impl ArtifactSerializer for SemioMeshToPly {
    type From = SemioMeshSnapshot;
    type Into = PlySnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn serialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::serialize(from).await?);
        let primitives: Vec<_> = from.meshes.iter().flat_map(|mesh| &mesh.primitives).collect();
        out = dropped(out, "semio.mesh-ply.materials", from.materials.len(), "materials were dropped.", "Materialien wurden verworfen.");
        out = dropped(out, "semio.mesh-ply.textures", from.textures.len(), "textures were dropped.", "Texturen wurden verworfen.");
        out = dropped(out, "semio.mesh-ply.primitives", primitives.len().saturating_sub(1), "primitive or mesh boundaries were merged away.", "Primitiv- oder Netzgrenzen sind beim Zusammenführen entfallen.");
        Ok(out)
    }

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let (has_normals, has_uvs, has_colors) = check_uniform_presence(&from.meshes).map_err(|e| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: {e}"))))?;

        let mut properties = vec![PlyProperty::Scalar { name: "x".into(), kind: PlyScalarType::Float }, PlyProperty::Scalar { name: "y".into(), kind: PlyScalarType::Float }, PlyProperty::Scalar { name: "z".into(), kind: PlyScalarType::Float }];
        if has_normals {
            properties.push(PlyProperty::Scalar { name: "nx".into(), kind: PlyScalarType::Float });
            properties.push(PlyProperty::Scalar { name: "ny".into(), kind: PlyScalarType::Float });
            properties.push(PlyProperty::Scalar { name: "nz".into(), kind: PlyScalarType::Float });
        }
        if has_colors {
            properties.push(PlyProperty::Scalar { name: "red".into(), kind: PlyScalarType::UChar });
            properties.push(PlyProperty::Scalar { name: "green".into(), kind: PlyScalarType::UChar });
            properties.push(PlyProperty::Scalar { name: "blue".into(), kind: PlyScalarType::UChar });
            properties.push(PlyProperty::Scalar { name: "alpha".into(), kind: PlyScalarType::UChar });
        }
        if has_uvs {
            properties.push(PlyProperty::Scalar { name: "u".into(), kind: PlyScalarType::Float });
            properties.push(PlyProperty::Scalar { name: "v".into(), kind: PlyScalarType::Float });
        }

        let mut vertex_rows: Vec<PlyRow> = Vec::new();
        let mut face_rows: Vec<PlyRow> = Vec::new();

        for mesh in &from.meshes {
            for prim in &mesh.primitives {
                if !matches!(prim.topology, SemioTopology::Triangles | SemioTopology::Points) {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::UnsupportedOwner, format!("SemioMeshToPly: primitive {:?} has topology {:?}; this codec only exports Triangles/Points", prim.id, prim.topology))));
                }
                if prim.positions.is_empty() {
                    return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: primitive {:?} has no positions", prim.id))));
                }
                let base = vertex_rows.len() as u32;
                for (i, p) in prim.positions.iter().enumerate() {
                    let mut values = vec![PlyValue::Float(p.x as f32), PlyValue::Float(p.y as f32), PlyValue::Float(p.z as f32)];
                    if has_normals {
                        let n = prim.normals.get(i).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: primitive {:?} missing normal at index {i}", prim.id))))?;
                        values.push(PlyValue::Float(n.x as f32));
                        values.push(PlyValue::Float(n.y as f32));
                        values.push(PlyValue::Float(n.z as f32));
                    }
                    if has_colors {
                        let c = prim.colors.get(i).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: primitive {:?} missing color at index {i}", prim.id))))?;
                        values.push(PlyValue::UChar(clamp_u8(c.r)));
                        values.push(PlyValue::UChar(clamp_u8(c.g)));
                        values.push(PlyValue::UChar(clamp_u8(c.b)));
                        values.push(PlyValue::UChar(clamp_u8(c.a)));
                    }
                    if has_uvs {
                        let uv = prim.uvs.get(i).ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: primitive {:?} missing uv at index {i}", prim.id))))?;
                        values.push(PlyValue::Float(uv.u as f32));
                        values.push(PlyValue::Float(uv.v as f32));
                    }
                    vertex_rows.push(PlyRow { values });
                }

                if prim.topology == SemioTopology::Triangles {
                    let corner_indices: Vec<u32> = if !prim.indices.is_empty() {
                        if prim.indices.len() % 3 != 0 {
                            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: primitive {:?} indices length {} is not a multiple of 3", prim.id, prim.indices.len()))));
                        }
                        prim.indices.clone()
                    } else {
                        if prim.positions.len() % 3 != 0 {
                            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshToPly: non-indexed primitive {:?} has {} positions, not a multiple of 3", prim.id, prim.positions.len()))));
                        }
                        (0..prim.positions.len() as u32).collect()
                    };
                    for tri in corner_indices.chunks(3) {
                        let list = tri.iter().map(|&i| PlyValue::Int((base + i) as i32)).collect();
                        face_rows.push(PlyRow { values: vec![PlyValue::List(list)] });
                    }
                }
            }
        }

        let vertex_count = u64::try_from(vertex_rows.len()).map_err(|_| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshToPly: vertex count exceeds u64")))?;
        let mut elements = vec![PlyElement { name: "vertex".into(), count: vertex_count, properties, rows: vertex_rows }];
        if !face_rows.is_empty() {
            let face_count = u64::try_from(face_rows.len()).map_err(|_| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshToPly: face count exceeds u64")))?;
            elements.push(PlyElement { name: "face".into(), count: face_count, properties: vec![PlyProperty::List { name: "vertex_indices".into(), count_kind: PlyScalarType::UChar, value_kind: PlyScalarType::Int }], rows: face_rows });
        }

        Ok(PlySnapshot { schema: "stdio.ply".into(), format: PlyFormat::Ascii, comments: Vec::new(), elements })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
