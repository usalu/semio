use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io as io_root;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Serializer};
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use semio_plugin::{ ArtifactSerializer};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;

/// 🎯️ The foreign dialect this leaf writes.
pub const GLTF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId::ANY };

/// 🧵️ `s.remodel.remodeling@1/*` → `s.stdio.gltf@2.0/*` — `results.mesh` with its baked colour texture as
/// a self-contained GLB container through stdio's real `SemioMeshToGltf` serializer + `gltf::engine::encode_glb`.
/// `IoFidelity::Lossy`: only the surface travels.
pub struct RemodelingIntoGltf;

impl Serializer<RemodelingSnapshot> for RemodelingIntoGltf {
    const INTO: Dialect = GLTF_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &RemodelingSnapshot, _: &ArchiveChildren, _control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut semio = io_root::scene_textured_mesh_semio(from).map_err(|reason| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→gltf: nothing to export: {reason}"))))?;
        io_root::world_to_gltf(&mut semio);
        let gltf = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&semio)).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→gltf: {error}"))))?;
        let bytes = encode_glb(&gltf).map_err(|error| IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("remodeling→gltf: {error}"))))?;
        Ok(IoOutcome::clean(IoPayload::Binary(bytes)))
    }
}

/// 🧩️ Encodes the committed component assembly as shared glTF meshes and named occurrences.
/// The reconstructed-result serializer remains separate; unsupported component styles are refused.
pub fn export_component_assembly_glb(scene: &RemodelingSnapshot) -> Result<Vec<u8>, String> {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfNode, GltfScene};
    let assembly = scene.component_assembly.as_ref().ok_or("no component assembly")?;
    if assembly.components.is_empty() || assembly.instances.is_empty() || assembly.components.len() > 64 || assembly.instances.len() > 256 { return Err("component assembly exceeds the bounded export envelope".into()); }
    let mut bytes = 0usize;
    for component in &assembly.components {
        let artifact = scene.durable_artifacts.get(&component.mesh.child_id).ok_or("component mesh is absent")?;
        for chunk in &artifact.chunks { bytes = bytes.checked_add(chunk.0.len()).filter(|length| *length <= 2 * 1024 * 1024).ok_or("component geometry exceeds the bounded export envelope")?; }
    }
    assembly.validate_references(&scene.durable_artifacts).map_err(str::to_owned)?;
    let placement = &scene.placement;
    if !placement.translation.iter().chain(&placement.rotation_wxyz).chain([&placement.scale]).all(|value| value.is_finite()) || placement.scale == 0.0 || (placement.rotation_wxyz.iter().map(|value| value * value).sum::<f64>() - 1.0).abs() > 1e-6 { return Err("invalid document placement".into()); }
    let mut semio = None;
    for component in &assembly.components {
        let mesh = resolve_bounded_remodeling_mesh(&scene.durable_artifacts, &component.mesh).ok_or("component mesh is invalid")?;
        if mesh.paint_texture_base64.is_some() || (!mesh.colors.is_empty() && mesh.colors.len() != mesh.positions.len()) { return Err("component texture or alpha is not supported by this export".into()); }
        let mut part = io_root::mesh_data_to_textured_semio_mesh(&mesh)?;
        let item = part.meshes.first_mut().ok_or("component mesh is empty")?;
        item.id = component.id.clone();
        if let Some(output) = semio.as_mut() {
            let output: &mut semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot = output;
            output.meshes.extend(part.meshes);
        } else { semio = Some(part); }
    }
    let semio = semio.ok_or("no component meshes")?;
    let mut gltf = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(&semio)).map_err(|error| error.to_string())?;
    let [w, x, y, z] = placement.rotation_wxyz;
    let mut nodes = vec![
        GltfNode { name: Some("Z-up to glTF Y-up".into()), rotation: Some([-std::f64::consts::FRAC_1_SQRT_2, 0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2]), children: vec![1], ..Default::default() },
        GltfNode { name: Some("Document placement".into()), translation: Some(placement.translation), rotation: Some([x,y,z,w]), scale: Some([placement.scale; 3]), children: (2..2 + assembly.instances.len()).collect(), ..Default::default() },
    ];
    for instance in &assembly.instances {
        let mesh = assembly.components.iter().position(|component| component.id == instance.component_id).ok_or("unknown component")?;
        let [w, x, y, z] = instance.rotation_wxyz;
        nodes.push(GltfNode { name: Some(instance.id.clone()), mesh: Some(mesh), translation: Some(instance.translation), rotation: Some([x,y,z,w]), scale: Some(instance.scale), ..Default::default() });
    }
    gltf.document.nodes = nodes;
    gltf.document.scenes = vec![GltfScene { nodes: vec![0], ..Default::default() }];
    gltf.document.scene = Some(0);
    encode_glb(&gltf).map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod assembly_tests;
