//! 🛰️ The document as the `s.stdio.semio` hubs see it: `mesh` for its surface and point cloud, `image` for its source frames. See [`super`].

use super::*;
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

/// ⚠️ One kind of information a hub hop does not carry.
fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: message.into(), expected: None, scope: FaultScope::default() }
}

/// 📋️ Every loss whose condition holds.
fn losses<const N: usize>(rows: [(bool, &'static str, &'static str); N]) -> Vec<Diagnostic> {
    rows.into_iter().filter(|row| row.0).map(|row| loss(row.1, row.2)).collect()
}

/// 📋️ What neither hub has a slot for.
fn document_losses(scene: &RemodelingSnapshot) -> Vec<Diagnostic> {
    let results = &scene.results;
    losses([
        (!scene.calibration.cameras.is_empty() || !scene.calibration.rig.is_empty(), "remodeling.hub.calibration", "camera calibration is not carried"),
        (!scene.gcps.is_empty(), "remodeling.hub.ground-control", "ground control points are not carried"),
        (scene.params != ReconstructionParams::default(), "remodeling.hub.parameters", "reconstruction parameters are not carried"),
        (results.trajectory.is_some() || !results.tracks.is_empty(), "remodeling.hub.motion", "the camera trajectory and motion tracks are not carried"),
        (results.geo.is_some(), "remodeling.hub.geo-products", "the DSM, DTM and orthophoto are not carried"),
        (results.qc.is_some() || results.mesh.watertight.is_some(), "remodeling.hub.quality", "quality reports are not carried"),
    ])
}

/// 🧊️ The reconstructed or imported surface; the placeholder box of a fresh document is none.
fn owned_surface(scene: &RemodelingSnapshot) -> Option<MeshData> {
    (scene.results.mesh.source != MeshSource::Placeholder).then(|| resolve_remodeling_result_mesh(scene)).flatten().filter(|mesh| !mesh.positions.is_empty())
}

/// 📤️ The document as `semio/mesh`: the surface with its colour texture, then the point cloud as a `Points` mesh, in the
/// document's own axes and units, `v` counted from the top of the texture.
pub fn scene_hub_mesh(scene: &RemodelingSnapshot) -> Result<(SemioMeshSnapshot, Vec<Diagnostic>), String> {
    let surface = owned_surface(scene).map(|mesh| mesh_data_to_textured_semio_mesh(&mesh)).transpose()?;
    let cloud = scene_cloud_semio(scene).ok();
    let mut semio = match (surface, cloud) {
        (Some(mut surface), Some(cloud)) => {
            surface.meshes.extend(cloud.meshes);
            surface
        }
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => return Err("the document holds neither a surface nor a point cloud".into()),
    };
    semio.meshes.retain(|mesh| !mesh.primitives.is_empty());
    let results = &scene.results;
    let dense = results.dense.as_ref().filter(|dense| !dense.positions.to_f32_vec_from(&scene.durable_artifacts).is_empty());
    let mut diagnostics = document_losses(scene);
    diagnostics.extend(losses([
        (!scene.streams.is_empty(), "remodeling.mesh.media", "media streams and source frames are not carried by a mesh"),
        (dense.is_some() && results.sparse.is_some(), "remodeling.mesh.sparse-cloud", "only the dense point cloud is carried, not the sparse one"),
        (dense.is_some_and(|dense| dense.confidence.is_some() || dense.classification.is_some()), "remodeling.mesh.point-attributes", "per-point confidence and classification are not carried"),
    ]));
    Ok((semio, diagnostics))
}

