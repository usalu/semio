//! 📥️ Deserialize `s.stdio.semio/v1/mesh` from `s.stdio.ply/1.0/*` — geometry-only, but unlike
//! OBJ/STL, PLY's `face` element indices genuinely reference a SHARED `vertex` element pool
//! (single-indexed, exactly matching `SemioPrimitive`'s own shape) — so this leaf produces a REAL
//! indexed mesh, not a flattened triangle soup.
//!
//! Reads the conventional (real-world, not spec-mandated but near-universal — Stanford/PLY
//! reference tooling) `vertex` element columns `x`/`y`/`z` (mandatory), `nx`/`ny`/`nz` (normals,
//! all-or-nothing), `red`/`green`/`blue`[/`alpha`] (colors, all-or-nothing; integer scalar kinds
//! are range-normalized to `[0,1]`, e.g. `uchar` `/255`), `u`/`v` or `s`/`t` (texcoords,
//! all-or-nothing — either spelling accepted); and the `face` element's list property named
//! `vertex_indices` or `vertex_index` (both real-world spellings).
//!
//! 🔖 Documented lossiness:
//! - No `face` element -> the file is a point cloud: topology `Points`, `indices` stays empty
//!   (same "empty means sequential" convention the gltf/stl/obj sibling leaves use).
//! - `face` element present -> topology `Triangles`; n-gon face rows (>3 indices) are
//!   fan-triangulated the same way the OBJ sibling leaf does.
//! - Any OTHER `element` (PLY's generic element/property system allows arbitrary named blocks) is
//!   dropped — `SemioMeshSnapshot` has no place for unmodeled per-element data.
//! - No color/PBR/texture-byte concept beyond flat per-vertex RGBA -> `materials`/`textures` stay
//!   empty, `material_id` stays `None`.

use semio_s_artifact_stdio_semio_base::{dropped, IoFidelity, Noticed};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioUv;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_ply::schema::snapshot::{PlyProperty, PlyScalarType, PlyValue};
use semio_s_artifact_stdio_ply::PlySnapshot;

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ply", standard: StandardId("1.0"), subset: SubsetId::ANY };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("mesh") };

