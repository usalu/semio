//! 🚪️ IO `s.remodel.remodeling@1/*` — the subset's complete io surface.
//!
//! 🧭️ Ticket `26/09/06/REMODEL-PLUGIN-END-TO-END` (W6): registration moved off the OLD
//! `ArtifactComposition`/`ComposerEntry`/`io_registry` channel onto the typed
//! `Serializer`/`Deserializer` → [`IoDeclaration`] → `SubsetDeclaration.io` channel every healthy
//! plugin already runs (`🗒️note`, `🧱️block`). The eight `compose_export_*` rows the old
//! `io_registry` published were cross-type `ArtifactPack` casts — `RemodelingSnapshot::encode_pack`
//! followed by `PlySnapshot::decode_pack` and friends — which `pack::snapshot::ArtifactPack`'s own
//! same-type round-trip law makes a deterministic `PackError` on every invocation; they are deleted,
//! not shimmed. Every foreign hop below now runs through a REAL codec: `🧿️semio`'s `🔺️mesh` subset
//! owns bidirectional `SemioMeshSnapshot ↔ {ply,las,obj,stl,gltf}` bridges and `🗄️stdio` owns the
//! byte-level `encode_*`/`decode_*` engines, so this subset only ever maps its own scene onto
//! `SemioMeshSnapshot` and back.
//!
//! 🧭️ `🔖️Exporters` and `🚪️DerivedIoRegistry` were relocated here from `⚙️engine/🦀️.rs`
//! (26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES, #2553): serializer dispatch is IO, not
//! engine behaviour.

#[path="🛰️hubs/🦀️.rs"]
mod hubs;
pub use hubs::{scene_frames_image, scene_from_hub_image, scene_from_hub_mesh, scene_hub_mesh};

#[path = "🖼️thumbnails/🦀️.rs"]
mod thumbnails;
pub use thumbnails::{verify_thumbnail_encoded, HashedThumbnail, PreparedThumbnailContent, ThumbnailAdmission, ThumbnailAdmissionError, ThumbnailAdmissionProgress, ThumbnailLeafLoan, PngDecodeError, PngDecodeProgress, ThumbnailOwnedLeaf, ThumbnailPixelAdmission, ThumbnailPixelJob, VerifiedThumbnailInfo, ThumbnailPngEnvelope, ThumbnailStaging, ThumbnailStagingError, ThumbnailStagingInput};

#[path="🔣️json/🦀️.rs"]
pub mod remodeling_json;

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::durable_remodeling_asset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::image_asset_child_handle;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_asset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_mesh_content_handle;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::remodeling_texture_layout;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_bounded_remodeling_mesh;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::resolve_remodeling_result_mesh;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{dense_cloud_colours, sparse_cloud_colours};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MeshSource;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::Float32Buffer;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifact;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingMesh;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SparseCloud;
use semio_plugin::{ArtifactDeserializer, ArtifactSerializer, MeshData};
use semio_s_artifact_stdio_las::standards::v1_0::engine as las_engine;
use semio_s_artifact_stdio_ply::standards::v1_0::engine as ply_engine;
use semio_s_artifact_stdio_semio_image_export::serializers::artifacts::png::v1_2::any::SemioImageToPng;
use semio_s_artifact_stdio_jpg::standards::v_jfif_1_01::subsets::document::io as jpg_engine;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::jpg::v_jfif_1_01::any::SemioImageFromJpg;
use semio_s_artifact_stdio_semio_image_import::deserializers::artifacts::png::v1_2::any::SemioImageFromPng;
use {semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba, SemioUv}, semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioImageFrame, SemioImageSnapshot}, semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::las::v1_0::any::SemioMeshToLas, semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::ply::v1_0::any::SemioMeshToPly, semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTexture, SemioTopology}};

pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::REMODELING_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::REMODELING_EXPORT_STDIO_KINDS
}

