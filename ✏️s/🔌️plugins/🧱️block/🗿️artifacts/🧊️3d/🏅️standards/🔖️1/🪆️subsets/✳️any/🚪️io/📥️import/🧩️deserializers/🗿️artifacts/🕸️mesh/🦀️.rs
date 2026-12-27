//! 🕸️ Surface files become a block with one embedded representation.

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_framework::io_schema::{Confidence, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_s_plugin_block_hubs::{loss, refusal};

macro_rules! surface_import {
    ($name:ident, $kind:literal, $standard:literal, $filename:literal) => {
        pub struct $name;
        impl Deserializer<Block3dSnapshot> for $name {
            const FROM: Dialect = Dialect { artifact_kind: $kind, standard: StandardId($standard), subset: SubsetId::ANY };
            const FIDELITY: IoFidelity = IoFidelity::Lossy;
            async fn sniff(_payload: &IoPayload) -> Confidence { Confidence::Low }
            async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<Block3dSnapshot> {
                control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
                let bytes = match payload { IoPayload::Text(text) => text.as_bytes(), IoPayload::Binary(bytes) => bytes.as_slice() };
                if bytes.len() > semio_s_plugin_block_exchange::IMPORT_FILE_BYTES { return Err(refusal("mesh file exceeds the Block import limit")); }
                let representation = semio_s_plugin_block_exchange::part_representation($filename, bytes, &[]).map_err(|error| refusal(format!("mesh import: {error:?}")))?;
                control.checkpoint().map_err(semio_framework::io_schema::IoError::from_value_error)?;
                let mut snapshot = Block3dSnapshot::default();
                snapshot.representations.push(representation);
                Ok(IoOutcome { value: snapshot, diagnostics: vec![loss("io.block.missing", "a mesh contains no block identity, templates or compatibility; geometry is normalized to glTF and source-specific metadata may be omitted")] })
            }
        }
    };
}

surface_import!(GltfIntoBlock3d, "s.stdio.gltf", "2.0", "mesh.gltf");
surface_import!(ObjIntoBlock3d, "s.stdio.obj", "3.0", "mesh.obj");
surface_import!(StlIntoBlock3d, "s.stdio.stl", "ascii", "mesh.stl");
surface_import!(PlyIntoBlock3d, "s.stdio.ply", "1.0", "mesh.ply");
