//! 🔺️ shooting <- `s.stdio.semio@v1/mesh`: one embedded GLB asset per mesh, unplaced, so each keeps its hub coordinates on screen.

use super::shooting_into_semio_mesh::{loss, SEMIO_MESH_DIALECT};
use crate::{ShootingAsset, ShootingSnapshot};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use semio_framework_artifact_reference::Dialect;

fn invalid(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

/// 📦️ An asset holding `mesh` with the materials and textures it uses, as a GLB `data:` URL.
pub fn glb_asset(hub: &SemioMeshSnapshot, mesh: &SemioMesh, id: String) -> IoResult<ShootingAsset> {
    let materials = hub.materials.iter().filter(|material| mesh.primitives.iter().any(|primitive| primitive.material_id.as_deref() == Some(material.id.as_str()))).cloned().collect::<Vec<_>>();
    let uses = |texture: &str| materials.iter().any(|material| [&material.base_color_texture, &material.metallic_roughness_texture, &material.normal_texture, &material.occlusion_texture, &material.emissive_texture].iter().any(|slot| slot.as_deref() == Some(texture)));
    let textures = hub.textures.iter().filter(|texture| uses(&texture.id)).cloned().collect();
    let part = SemioMeshSnapshot { schema: hub.schema.clone(), meshes: vec![mesh.clone()], materials, textures };
    let gltf = ::semio_framework_async::poll::resolve_ready(<SemioMeshToGltf as ArtifactSerializer>::serialize(&part)).map_err(|error| invalid(format!("mesh {:?}: {error}", mesh.id)))?;
    let glb = encode_glb(&gltf).map_err(|error| invalid(format!("mesh {:?}: {error}", mesh.id)))?;
    let url = format!("data:model/gltf-binary;base64,{}", semio_framework_value::bytes::encode_base64(&glb));
    Ok(IoOutcome::clean(ShootingAsset { id, name: mesh.id.clone(), url, format: "glb".into(), origin: [0.0, 0.0, 0.0], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None }))
}

/// 🎬️ The smallest scene holding `assets`.
pub fn scene_of(assets: Vec<ShootingAsset>) -> ShootingSnapshot {
    let active_asset_id = assets.first().map(|asset| asset.id.clone()).unwrap_or_default();
    ShootingSnapshot { assets, active_asset_id, ..ShootingSnapshot::default() }
}

pub struct SemioMeshIntoShooting;

impl Deserializer<ShootingSnapshot> for SemioMeshIntoShooting {
    const FROM: Dialect = SEMIO_MESH_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ShootingSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("shooting import expects a binary mesh snapshot".into())) };
        let hub = <SemioMeshSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("shooting import: {error}")))?;
        let mut diagnostics = vec![loss("shooting.import.no-shots", "a mesh states no cameras, shots or lighting; the scene has defaults and no shot")];
        let mut assets: Vec<ShootingAsset> = Vec::new();
        for (index, mesh) in hub.meshes.iter().enumerate() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            if mesh.primitives.iter().all(|primitive| primitive.positions.is_empty()) {
                diagnostics.push(loss("shooting.import.empty-mesh", format!("mesh {index} has no positions and becomes no asset")));
                continue;
            }
            let taken = |id: &str| assets.iter().any(|asset| asset.id == id);
            let id = if mesh.id.is_empty() || taken(&mesh.id) { (index + 1..).map(|number| format!("asset-{number}")).find(|id| !taken(id)).unwrap_or_default() } else { mesh.id.clone() };
            assets.push(glb_asset(&hub, mesh, id)?.value);
        }
        Ok(IoOutcome { value: scene_of(assets), diagnostics })
    }
}