//#region 🔖️Exporters
/// 🧬️ Builds a real `semio/mesh` snapshot (one mesh, one primitive) from this engine's flat
/// `MeshData` buffer — the hand-off point onto stdio's real `SemioMeshToPly`/`SemioMeshToLas`
/// serializers (`26/08/11/SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT`, W5a),
/// replacing the two hand-rolled `MeshExporter` codecs this file used to carry. Topology is
/// `Triangles` whenever an explicit triangle index list is present (or the flat position count is
/// itself a multiple of 3, mirroring this engine's own pre-extraction always-triangulate
/// assumption), else `Points` — the only two topologies `SemioMeshToPly` accepts.
pub(crate) fn mesh_data_to_semio_mesh(mesh: &MeshData) -> SemioMeshSnapshot {
    let positions: Vec<SemioPoint3> = mesh.positions.chunks(3).map(|p| SemioPoint3 { x: f64::from(p[0]), y: f64::from(p[1]), z: f64::from(p[2]) }).collect();
    let normals: Vec<SemioPoint3> = mesh.normals.chunks(3).map(|n| SemioPoint3 { x: f64::from(n[0]), y: f64::from(n[1]), z: f64::from(n[2]) }).collect();
    let colors: Vec<SemioRgba> = if mesh.colors.len() == mesh.positions.len() { mesh.colors.chunks(3).map(|c| SemioRgba { r: c[0], g: c[1], b: c[2], a: 1.0 }).collect() } else { Vec::new() };
    let uvs: Vec<SemioUv> = mesh.uvs.chunks(2).map(|uv| SemioUv { u: f64::from(uv[0]), v: f64::from(uv[1]) }).collect();
    let topology = if !mesh.indices.is_empty() || positions.len().is_multiple_of(3) { SemioTopology::Triangles } else { SemioTopology::Points };
    let primitive = SemioPrimitive { id: "remodeling-mesh-0".into(), topology, positions, normals, uvs, colors, indices: mesh.indices.clone(), material_id: None };
    SemioMeshSnapshot { schema: "stdio.semio.mesh".into(), meshes: vec![SemioMesh { id: "remodeling-mesh".into(), primitives: vec![primitive] }], materials: Vec::new(), textures: Vec::new() }
}

fn turn_mesh(semio: &mut SemioMeshSnapshot, turn: fn(&SemioPoint3) -> SemioPoint3) {
    for primitive in semio.meshes.iter_mut().flat_map(|mesh| &mut mesh.primitives) {
        primitive.positions.iter_mut().chain(&mut primitive.normals).for_each(|point| *point = turn(point));
    }
}

/// 🧭️ A decoded [glTF](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#coordinate-system-and-units) mesh, which is y-up, turned into the z-up world: `(x, y, z)` becomes `(x, -z, y)`.
pub fn gltf_to_world(semio: &mut SemioMeshSnapshot) {
    turn_mesh(semio, |point| SemioPoint3 { x: point.x, y: 0.0 - point.z, z: point.y });
}

/// 🌍️ The inverse of [`gltf_to_world`], applied before a mesh of the world is written as glTF.
pub fn world_to_gltf(semio: &mut SemioMeshSnapshot) {
    turn_mesh(semio, |point| SemioPoint3 { x: point.x, y: point.z, z: 0.0 - point.y });
}

