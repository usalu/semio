//! 🖼️ shooting <- `s.stdio.semio@v1/image`: the first frame as an upright textured plane, one unit high, facing the default camera.
//! The composed emblem child is not used: a graph hop packs the parent alone and would lose the pixels.

use super::semio_mesh_into_shooting::{glb_asset, scene_of};
use super::shooting_into_semio_mesh::loss;
use crate::ShootingSnapshot;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba, SemioUv};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use {semio_framework::io_schema::IoError, semio_framework::io_schema::IoFidelity, semio_framework::io_schema::IoOutcome, semio_framework::io_schema::IoPayload, semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::Dialect, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};

pub const SEMIO_IMAGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("image") };

fn invalid(message: String) -> IoError {
    IoError::from_value_error(ValueError::new(ValueRefusalKind::InvalidValue, message))
}

/// 🟦️ The textured quad of a `width` by `height` picture in the glTF frame: unit height, standing on the ground, centred.
fn image_plane(width: u32, height: u32, png: Vec<u8>) -> SemioMeshSnapshot {
    let half = f64::from(width) / f64::from(height) / 2.0;
    let corners = [(-half, 0.0, 0.0, 1.0), (half, 0.0, 1.0, 1.0), (half, 1.0, 1.0, 0.0), (-half, 1.0, 0.0, 0.0)];
    let primitive = SemioPrimitive {
        id: "plane".into(),
        topology: SemioTopology::Triangles,
        positions: corners.iter().map(|&(x, y, ..)| SemioPoint3 { x, y, z: 0.0 }).collect(),
        uvs: corners.iter().map(|&(_, _, u, v)| SemioUv { u, v }).collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        material_id: Some("image".into()),
        ..Default::default()
    };
    SemioMeshSnapshot {
        schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(),
        meshes: vec![SemioMesh { id: "image".into(), primitives: vec![primitive] }],
        materials: vec![SemioMaterial { id: "image".into(), base_color: SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, roughness: 1.0, base_color_texture: Some("image".into()), ..Default::default() }],
        textures: vec![SemioTexture { id: "image".into(), mime: "image/png".into(), bytes: png }],
    }
}

pub struct SemioImageIntoShooting;

impl Deserializer<ShootingSnapshot> for SemioImageIntoShooting {
    const FROM: Dialect = SEMIO_IMAGE_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<ShootingSnapshot> {
        let IoPayload::Binary(bytes) = payload else { return Err(invalid("shooting import expects a binary image snapshot".into())) };
        let hub = <SemioImageSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| invalid(format!("shooting import: {error}")))?;
        let frame = hub.frames.first().filter(|_| hub.width > 0 && hub.height > 0).ok_or_else(|| invalid("shooting import: the image has no pixels".into()))?;
        let png = semio_framework_pixels::encode_png_rgba8(hub.width, hub.height, &frame.rgba8).map_err(|error| invalid(format!("shooting import: {error}")))?;
        let plane = image_plane(hub.width, hub.height, png);
        let mut diagnostics = vec![loss("shooting.import.image-plane", "an image states no scene; it stands as a plane one unit high with default cameras, lighting and no shot")];
        if hub.frames.len() > 1 {
            diagnostics.push(loss("shooting.import.frames", format!("{} further image frames are dropped", hub.frames.len() - 1)));
        }
        if hub.icc.is_some() || !hub.metadata.is_empty() {
            diagnostics.push(loss("shooting.import.metadata", "the colour profile and metadata are dropped"));
        }
        let asset = glb_asset(&plane, &plane.meshes[0], "image".into())?.value;
        Ok(IoOutcome { value: scene_of(vec![asset]), diagnostics })
    }
}
