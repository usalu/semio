//! 🔺️ The block kind's representation mesh and port points as a `mesh`, and a mesh as an embedded
//! representation. A representation mesh travels in its `meshUrl` as a `data:model/gltf…` URI; a mesh
//! behind any other URL is not part of the document.

use crate::{loss, refusal, BlockView, Class, Vocabulary};
use semio_framework::io_schema::{IoError, IoOutcome};
use semio_framework_async::poll::resolve_ready;
use semio_plugin::{ArtifactDeserializer, ArtifactSerializer};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{export::serialize_gltf_document, import::{decode_glb, parse_gltf_document}};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;
use semio_s_plugin_block::BlockRepresentation;

const DATA_PREFIXES: [&str; 2] = ["data:model/gltf+json;base64,", "data:model/gltf-binary;base64,"];

fn embedded(url: &str) -> Result<Option<SemioMeshSnapshot>, String> {
    let Some(body) = DATA_PREFIXES.iter().find_map(|prefix| url.strip_prefix(prefix)) else { return Ok(None) };
    let bytes = semio_framework_io_base64::base64_standard_decode(body).map_err(|error| error.to_string())?;
    let gltf = if bytes.starts_with(b"glTF") { decode_glb(&bytes) } else { parse_gltf_document(&bytes) }?;
    resolve_ready(SemioMeshFromGltf::deserialize(&gltf)).map(Some).map_err(|error| error.to_string())
}

/// 🔺️ The first embedded representation mesh plus the spatial ports as one point cloud with their directions as normals.
pub fn mesh(view: &BlockView, words: Vocabulary) -> Result<IoOutcome<SemioMeshSnapshot>, IoError> {
    let mut diagnostics = view.dropped("a mesh", &[Class::Identity, Class::Outline, Class::PortKinds, Class::Compatibility, Class::Attributes, Class::Authors]);
    let mut snapshot = None;
    for representation in &view.representations {
        let url = representation.mesh_url.as_deref().unwrap_or_default();
        match embedded(url) {
            Ok(Some(mesh)) if snapshot.is_none() => snapshot = Some(mesh),
            Ok(Some(_)) => diagnostics.push(loss("io.block.dropped", format!("representation {} is another level of the same kind and is not merged", representation.id))),
            Ok(None) => diagnostics.push(loss("io.block.missing", format!("representation {} references a mesh the document does not embed", representation.id))),
            Err(error) => diagnostics.push(loss("io.block.missing", format!("representation {} holds no readable glTF: {error}", representation.id))),
        }
    }
    let mut snapshot = snapshot.unwrap_or_default();
    let spatial: Vec<_> = view.ports.iter().filter_map(|port| port.spatial).collect();
    if !spatial.is_empty() {
        let point = |[x, y, z]: [f64; 3]| SemioPoint3 { x, y, z };
        let cloud = SemioPrimitive { id: format!("{}-points", words.port), topology: SemioTopology::Points, positions: spatial.iter().map(|port| point(port.position)).collect(), normals: spatial.iter().map(|port| point(port.direction)).collect(), uvs: Vec::new(), colors: Vec::new(), indices: Vec::new(), material_id: None };
        snapshot.meshes.push(SemioMesh { id: format!("{}-points", words.port), primitives: vec![cloud] });
        diagnostics.push(loss("io.block.dropped", format!("the {} points carry no id, kind or radius", words.port)));
    }
    if snapshot.meshes.is_empty() {
        return Err(refusal(format!("the block kind embeds no representation mesh and places no {}", words.port)));
    }
    Ok(IoOutcome { value: snapshot, diagnostics })
}

/// 🧱️ The smallest block kind that contains a mesh: one representation embedding it.
pub fn from_mesh(mesh: &SemioMeshSnapshot) -> Result<IoOutcome<BlockView>, IoError> {
    if mesh.meshes.iter().all(|mesh| mesh.primitives.is_empty()) {
        return Err(refusal("the mesh holds no primitive"));
    }
    let gltf = resolve_ready(SemioMeshToGltf::serialize(mesh)).map_err(|error| refusal(format!("mesh to glTF: {error:?}")))?;
    let url = format!("{}{}", DATA_PREFIXES[0], semio_framework_io_base64::base64_standard_encode(serialize_gltf_document(&gltf)));
    let name = mesh.meshes.first().map(|mesh| mesh.id.clone()).unwrap_or_default();
    let mut view = BlockView::default();
    view.identity.id = name.clone();
    view.identity.name = name.clone();
    view.identity.label = name.clone();
    view.representations = vec![BlockRepresentation { id: "mesh".into(), name, mesh_url: Some(url), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }];
    let diagnostics = vec![
        loss("io.block.missing", "a mesh names no kind identity, ports, port kinds or compatibility rules"),
        loss("io.block.precision", "the embedded glTF keeps coordinates in single precision"),
    ];
    Ok(IoOutcome { value: view, diagnostics })
}
