//! 📐️ generation3d ← `s.stdio.step@ap214`: every solid of the file is tessellated at its declared metric unit and becomes an editable polygon input in metres.
use semio_framework_3d_brep_engine::Brep;
use semio_framework_3d_brep_engine_solid_exchange::SolidImporter;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_procedural_3d_mesh_bridge::{import_semio_mesh, io_error};
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::obj::v3_0::any::SemioMeshFromObj;
use semio_s_artifact_stdio_step::geometry::StepSolidImporter;

/// 📏️ Largest distance in metres between a curved face and its triangles.
pub const STEP_TESSELLATION_METRES: f64 = 1.0e-3;

pub fn mesh_from_bytes(bytes: &[u8]) -> Result<SemioMeshSnapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| io_error(format!("generation3d←step: step is not valid utf-8: {error}")))?;
    let scale = semio_s_artifact_stdio_step::step_length_in_metres(text).map_err(|error| io_error(format!("generation3d←step: {error}")))?.ok_or_else(|| io_error("generation3d←step: the file must declare one supported metric length unit"))?;
    let deflection = STEP_TESSELLATION_METRES / scale;
    let mut kernel = Brep::new();
    let shapes = ::semio_framework_async::poll::resolve_ready(StepSolidImporter.import(&mut kernel, bytes, deflection)).map_err(|error| io_error(format!("generation3d←step: {error}")))?;
    if shapes.is_empty() {
        return Err(io_error("generation3d←step: the file holds no solid"));
    }
    let mut snapshot = SemioMeshSnapshot::default();
    for (index, shape) in shapes.iter().enumerate() {
        let part = |error: String| io_error(format!("generation3d←step: shape {index}: {error}"));
        let obj = kernel.export_obj_sync(std::slice::from_ref(shape), deflection).map_err(|error| part(error.to_string()))?;
        let decoded = semio_s_artifact_stdio_obj::engine::decode_obj(&obj).map_err(|error| part(error.to_string()))?;
        let surface = ::semio_framework_async::poll::resolve_ready(SemioMeshFromObj::deserialize(&decoded)).map_err(|error| part(error.to_string()))?;
        for mut mesh in surface.meshes {
            mesh.id = format!("solid-{index}-{}", mesh.id);
            for primitive in &mut mesh.primitives {
                primitive.id = format!("solid-{index}-{}", primitive.id);
                for point in &mut primitive.positions {
                    point.x *= scale;
                    point.y *= scale;
                    point.z *= scale;
                }
            }
            snapshot.schema = surface.schema.clone();
            snapshot.meshes.push(mesh);
        }
    }
    Ok(snapshot)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Generation3dSnapshot, semio_framework_diagnostic::TextError> {
    import_semio_mesh(&mesh_from_bytes(bytes)?)
}
