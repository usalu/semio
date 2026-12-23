//! 🖼️ grid3d → `s.stdio.png@1.2`: the semio mesh subset's isometric view, which is `+z` up, so the `+y` up document is turned first.
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

pub fn serialize_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    let mut upright = mesh.clone();
    for point in upright.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives).flat_map(|primitive| &mut primitive.positions) {
        (point.y, point.z) = (-point.z, point.y);
    }
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&upright, SemioMeshFormat::Png)
}