/// 📥️ `semio/mesh` as a document: triangles become the surface, `Points` primitives the sparse cloud.
pub fn scene_from_hub_mesh(semio: &SemioMeshSnapshot) -> Result<(RemodelingSnapshot, Vec<Diagnostic>), String> {
    let primitives: Vec<&SemioPrimitive> = semio.meshes.iter().flat_map(|mesh| &mesh.primitives).filter(|primitive| !primitive.positions.is_empty()).collect();
    let is_surface = |primitive: &SemioPrimitive| matches!(primitive.topology, SemioTopology::Triangles | SemioTopology::TriangleStrip | SemioTopology::TriangleFan);
    let cloud: Vec<&SemioPrimitive> = primitives.iter().copied().filter(|primitive| primitive.topology == SemioTopology::Points).collect();
    let mut surface = semio.clone();
    surface.meshes.iter_mut().for_each(|mesh| mesh.primitives.retain(|primitive| is_surface(primitive) && !primitive.positions.is_empty()));
    let mesh = semio_mesh_to_mesh_data(&surface)?;
    if mesh.positions.is_empty() && cloud.is_empty() {
        return Err("the mesh holds neither triangles nor points".into());
    }
    let mut scene = default_remodeling_scene();
    if !mesh.positions.is_empty() {
        seed_remodeling_mesh(&mut scene, &mesh)?;
    }
    let points: Vec<&SemioPoint3> = cloud.iter().flat_map(|primitive| &primitive.positions).collect();
    let coloured = !points.is_empty() && cloud.iter().all(|primitive| primitive.colors.len() == primitive.positions.len());
    let colors: Vec<&SemioRgba> = cloud.iter().flat_map(|primitive| &primitive.colors).collect();
    if !points.is_empty() {
        let positions: Vec<f32> = points.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32]).collect();
        let bytes = coloured.then(|| ByteBuffer::from_u8_slice(&colors.iter().flat_map(|c| [c.r, c.g, c.b]).map(|component| (component.clamp(0.0, 1.0) * 255.0).round() as u8).collect::<Vec<u8>>()));
        scene.results.sparse = Some(SparseCloud { points: Float32Buffer::from_f32_slice(&positions), colors: bytes });
    }
    let surfaces: Vec<&SemioPrimitive> = primitives.iter().copied().filter(|primitive| is_surface(primitive)).collect();
    let materials: Vec<&SemioMaterial> = surfaces.iter().filter_map(|primitive| primitive.material_id.as_ref().and_then(|id| semio.materials.iter().find(|material| &material.id == id))).collect();
    let texture = mesh.paint_texture_base64.as_deref().map(|data| base64_codec::base64_standard_decode(data.as_bytes()).map_err(|error| error.to_string())).transpose()?;
    let base_textured = materials.iter().any(|material| material.base_color_texture.is_some());
    let rounded = |component: f32| ((component.clamp(0.0, 1.0) * 255.0).round() / 255.0 - component).abs() > 1e-6;
    let diagnostics = losses([
        (surfaces.len() > 1 || cloud.len() > 1, "remodeling.mesh.structure", "mesh and primitive boundaries and their ids are merged"),
        (surfaces.len() + cloud.len() < primitives.len(), "remodeling.mesh.lines", "line primitives are dropped"),
        (materials.iter().any(|m| m.metallic != 0.0 || m.roughness != 1.0), "remodeling.mesh.surface-response", "metallic and roughness factors are dropped"),
        (materials.iter().any(|m| m.metallic_roughness_texture.is_some() || m.normal_texture.is_some() || m.occlusion_texture.is_some() || m.emissive_texture.is_some()), "remodeling.mesh.extra-textures", "only the base colour texture is kept"),
        (base_textured && texture.is_none(), "remodeling.mesh.unmapped-texture", "a texture without texture coordinates is dropped"),
        (texture.as_ref().is_some_and(|bytes| !semio.textures.iter().any(|source| &source.bytes == bytes)), "remodeling.mesh.repacked-texture", "textures and material colours are resampled into one PNG atlas"),
        (materials.iter().any(|m| m.base_color.a != 1.0) || surfaces.iter().any(|p| p.colors.iter().any(|c| c.a != 1.0)) || colors.iter().any(|c| c.a != 1.0), "remodeling.mesh.opacity", "opacity is dropped"),
        (surfaces.iter().copied().chain(cloud.iter().copied()).flat_map(|p| &p.positions).any(|p| [p.x, p.y, p.z].iter().any(|&value| f64::from(value as f32) != value)), "remodeling.mesh.precision", "coordinates are rounded to single precision"),
        (cloud.iter().any(|p| !p.normals.is_empty() || !p.uvs.is_empty() || p.material_id.is_some()), "remodeling.mesh.point-attributes", "normals, texture coordinates and materials of points are dropped"),
        (!coloured && !colors.is_empty(), "remodeling.mesh.partial-point-colors", "point colours are dropped because not every point has one"),
        (coloured && colors.iter().any(|c| rounded(c.r) || rounded(c.g) || rounded(c.b)), "remodeling.mesh.point-color-depth", "point colours are rounded to 8 bits"),
    ]);
    Ok((scene, diagnostics))
}