/// 🖼️ The mesh as `semio/mesh` in glTF's texture space: a textured mesh carries one material with its embedded PNG or JPEG, and `v` counted from the top of the image.
pub fn mesh_data_to_textured_semio_mesh(mesh: &MeshData) -> Result<SemioMeshSnapshot, String> {
    let mut semio = mesh_data_to_semio_mesh(mesh);
    let Some(texture) = mesh.paint_texture_base64.as_deref().filter(|_| !mesh.uvs.is_empty()) else { return Ok(semio) };
    let bytes = base64_codec::base64_standard_decode(texture.as_bytes()).map_err(|error| error.to_string())?;
    let white = SemioRgba { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
    for primitive in semio.meshes.iter_mut().flat_map(|mesh| mesh.primitives.iter_mut()) {
        primitive.material_id = Some("remodeling-material".into());
        primitive.uvs.iter_mut().for_each(|uv| uv.v = 1.0 - uv.v);
    }
    semio.materials.push(SemioMaterial { id: "remodeling-material".into(), base_color: white, metallic: 0.0, roughness: 1.0, base_color_texture: Some("remodeling-texture".into()), ..SemioMaterial::default() });
    let mime = remodeling_texture_layout(&bytes).ok_or("the mesh texture is neither a PNG nor a JPEG")?.0;
    semio.textures.push(SemioTexture { id: "remodeling-texture".into(), mime: mime.into(), bytes });
    Ok(semio)
}

/// 🌐️ Encodes a mesh as a Stanford PLY file via stdio's real `SemioMeshToPly` serializer +
/// `ply::engine::encode_ply` — real codec reuse, not a re-implementation (replaces this file's
/// former hand-rolled `PlyExporter`/`mesh_to_ply`).
pub fn mesh_to_ply_bytes(mesh: &MeshData) -> Result<Vec<u8>, String> {
    let semio = mesh_data_to_semio_mesh(mesh);
    semio_mesh_to_ply_bytes(&semio)
}

/// 🛰️ Encodes a mesh as a binary LAS point cloud (point data format 0-3, chosen automatically from
/// whether any point carries RGB) via stdio's real `SemioMeshToLas` serializer + `las::engine::encode_las`
/// — real codec reuse, not a re-implementation (a mesh's face/index connectivity is honestly dropped,
/// matching LAS's own "point cloud, no topology" semantics — see `SemioMeshToLas`'s own doc comment).
pub fn mesh_to_las_bytes(mesh: &MeshData) -> Result<Vec<u8>, String> {
    let semio = mesh_data_to_semio_mesh(mesh);
    semio_mesh_to_las_bytes(&semio)
}

/// 🌐️ `SemioMeshSnapshot` → PLY bytes, the shared tail of both `mesh_to_ply_bytes` and the `🧱️ply`
/// export leaf (which feeds a point-cloud snapshot rather than a mesh one).
pub fn semio_mesh_to_ply_bytes(semio: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    let ply = ::semio_framework_async::poll::resolve_ready(SemioMeshToPly::serialize(semio)).map_err(|error| error.to_string())?;
    ply_engine::encode_ply(&ply)
}

/// 🛰️ `SemioMeshSnapshot` → LAS bytes, the shared tail of `mesh_to_las_bytes` and the `☁️las` leaf.
pub fn semio_mesh_to_las_bytes(semio: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    let las = ::semio_framework_async::poll::resolve_ready(SemioMeshToLas::serialize(semio)).map_err(|error| error.to_string())?;
    las_engine::encode_las(&las)
}

/// 🖼️ Exports whichever raster/texture asset is available (DSM, else ortho, else DTM, else the mesh's
/// baked texture) — `scene.assets` holds composed `stdio.semio.image` child handles, so this reads
/// the real bytes back through `remodeling_asset` (working-scene cache).
pub fn remodeling_png_asset(scene: &RemodelingSnapshot) -> Result<ImageAsset, String> {
    let asset_id = scene
        .results
        .geo
        .as_ref()
        .and_then(|geo| geo.dsm_asset_id.clone().or_else(|| geo.ortho_asset_id.clone()).or_else(|| geo.dtm_asset_id.clone()))
        .or_else(|| scene.results.mesh.texture_asset_id.clone())
        .ok_or_else(|| "no raster or texture asset is available to export as PNG".to_string())?;
    remodeling_asset(scene, &asset_id).ok_or_else(|| "the referenced raster/texture asset is missing".to_string())
}

/// 🖼️ `remodeling_png_asset` in the OS media-export envelope the editor's export command speaks.
/// Takes the typed scene: `RemodelingSnapshot` left the serde type graph with `store::os_store::artifact_child::ArtifactChild`
/// (W9), so a `serde_json::Value` document is no longer a carrier this crate can decode.
pub fn remodeling_png_export(scene: &RemodelingSnapshot) -> Result<semio_os_host_workflow::OsMediaExportResult, String> {
    let asset = remodeling_png_asset(scene)?;
    Ok(semio_os_host_workflow::OsMediaExportResult { data: asset.data, mime_type: "image/png".into(), file_name: "remodeling-export.png".into(), encoding: Some("base64".into()) })
}
//#endregion 🔖️Exporters

//#region 🔖️SceneGeometry
/// 🧱️ Vertex/triangle ceiling of the document's mesh envelope; every import hop rejects a larger mesh up front with a reason.
const REMODELING_IMPORT_MESH_VERTICES: usize = 1 << 20;
const REMODELING_IMPORT_MESH_TRIANGLES: usize = 1 << 20;
/// 🖼️ The asset id under which an imported mesh keeps its colour texture.
const REMODELING_IMPORTED_TEXTURE_ASSET_ID: &str = "remodeling-imported-texture";
/// 🧱️ One durable chunk is at most 4096 raw bytes: a one-byte field tag plus 4092 payload bytes
/// (the largest 4-byte-aligned remainder), matching `apply_mesh_chunk`'s framing exactly.
const REMODELING_MESH_CHUNK_VALUE_BYTES: usize = 4_092;

/// 🧊️ The scene's own reconstructed/imported mesh as flat buffers, or a reason it is unavailable.
pub fn scene_mesh_data(scene: &RemodelingSnapshot) -> Result<MeshData, String> {
    resolve_remodeling_result_mesh(scene).ok_or_else(|| "results.mesh holds no reconstructed or imported mesh".to_string())
}

/// 🧊️ The scene's mesh as a `semio/mesh` snapshot — the input every mesh-shaped export hop needs.
pub fn scene_mesh_semio(scene: &RemodelingSnapshot) -> Result<SemioMeshSnapshot, String> {
    let mesh = owned_mesh_data(scene)?;
    if mesh.positions.is_empty() {
        return Err("results.mesh resolves to an empty mesh (no vertex positions)".to_string());
    }
    Ok(mesh_data_to_semio_mesh(&mesh))
}

/// 🧊️ `scene_mesh_semio` with the colour texture bound, for exports that carry materials.
pub fn scene_textured_mesh_semio(scene: &RemodelingSnapshot) -> Result<SemioMeshSnapshot, String> {
    mesh_data_to_textured_semio_mesh(&owned_mesh_data(scene)?)
}

/// 🧊️ [`scene_mesh_data`] without the placeholder box of a fresh document, which is no content to export.
fn owned_mesh_data(scene: &RemodelingSnapshot) -> Result<MeshData, String> {
    if scene.results.mesh.source == MeshSource::Placeholder {
        return Err("results.mesh holds no reconstructed or imported mesh".to_string());
    }
    scene_mesh_data(scene)
}

fn packed_colors_to_unit(colors: &ByteBuffer) -> Vec<f32> {
    colors.to_u8_vec().iter().map(|component| f32::from(*component) / 255.0).collect()
}

fn point_cloud_semio(id: &str, positions: &[f32], colors: &[f32]) -> SemioMeshSnapshot {
    let points: Vec<SemioPoint3> = positions.as_chunks::<3>().0.iter().map(|p| SemioPoint3 { x: f64::from(p[0]), y: f64::from(p[1]), z: f64::from(p[2]) }).collect();
    let rgba: Vec<SemioRgba> = if colors.len() == points.len() * 3 { colors.as_chunks::<3>().0.iter().map(|c| SemioRgba { r: c[0], g: c[1], b: c[2], a: 1.0 }).collect() } else { Vec::new() };
    let primitive = SemioPrimitive { id: format!("remodeling-{id}-0"), topology: SemioTopology::Points, positions: points, normals: Vec::new(), uvs: Vec::new(), colors: rgba, indices: Vec::new(), material_id: None };
    SemioMeshSnapshot { schema: "stdio.semio.mesh".into(), meshes: vec![SemioMesh { id: format!("remodeling-{id}"), primitives: vec![primitive] }], materials: Vec::new(), textures: Vec::new() }
}

/// ☁️ The scene's point cloud as a `Points`-topology `semio/mesh` snapshot — `results.dense` when a
/// dense run has produced one (strictly more points), else `results.sparse`.
pub fn scene_cloud_semio(scene: &RemodelingSnapshot) -> Result<SemioMeshSnapshot, String> {
    if let Some(dense) = scene.results.dense.as_ref() {
        let positions = dense.positions.to_f32_vec_from(&scene.durable_artifacts);
        if !positions.is_empty() {
            let colors = dense_cloud_colours(scene).map(|colors| packed_colors_to_unit(&ByteBuffer(colors))).unwrap_or_default();
            return Ok(point_cloud_semio("dense", &positions, &colors));
        }
    }
    if let Some(sparse) = scene.results.sparse.as_ref() {
        let positions = sparse.points.to_f32_vec_from(&scene.durable_artifacts);
        if !positions.is_empty() {
            let colors = sparse_cloud_colours(scene).map(|colors| packed_colors_to_unit(&ByteBuffer(colors))).unwrap_or_default();
            return Ok(point_cloud_semio("sparse", &positions, &colors));
        }
    }
    Err("results.sparse and results.dense are both absent or empty".to_string())
}

/// 🧊️☁️ Mesh first, point cloud second — the precedence PLY (the one format that carries both a
/// surface and a bare point set) uses. Both reasons are reported when neither exists.
pub fn scene_mesh_or_cloud_semio(scene: &RemodelingSnapshot) -> Result<SemioMeshSnapshot, String> {
    match scene_mesh_semio(scene) {
        Ok(semio) => Ok(semio),
        Err(mesh_reason) => scene_cloud_semio(scene).map_err(|cloud_reason| format!("{mesh_reason}; {cloud_reason}")),
    }
}

fn push_f32_chunks(chunks: &mut Vec<ByteBuffer>, field: u8, values: &[f32]) {
    for window in values.chunks(REMODELING_MESH_CHUNK_VALUE_BYTES / 4) {
        let mut framed = Vec::with_capacity(1 + window.len() * 4);
        framed.push(field);
        framed.extend(window.iter().flat_map(|value| value.to_le_bytes()));
        chunks.push(ByteBuffer(framed));
    }
}

fn push_u32_chunks(chunks: &mut Vec<ByteBuffer>, field: u8, values: &[u32]) {
    for window in values.chunks(REMODELING_MESH_CHUNK_VALUE_BYTES / 4) {
        let mut framed = Vec::with_capacity(1 + window.len() * 4);
        framed.push(field);
        framed.extend(window.iter().flat_map(|value| value.to_le_bytes()));
        chunks.push(ByteBuffer(framed));
    }
}

/// 🧱️ Frames a `MeshData` into the exact durable-chunk shape `apply_mesh_chunk` replays: one leading
/// field tag per chunk (0 positions, 1 normals, 2 colors, 3 indices, 4 uvs — emitted in strictly
/// non-decreasing tag order, which that replayer requires) and at most 4092 payload bytes each.
fn mesh_durable_chunks(mesh: &MeshData) -> Vec<ByteBuffer> {
    let mut chunks = Vec::new();
    push_f32_chunks(&mut chunks, 0, &mesh.positions);
    push_f32_chunks(&mut chunks, 1, &mesh.normals);
    push_f32_chunks(&mut chunks, 2, &mesh.colors);
    push_u32_chunks(&mut chunks, 3, &mesh.indices);
    push_f32_chunks(&mut chunks, 4, &mesh.uvs);
    chunks
}

fn mesh_content_id(chunks: &[ByteBuffer]) -> String {
    let mut digest = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentDigest::default();
    for chunk in chunks { digest.record(&chunk.0); }
    digest.content_id(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentKind::Mesh)
}

/// 🧱️ Admits an imported mesh into the scene as REAL durable content: content-addressed chunks in
/// `durable_artifacts` plus a replayable `results.mesh.mesh` handle, exactly the shape a finalized
/// reconstruction run publishes through `append-content`. A mesh outside the
/// bounded envelope is rejected with its measured size rather than stored unreadable. A corner soup
/// (no indices, as STL, OBJ and glTF decode) is stored with its sequential indices.
pub fn seed_remodeling_mesh(scene: &mut RemodelingSnapshot, mesh: &MeshData) -> Result<(), String> {
    let texture = mesh.paint_texture_base64.as_deref().filter(|_| !mesh.uvs.is_empty());
    let texture = match texture {
        Some(data) => {
            let png = base64_codec::base64_standard_decode(data.as_bytes()).map_err(|error| error.to_string())?;
            let layout = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::png_layout_bytes(&png)?;
            let asset = ImageAsset { mime: "image/png".into(), data: data.into(), width: layout.width, height: layout.height };
            let content = durable_remodeling_asset(&asset).ok_or("the mesh texture exceeds the durable image envelope")?;
            let handle = image_asset_child_handle(REMODELING_IMPORTED_TEXTURE_ASSET_ID, &asset);
            Some((handle, content))
        }
        None => None,
    };
    let handle = store_remodeling_mesh(&mut scene.durable_artifacts, mesh)?;
    let texture_asset_id = texture.map(|(handle, content)| {
        scene.durable_artifacts.cold_insert(handle.child_id.clone(), content);
        scene.assets.cold_insert(REMODELING_IMPORTED_TEXTURE_ASSET_ID.into(), handle);
        REMODELING_IMPORTED_TEXTURE_ASSET_ID.to_string()
    });
    scene.results.mesh = RemodelingMesh { mesh: handle, source: MeshSource::Imported, texture_asset_id, watertight: None };
    Ok(())
}

/// 🕸️ Stores a bounded mesh as an independently reusable durable child without changing the result slot.
pub fn store_remodeling_mesh(store: &mut semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore, mesh: &MeshData) -> Result<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingMeshChild, String> {
    let mut mesh = std::borrow::Cow::Borrowed(mesh);
    if mesh.indices.is_empty() {
        let corners = mesh.positions.len() / 3;
        if corners == 0 || !mesh.positions.len().is_multiple_of(9) {
            return Err(format!("imported mesh has {corners} corners and no indices, which is not a list of triangles"));
        }
        mesh.to_mut().indices = (0..u32::try_from(corners).map_err(|error| error.to_string())?).collect();
    }
    let vertices = mesh.positions.len() / 3;
    let triangles = mesh.indices.len() / 3;
    if vertices > REMODELING_IMPORT_MESH_VERTICES || triangles > REMODELING_IMPORT_MESH_TRIANGLES {
        return Err(format!("imported mesh is {vertices} vertices / {triangles} triangles, beyond the bounded {REMODELING_IMPORT_MESH_VERTICES}/{REMODELING_IMPORT_MESH_TRIANGLES} envelope this document can replay"));
    }
    let chunks = mesh_durable_chunks(&mesh);
    let chunk_count = u64::try_from(chunks.len()).map_err(|error| error.to_string())?;
    let content_id = mesh_content_id(&chunks);
    let handle = remodeling_mesh_content_handle(&content_id, chunk_count);
    let mut staged = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore::new();
    staged.cold_insert(content_id.clone(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks });
    if resolve_bounded_remodeling_mesh(&staged, &handle).is_none() {
        return Err("imported mesh has normals, colours, texture coordinates or indices that do not match its vertices".into());
    }
    let content = staged.cold_remove(&content_id).expect("staged mesh content");
    store.cold_insert(content_id, content);
    Ok(handle)
}

/// 🧩️ One validated assembly and the durable mesh children it owns.
pub struct PreparedRemodelingAssembly {
    assembly: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentAssembly,
    durable_artifacts: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore,
}

impl PreparedRemodelingAssembly {
    /// ✅️ Admits a complete assembly and its mesh content, returning both original owners on refusal.
    pub fn try_new(
        assembly: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentAssembly,
        durable_artifacts: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore,
    ) -> Result<Self, (&'static str, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentAssembly, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore)> {
        if let Err(reason) = assembly.validate(&durable_artifacts) { return Err((reason, assembly, durable_artifacts)); }
        Ok(Self { assembly, durable_artifacts })
    }

    /// 🧩️ Borrows the validated component definitions and occurrences.
    pub fn assembly(&self) -> &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentAssembly { &self.assembly }

    /// 🧱️ Borrows the durable children held by the assembly.
    pub fn durable_artifacts(&self) -> &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore { &self.durable_artifacts }

    /// 📦️ Transfers the validated assembly and its content together.
    pub fn into_parts(self) -> (semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentAssembly, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifactStore) { (self.assembly, self.durable_artifacts) }
}

/// 🏗️ Prepares component content and validates all occurrence references before handing either owner to the caller.
pub fn prepare_remodeling_component_assembly(
    definitions: &[(String, String, MeshData)],
    instances: Vec<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingComponentInstance>,
) -> Result<PreparedRemodelingAssembly, String> {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{RemodelingComponent, RemodelingComponentAssembly, RemodelingDurableArtifactStore, REMODELING_COMPONENT_ASSEMBLY_SCHEMA};
    let mut durable_artifacts = RemodelingDurableArtifactStore::new();
    let mut components = Vec::with_capacity(definitions.len());
    for (id, name, mesh) in definitions {
        let mesh = store_remodeling_mesh(&mut durable_artifacts, mesh)?;
        components.push(RemodelingComponent { id: id.clone(), name: name.clone(), mesh });
    }
    let assembly = RemodelingComponentAssembly { schema: REMODELING_COMPONENT_ASSEMBLY_SCHEMA.into(), components, instances };
    PreparedRemodelingAssembly::try_new(assembly, durable_artifacts).map_err(|(reason, _, _)| reason.to_owned())
}

/// 🧊️ A decoded foreign mesh as a whole scene: a fresh document whose `results.mesh` is the imported
/// surface. Triangle-less input is rejected here — `scene_from_semio_cloud` is the point-set door.
pub fn scene_from_semio_mesh(semio: &SemioMeshSnapshot) -> Result<RemodelingSnapshot, String> {
    let mesh = semio_mesh_to_mesh_data(semio)?;
    if mesh.positions.is_empty() {
        return Err("the decoded geometry carries no vertex positions".to_string());
    }
    let mut scene = default_remodeling_scene();
    seed_remodeling_mesh(&mut scene, &mesh)?;
    Ok(scene)
}

/// ☁️ A decoded foreign point set as a whole scene: `results.sparse` carries the points and colors,
/// and `results.mesh` is additionally seeded when the source also carried triangles (a PLY may) —
/// dropping real faces would be silent loss. `results.dense` stays `None`: neither `SemioMeshSnapshot`
/// nor any of the five foreign mesh dialects has a per-point confidence channel, which is the field
/// that distinguishes a dense cloud from a sparse one in this schema.
pub fn scene_from_semio_cloud(semio: &SemioMeshSnapshot) -> Result<RemodelingSnapshot, String> {
    let mesh = semio_mesh_to_mesh_data(semio)?;
    if mesh.positions.is_empty() {
        return Err("the decoded point set carries no positions".to_string());
    }
    let mut scene = default_remodeling_scene();
    let colors = (!mesh.colors.is_empty()).then(|| ByteBuffer::from_u8_slice(&mesh.colors.iter().map(|component| (component.clamp(0.0, 1.0) * 255.0).round() as u8).collect::<Vec<u8>>()));
    scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&mesh.positions), colors });
    if !mesh.indices.is_empty() {
        seed_remodeling_mesh(&mut scene, &mesh)?;
    }
    Ok(scene)
}

