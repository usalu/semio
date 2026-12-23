//! 🔺️ lowpoly -> stl
//!
//! STL, ASCII or binary: every chosen object in world space, triangulated, one facet per triangle with its unit face normal.
//!
//! 🔖 `IoFidelity::Lossy`: STL is one triangle soup — object boundaries, names, n-gons, UVs, colours, paint and transforms (applied) do not survive.
use crate::scene::{export_objects, text_error, ExportOptions, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_inferences::triangle_normal;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_stl::engine::{encode_stl_ascii, encode_stl_binary};
use semio_s_artifact_stdio_stl::schema::snapshot::StlTriangle;
use semio_s_artifact_stdio_stl::StlSnapshot;

pub fn soup(objects: &[SceneObject]) -> StlSnapshot {
    let mut stl = StlSnapshot { solid_name: "lowpoly".into(), ..Default::default() };
    for object in objects {
        for face in &object.faces {
            for triple in crate::scene::triangles_of(&object.positions, face) {
                let vertices = triple.map(|i| object.positions[face.corners[i].vertex as usize].map(f64::from));
                stl.triangles.push(StlTriangle { normal: triangle_normal(vertices[0], vertices[1], vertices[2]), vertices });
            }
        }
    }
    stl
}

pub fn export(snapshot: &LowpolySnapshot, options: &ExportOptions, binary: bool) -> Result<Vec<u8>, SceneError> {
    let stl = soup(&export_objects(snapshot, &ExportOptions { apply_transforms: true, ..options.clone() })?);
    Ok(if binary { encode_stl_binary(&stl) } else { encode_stl_ascii(&stl).into_bytes() })
}

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<StlSnapshot, semio_framework_diagnostic::TextError> {
    Ok(soup(&export_objects(snapshot, &ExportOptions { apply_transforms: true, ..Default::default() }).map_err(text_error)?))
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(encode_stl_ascii(&serialize(snapshot)?).into_bytes())
}