/// 📤️ Every source frame as one `semio/image` frame, in stream then frame order, as RGBA8. A frame's delay is the time to
/// the next frame of its stream; the last one takes the stream's frame rate.
pub fn scene_frames_image(scene: &RemodelingSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), String>) -> Result<(SemioImageSnapshot, Vec<Diagnostic>), String> {
    let mut image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), colorspace: SemioColorspace::Rgba, bit_depth: 8, ..SemioImageSnapshot::default() };
    let (mut missing, mut resized, mut reencoded) = (0usize, 0usize, false);
    for stream in &scene.streams {
        for (at, frame) in stream.frames.iter().enumerate() {
            checkpoint()?;
            let Some(asset) = remodeling_asset(scene, &frame.asset_id) else {
                missing += 1;
                continue;
            };
            let bytes = base64_codec::base64_standard_decode(asset.data.as_bytes()).map_err(|error| error.to_string())?;
            reencoded |= bytes.starts_with(&[0xFF, 0xD8]);
            let decoded = raster_image(&bytes).map_err(|error| format!("frame {} of stream {}: {error}", frame.index, stream.id))?;
            let pixels = decoded.frames.into_iter().next().ok_or_else(|| format!("asset {} decodes to no pixels", frame.asset_id))?.rgba8;
            if image.frames.is_empty() {
                (image.width, image.height) = (decoded.width, decoded.height);
            } else if (image.width, image.height) != (decoded.width, decoded.height) {
                resized += 1;
                continue;
            }
            let delay = match stream.frames.get(at + 1) {
                Some(next) => next.timestamp_ms - frame.timestamp_ms,
                None if stream.fps_hint > 0.0 => 1_000.0 / stream.fps_hint,
                None => 0.0,
            };
            image.frames.push(SemioImageFrame { delay_ms: delay.round().max(0.0) as u32, rgba8: pixels });
        }
    }
    if image.frames.is_empty() {
        return Err("the document holds no readable source frame".into());
    }
    let mut diagnostics = document_losses(scene);
    diagnostics.extend(losses([
        (scene.streams.len() > 1, "remodeling.image.streams", "several streams are concatenated and their boundaries are lost"),
        (scene.streams.iter().any(|s| s.camera_id.is_some() || s.sync_offset_ms != 0.0 || s.source.is_some()), "remodeling.image.stream-metadata", "camera links, sync offsets and video source descriptions are not carried"),
        (reencoded, "remodeling.image.jpeg", "JPEG frames are decoded; their compressed bytes and embedded metadata are not carried"),
        (owned_surface(scene).is_some() || scene_cloud_semio(scene).is_ok(), "remodeling.image.geometry", "the reconstructed geometry is not carried by an image"),
    ]));
    if missing > 0 {
        diagnostics.push(loss("remodeling.image.missing-frames", format!("{missing} frames have no stored pixels and are dropped")));
    }
    if resized > 0 {
        diagnostics.push(loss("remodeling.image.frame-size", format!("{resized} frames differ from {}x{} and are dropped", image.width, image.height)));
    }
    Ok((image, diagnostics))
}

/// 📥️ Every frame of a `semio/image` as one PNG source frame of one image sequence.
pub fn scene_from_hub_image(image: &SemioImageSnapshot, checkpoint: &mut dyn FnMut() -> Result<(), String>) -> Result<(RemodelingSnapshot, Vec<Diagnostic>), String> {
    if image.frames.is_empty() {
        return Err("the image holds no frame".into());
    }
    let mut scene = default_remodeling_scene();
    let mut frames = Vec::with_capacity(image.frames.len());
    let mut timestamp_ms = 0.0;
    for (at, frame) in image.frames.iter().enumerate() {
        checkpoint()?;
        let single = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width: image.width, height: image.height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![frame.clone()], icc: None, metadata: Vec::new() };
        let asset = image_asset_from_semio_image_snapshot(&single)?;
        let asset_id = format!("image-import-{at}");
        let content = durable_remodeling_asset(&asset).ok_or("a frame exceeds the durable image envelope")?;
        let handle = image_asset_child_handle(&asset_id, &asset);
        scene.durable_artifacts.cold_insert(handle.child_id.clone(), content);
        scene.assets.cold_insert(asset_id.clone(), handle);
        frames.push(FrameRef { index: u32::try_from(at).map_err(|error| error.to_string())?, timestamp_ms, asset_id });
        timestamp_ms += f64::from(frame.delay_ms);
    }
    let fps_hint = image.frames.last().filter(|frame| frame.delay_ms > 0).map_or(0.0, |frame| 1_000.0 / f64::from(frame.delay_ms));
    scene.streams.push(MediaStream { id: "image-import".into(), name: "Imported image".into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint, frames, source: None });
    let diagnostics = losses([
        (image.icc.is_some(), "remodeling.image.icc", "the colour profile is dropped"),
        (!image.metadata.is_empty(), "remodeling.image.metadata", "image metadata is dropped"),
        (image.colorspace != SemioColorspace::Rgba || image.bit_depth != 8, "remodeling.image.color-layout", "frames are stored as 8-bit RGBA"),
    ]);
    Ok((scene, diagnostics))
}