/// 🖼️ One PNG file as a whole scene: a single-frame `MediaKind::ImageSequence` stream whose frame
/// points at a real durable image asset, the same shape `📥️import-frames` builds for a photo set.
pub fn scene_from_png_bytes(bytes: &[u8]) -> Result<RemodelingSnapshot, String> {
    let png = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::png_layout_bytes(bytes)?;
    let asset = ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(bytes), width: png.width, height: png.height };
    let asset_id = "png-import-0".to_string();
    let content = durable_remodeling_asset(&asset).ok_or("PNG exceeds the durable image envelope")?;
    let handle = image_asset_child_handle(&asset_id, &asset);
    let mut scene = default_remodeling_scene();
    scene.durable_artifacts.cold_insert(handle.child_id.clone(), content);
    scene.assets.cold_insert(asset_id.clone(), handle);
    scene.streams.push(MediaStream {
        id: "png-import".into(),
        name: "Imported PNG".into(),
        kind: MediaKind::ImageSequence,
        camera_id: None,
        sync_offset_ms: 0.0,
        fps_hint: 0.0,
        frames: vec![FrameRef { index: 0, timestamp_ms: 0.0, asset_id }],
        source: None,
    });
    Ok(scene)
}
//#endregion 🔖️SceneGeometry

#[path = "🎥️views/🦀️.rs"]
mod views;
pub use views::{remodeling_assembly_scene, RemodelingAssemblyProjection, remodeling_compose_wxyz, remodeling_placement_transform, remodeling_camera_axes, remodeling_camera_frame, remodeling_camera_json, remodeling_camera_picture, remodeling_camera_view, remodeling_cameras, remodeling_cursor_camera, remodeling_display_mesh, remodeling_frustum_edges, remodeling_frustums, remodeling_gallery_picture, remodeling_half_tangents, remodeling_photo_plane_frames, remodeling_photo_planes, remodeling_photo_planes_with_preview, remodeling_picked_camera, remodeling_selection_json, remodeling_step_camera, remodeling_view_from, RemodelingCameraPicture, RemodelingCameraView, RemodelingDisplay, RemodelingFrustums, RemodelingPhotoPlaneFrame, REMODELING_VIEW_CAMERAS_MAX, REMODELING_VIEW_INLINE_CAMERAS_MAX, REMODELING_VIEW_PHOTO_PLANES_MAX};