//#region 🔖️ValueHelpers
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn property_index(properties: &[PlyProperty], name: &str) -> Option<usize> {
    properties.iter().position(|p| p.name() == name)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn scalar_kind_of(properties: &[PlyProperty], idx: usize) -> Option<PlyScalarType> {
    match &properties[idx] {
        PlyProperty::Scalar { kind, .. } => Some(*kind),
        PlyProperty::List { .. } => None,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn value_as_f64(v: &PlyValue) -> Result<f64, String> {
    match v {
        PlyValue::Char(x) => Ok(*x as f64),
        PlyValue::UChar(x) => Ok(*x as f64),
        PlyValue::Short(x) => Ok(*x as f64),
        PlyValue::UShort(x) => Ok(*x as f64),
        PlyValue::Int(x) => Ok(*x as f64),
        PlyValue::UInt(x) => Ok(*x as f64),
        PlyValue::Float(x) => Ok(*x as f64),
        PlyValue::Double(x) => Ok(*x),
        PlyValue::List(_) => Err("expected a scalar PlyValue, found a List".into()),
    }
}

/// 🎨️ Range-normalizes an integer color channel to `[0,1]`; float/double channels pass through
/// (already-normalized, the near-universal real-world convention).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn normalize_color_channel(v: f64, kind: PlyScalarType) -> f64 {
    match kind {
        PlyScalarType::Char => (v / 127.0).max(-1.0),
        PlyScalarType::UChar => v / 255.0,
        PlyScalarType::Short => (v / 32767.0).max(-1.0),
        PlyScalarType::UShort => v / 65535.0,
        PlyScalarType::Int | PlyScalarType::UInt | PlyScalarType::Float | PlyScalarType::Double => v,
    }
}
//#endregion 🔖️ValueHelpers

pub struct SemioMeshFromPly;

impl ArtifactDeserializer for SemioMeshFromPly {
    type From = PlySnapshot;
    type Into = SemioMeshSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;

    async fn deserialize_noticed(from: &Self::From) -> Result<Noticed<Self::Into>, store::PackError> {
        let mut out = Noticed::plain(Self::deserialize(from).await?);
        out = dropped(out, "semio.mesh-ply.elements", from.elements.iter().filter(|element| element.name != "vertex" && element.name != "face").count(), "unknown PLY elements were dropped.", "Unbekannte PLY-Elemente wurden verworfen.");
        out = dropped(out, "semio.mesh-ply.comments", from.comments.len(), "PLY comments were dropped.", "PLY-Kommentare wurden verworfen.");
        Ok(out)
    }

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let vertex_el = from.elements.iter().find(|e| e.name == "vertex").ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromPly: file has no 'vertex' element")))?;

        let x_idx = property_index(&vertex_el.properties, "x").ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromPly: 'vertex' element has no 'x' property")))?;
        let y_idx = property_index(&vertex_el.properties, "y").ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromPly: 'vertex' element has no 'y' property")))?;
        let z_idx = property_index(&vertex_el.properties, "z").ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromPly: 'vertex' element has no 'z' property")))?;

        let normal_idx = ["nx", "ny", "nz"].iter().map(|n| property_index(&vertex_el.properties, n)).collect::<Option<Vec<_>>>();
        let color_idx: Option<Vec<usize>> = ["red", "green", "blue"].iter().map(|n| property_index(&vertex_el.properties, n)).collect();
        let alpha_idx = property_index(&vertex_el.properties, "alpha");
        let uv_idx = ["u", "v"].iter().map(|n| property_index(&vertex_el.properties, n)).collect::<Option<Vec<_>>>().or_else(|| ["s", "t"].iter().map(|n| property_index(&vertex_el.properties, n)).collect::<Option<Vec<_>>>());

        let read =
            |row_idx: usize, prop_idx: usize| -> Result<f64, store::PackError> { value_as_f64(&vertex_el.rows[row_idx].values[prop_idx]).map_err(|e| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromPly: row {row_idx} property {prop_idx}: {e}")))) };

        let mut positions = Vec::with_capacity(vertex_el.rows.len());
        let mut normals = Vec::new();
        let mut colors = Vec::new();
        let mut uvs = Vec::new();
        for i in 0..vertex_el.rows.len() {
            positions.push(SemioPoint3 { x: read(i, x_idx)?, y: read(i, y_idx)?, z: read(i, z_idx)? });
            if let Some(ns) = &normal_idx {
                normals.push(SemioPoint3 { x: read(i, ns[0])?, y: read(i, ns[1])?, z: read(i, ns[2])? });
            }
            if let Some(cs) = &color_idx {
                let kind = scalar_kind_of(&vertex_el.properties, cs[0]).unwrap_or(PlyScalarType::Float);
                let a = match alpha_idx {
                    Some(ai) => normalize_color_channel(read(i, ai)?, scalar_kind_of(&vertex_el.properties, ai).unwrap_or(PlyScalarType::Float)) as f32,
                    None => 1.0,
                };
                colors.push(SemioRgba { r: normalize_color_channel(read(i, cs[0])?, kind) as f32, g: normalize_color_channel(read(i, cs[1])?, kind) as f32, b: normalize_color_channel(read(i, cs[2])?, kind) as f32, a });
            }
            if let Some(us) = &uv_idx {
                uvs.push(SemioUv { u: read(i, us[0])?, v: read(i, us[1])? });
            }
        }

        let face_el = from.elements.iter().find(|e| e.name == "face");
        let (topology, indices) = match face_el {
            None => (SemioTopology::Points, Vec::new()),
            Some(face_el) => {
                let list_idx = property_index(&face_el.properties, "vertex_indices")
                    .or_else(|| property_index(&face_el.properties, "vertex_index"))
                    .ok_or_else(|| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "SemioMeshFromPly: 'face' element has no 'vertex_indices'/'vertex_index' list property")))?;
                let mut indices = Vec::new();
                for (ri, row) in face_el.rows.iter().enumerate() {
                    let list = match &row.values[list_idx] {
                        PlyValue::List(items) => items,
                        _ => return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromPly: face row {ri} 'vertex_indices' is not a List")))),
                    };
                    if list.len() < 3 {
                        return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromPly: face row {ri} has {} indices, need at least 3", list.len()))));
                    }
                    let face_indices: Vec<u32> = list.iter().map(|v| value_as_f64(v).map(|f| f as u32)).collect::<Result<_, _>>().map_err(|e| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("SemioMeshFromPly: face row {ri}: {e}"))))?;
                    for i in 1..face_indices.len() - 1 {
                        indices.push(face_indices[0]);
                        indices.push(face_indices[i]);
                        indices.push(face_indices[i + 1]);
                    }
                }
                (SemioTopology::Triangles, indices)
            }
        };

        let primitive = SemioPrimitive { id: "mesh-0-prim-0".to_string(), topology, positions, normals, uvs, colors, indices, material_id: None };
        Ok(SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: vec![SemioMesh { id: "mesh-0".to_string(), primitives: vec![primitive] }], materials: Vec::new(), textures: Vec::new() })
    }
}

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