#[path = "🔎️preview/🦀️.rs"]
mod preview;
#[path = "🔎️inspection/🦀️.rs"]
pub mod inspection;
pub use preview::{downscaled as remodeling_downscaled_picture, remodeling_display_faces, remodeling_result_faces, RemodelingDisplayFaces, remodeling_recolour_sparse, REMODELING_VIEW_INLINE_CLOUD_POINTS_MAX, remodeling_coarser_view_data, remodeling_inline_view_data, remodeling_mesh_data_json, remodeling_mesh_preview, remodeling_mesh_sketch, remodeling_view_data, RemodelingViewData, REMODELING_VIEW_CLOUD_POINTS_MAX, REMODELING_VIEW_TEXTURE_EDGE_MAX, REMODELING_VIEW_TRIANGLES_MAX};

//#region 🔖️SemioBridge
/// 🌉️ Decodes PNG bytes and converts the typed stdio artifact into a Semio image.
pub(crate) fn semio_image_from_png_bytes(raw_png_bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    let png_snapshot = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(raw_png_bytes)?;
    semio_framework_async::poll::resolve_ready(SemioImageFromPng::deserialize(&png_snapshot)).map_err(|error| error.to_string())
}

/// 🖼️ The pixels of a PNG or JPEG file.
pub(crate) fn raster_image(bytes: &[u8]) -> Result<SemioImageSnapshot, String> {
    if !bytes.starts_with(&[0xFF, 0xD8]) {
        return semio_image_from_png_bytes(bytes);
    }
    let jpg = jpg_engine::decode_jpg(bytes).map_err(|error| format!("{error:?}"))?;
    semio_framework_async::poll::resolve_ready(SemioImageFromJpg::deserialize(&jpg)).map_err(|error| error.to_string())
}

pub(crate) fn png_bytes_from_semio_image(image: &SemioImageSnapshot) -> Result<Vec<u8>, String> {
    let png_snapshot = semio_framework_async::poll::resolve_ready(SemioImageToPng::serialize(image)).map_err(|error| error.to_string())?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&png_snapshot)
}

/// 🧩️ Real bidirectional CHILD-CONTENT converters between `ImageAsset` (mime + base64 text, the
/// mutation-payload/working-scene shape) and the composed `s.stdio.semio/v1/image` child's real
/// content. Only `image/png` round-trips losslessly today (textures/DSM/DTM/ortho exports are always
/// PNG per this file's own `raster_to_png_asset`/mesh-texture doc comments) — `image/jpeg` (video
/// frames, `MediaStream.frames`) is honestly reported as unsupported rather than silently coerced or
/// dropped.
pub fn semio_image_snapshot_from_image_asset(asset: &ImageAsset) -> Result<SemioImageSnapshot, String> {
    if asset.mime != "image/png" {
        return Err(format!("semio_image_snapshot_from_image_asset: unsupported mime {:?} (only image/png round-trips today)", asset.mime));
    }
    let bytes = base64_codec::base64_standard_decode(asset.data.as_bytes()).map_err(|error| error.to_string())?;
    semio_image_from_png_bytes(&bytes)
}

pub fn image_asset_from_semio_image_snapshot(image: &SemioImageSnapshot) -> Result<ImageAsset, String> {
    let (width, height) = (image.width, image.height);
    let bytes = png_bytes_from_semio_image(image)?;
    Ok(ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(bytes), width, height })
}
//#endregion 🔖️SemioBridge


#[path = "🧩️primitive-merge/🦀️.rs"]
mod primitive_merge;
pub(crate) use primitive_merge::semio_mesh_to_mesh_data;

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;

#[path = "🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[cfg(test)]
#[path = "🧪️tests/🗿️textured-mesh/🦀️.rs"]
mod textured_mesh_tests;

