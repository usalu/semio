//! 🎁️ Products and outbox of the reconstruction session: the content leaves, the resumable product preparation and the outbox that publishes the outcome in turns. See [`super`].

use super::*;

//#region 🔖️Products
/// 🧱️ Raw leaves of one durable content entry under construction, content-addressed once complete.
#[derive(semio_framework_value::RetireOwned)]
struct ContentLeaves {
    pub(super) kind: RemodelingContentKind,
    pub(super) leaves: Vec<Vec<u8>>,
    pub(super) digest: RemodelingContentDigest,
    pub(super) bytes: usize,
}

impl ContentLeaves {
    pub(super) fn new(kind: RemodelingContentKind) -> Self {
        Self { kind, leaves: Vec::new(), digest: RemodelingContentDigest::default(), bytes: 0 }
    }

    pub(super) fn push(&mut self, leaf: Vec<u8>) {
        self.digest.record(&leaf);
        self.bytes += leaf.len();
        self.leaves.push(leaf);
    }

    /// 📦️ `append-content` ops of `CONTENT_LEAVES_PER_OP` leaves each, and the content id.
    fn into_ops(self, mime: Option<String>, width: u32, height: u32) -> (String, u64, Vec<RemodelingMutation>) {
        let content_id = self.digest.content_id(self.kind);
        let count = self.leaves.len() as u64;
        let mut ops = Vec::with_capacity(self.leaves.len().div_ceil(CONTENT_LEAVES_PER_OP));
        let mut leaves = self.leaves.into_iter();
        for first in (0..count).step_by(CONTENT_LEAVES_PER_OP) {
            let chunks = leaves.by_ref().take(CONTENT_LEAVES_PER_OP).map(ByteBuffer).collect();
            ops.push(append_content::append_content(AppendContent { content_id: content_id.clone(), kind: self.kind, mime: mime.clone(), width, height, first, chunks }));
        }
        (content_id, count, ops)
    }
}

/// 📐️ Leaves one `append-content` op carries; with base64 wire text it stays well inside one tick.
const CONTENT_LEAVES_PER_OP: usize = 16;
/// ⏱️ Leaves one product turn encodes.
const CONTENT_LEAVES_PER_TURN: usize = 16;
/// 🔤️ Base64 characters decoded into one texture leaf.
const TEXTURE_LEAF_CHARS: usize = 4_096;
/// 🔢️ Payload bytes of one mesh leaf behind its field tag.
const MESH_LEAF_VALUE_BYTES: usize = (REMODELING_DURABLE_CHUNK_RAW_BYTES - 1) / 4 * 4;

/// 🧊️ Field-tagged mesh leaves `[tag, values…]`, the numeric fields packed where [`MeshPacking`] fits them, and
/// base64-decoded texture leaves, encoded a bounded number per turn.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct MeshEncoding {
    mesh: semio_framework_mesh_engine::MeshData,
    texture: Vec<u8>,
    texture_size: (u32, u32),
    texture_jpeg: bool,
    packing: MeshPacking,
    field: u8,
    at: usize,
    content: ContentLeaves,
    texture_content: ContentLeaves,
}

impl MeshEncoding {
    /// 🌱️ Admits a mesh the document can hold; `None` when it cannot be stored.
    fn new(mut mesh: semio_framework_mesh_engine::MeshData) -> Option<Self> {
        let texture = mesh.paint_texture_base64.take().filter(|_| !mesh.uvs.is_empty()).map(String::into_bytes).unwrap_or_default();
        if !mesh_is_within_resolution_envelope(&mesh) || texture.len() / 4 * 3 > RemodelingContentKind::Image.max_bytes() {
            return None;
        }
        let (texture_jpeg, texture_size) = if texture.is_empty() {
            (false, (0, 0))
        } else {
            let header = base64_codec::base64_standard_decode(&texture[..texture.len().min(TEXTURE_LEAF_CHARS)]).ok()?;
            let (mime, width, height) = remodeling_texture_layout(&header)?;
            (mime == "image/jpeg", (width, height))
        };
        let packing = MeshPacking::of(&mesh);
        Some(Self { mesh, texture, texture_size, texture_jpeg, packing, field: 0, at: 0, content: ContentLeaves::new(RemodelingContentKind::Mesh), texture_content: ContentLeaves::new(RemodelingContentKind::Image) })
    }

    /// ⏭️ One mesh or texture leaf; `false` once everything is encoded, `None` when the texture is not base64.
    fn step(&mut self) -> Option<bool> {
        const WIDTH: usize = MESH_LEAF_VALUE_BYTES / 4;
        fn words<T: Copy>(values: &[T], at: usize, bytes: impl Fn(T) -> [u8; 4]) -> (Vec<u8>, usize) {
            let window = &values[at.min(values.len())..values.len().min(at + WIDTH)];
            (window.iter().flat_map(|value| bytes(*value)).collect(), window.len())
        }
        while self.field < 11 {
            let (mesh, at) = (&self.mesh, self.at);
            if let Some((leaf, used)) = self.packing.leaf(mesh, self.field, at) {
                if used == 0 {
                    self.field += 1;
                    self.at = 0;
                    continue;
                }
                self.at += used;
                self.content.push(leaf);
                return Some(true);
            }
            let (values, used) = match self.field {
                0 => words(&mesh.positions, at, f32::to_le_bytes),
                1 => words(&mesh.normals, at, f32::to_le_bytes),
                2 => words(&mesh.colors, at, f32::to_le_bytes),
                3 => words(&mesh.indices, at, u32::to_le_bytes),
                4 => words(&mesh.uvs, at, f32::to_le_bytes),
                5 => words(&mesh.face_ids, at, u32::to_le_bytes),
                6 => words(&mesh.vertex_ids, at, u32::to_le_bytes),
                7 => words(&mesh.edge_positions, at, f32::to_le_bytes),
                8 => words(&mesh.edge_ids, at, u32::to_le_bytes),
                9 => words(&mesh.edge_uvs, at, f32::to_le_bytes),
                _ => {
                    let window = &mesh.edge_is_seam[at.min(mesh.edge_is_seam.len())..mesh.edge_is_seam.len().min(at + REMODELING_DURABLE_CHUNK_RAW_BYTES - 1)];
                    (window.to_vec(), window.len())
                }
            };
            if used == 0 {
                self.field += 1;
                self.at = 0;
                continue;
            }
            self.at += used;
            let mut leaf = Vec::with_capacity(values.len() + 1);
            leaf.push(self.field);
            leaf.extend_from_slice(&values);
            self.content.push(leaf);
            return Some(true);
        }
        if self.at >= self.texture.len() {
            return Some(false);
        }
        let window = &self.texture[self.at..self.texture.len().min(self.at + TEXTURE_LEAF_CHARS)];
        self.texture_content.push(base64_codec::base64_standard_decode(window).ok()?);
        self.at += window.len();
        Some(true)
    }
}

/// ☁️ The dense cloud as raw position leaves, every `stride`-th point when it exceeds the content envelope.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct DenseEncoding {
    at: usize,
    stride: usize,
    content: ContentLeaves,
}

/// 🛤️ The document's summary of one motion track.
fn motion_track_summary(track: &MotionTrack) -> MotionTrackSummary {
    MotionTrackSummary { id: format!("track-{}", track.id), length: track.length, class: if track.moving { TrackClass::Moving } else { TrackClass::Static }, mean_speed: track.mean_speed as f32 }
}

/// 🔭️ The `lens-estimates` asset text; `stream_ids` is indexed by the engine's stream ordinal.
fn lens_estimates_text(lenses: &[StreamLens], stream_ids: &[String]) -> Option<String> {
    let lenses: Vec<StreamLensEstimate> = lenses
        .iter()
        .filter_map(|lens| {
            let estimate = &lens.estimate;
            let radial = match (estimate.intrinsics.distortion, estimate.radial_sigma) {
                (remodeling_camera::Distortion::BrownConrady { k1, k2, .. }, Some(sigma)) => Some(RadialEstimate { coefficients: [k1, k2], sigma }),
                _ => None,
            };
            Some(StreamLensEstimate { stream_id: stream_ids.get(lens.stream as usize)?.clone(), extent: lens.extent, focal: [estimate.intrinsics.fx, estimate.intrinsics.fy], principal: [estimate.intrinsics.cx, estimate.intrinsics.cy], focal_sigma: estimate.focal_sigma_px, radial, rms_px: estimate.rms_px, cameras: estimate.cameras as u32, observations: estimate.observations as u32 })
        })
        .collect();
    (!lenses.is_empty()).then(|| semio_framework_pack_json::to_json_string(&LensEstimates { lenses }))
}

/// 🛤️ The `motion-paths` asset text of the moving tracks; `stream_ids` is indexed by the tracked stream ordinal.
fn motion_paths_text(tracks: &[MotionTrack], stream_ids: &[String]) -> Option<String> {
    let tracks: Vec<MotionPath> = tracks
        .iter()
        .filter(|track| track.moving)
        .filter_map(|track| {
            let samples = track.samples.iter().map(|sample| MotionPathSample { frame_index: sample.frame, pixel: sample.pixel, position: sample.position.map(|position| position.map(|value| value as f32)) }).collect();
            Some(MotionPath { id: format!("track-{}", track.id), stream_id: stream_ids.get(track.stream as usize)?.clone(), extent: track.extent, samples })
        })
        .collect();
    (!tracks.is_empty()).then(|| semio_framework_pack_json::to_json_string(&MotionPaths { tracks }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum ProductPhase {
    Sparse,
    Dense,
    Quality,
    Mesh,
    Encode,
    Geo,
    Dsm,
    Dtm,
    Commit,
    Done,
}

/// 🏁️ What one bounded product unit yielded.
#[derive(semio_framework_value::RetireOwned)]
pub(super) enum ProductYield {
    Working,
    Op(RemodelingMutation),
    Step(ReconstructionRunReason, Vec<u64>),
    Failed(ReconstructionRunReason),
    Done,
}

/// 🏭️ The product preparation after the engine finished: sparse leaves, QC, mesh leaves, DSM/DTM rasters,
/// then the one `commit-reconstruction` op.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct ProductPreparation {
    pub(super) phase: ProductPhase,
    camera_cursor: usize,
    point_cursor: usize,
    points_total: usize,
    quality_cursor: usize,
    quality_squared_error_sum: f64,
    quality_observations: usize,
    quality_points: BTreeSet<usize>,
    trajectory: Vec<CameraPosePreview>,
    sparse_leaves: ContentLeaves,
    sparse_colours: Vec<u8>,
    sparse: Option<SparseCloud>,
    watertight: Option<WatertightReportSnapshot>,
    qc: Option<QcReportSnapshot>,
    pub(super) mesh: Option<Box<RemodelingMesh>>,
    encoding: Option<Box<MeshEncoding>>,
    dense: Option<Box<DenseEncoding>>,
    geo_preparation: Option<TerminalGeoPreparation>,
    pending_dtm: Option<remodeling_geo::Raster>,
    raster: Option<(RasterPngPreparation, ContentLeaves, &'static str)>,
    pub(super) assets: Vec<ReconstructionAssetCommit>,
    pub(super) geo: Option<GeoProducts>,
    pending: VecDeque<ProductYield>,
    pub(super) gcp_count: usize,
    base_tracks: Vec<MotionTrackSummary>,
    stream_ids: Vec<String>,
    motion_stored: bool,
    base_lenses: bool,
    lenses_stored: bool,
}

impl ProductPreparation {
    pub(super) fn new(gcp_count: usize, base_tracks: Vec<MotionTrackSummary>, stream_ids: Vec<String>, base_lenses: bool) -> Self {
        Self {
            phase: ProductPhase::Sparse,
            camera_cursor: 0,
            point_cursor: 0,
            points_total: 0,
            quality_cursor: 0,
            quality_squared_error_sum: 0.0,
            quality_observations: 0,
            quality_points: BTreeSet::new(),
            trajectory: Vec::new(),
            sparse_leaves: ContentLeaves::new(RemodelingContentKind::Sparse),
            sparse_colours: Vec::new(),
            sparse: None,
            watertight: None,
            qc: None,
            mesh: None,
            encoding: None,
            dense: None,
            geo_preparation: None,
            pending_dtm: None,
            raster: None,
            assets: Vec::new(),
            geo: None,
            pending: VecDeque::new(),
            gcp_count,
            base_tracks,
            stream_ids,
            motion_stored: false,
            base_lenses,
            lenses_stored: false,
        }
    }

    fn queue_content(&mut self, content: ContentLeaves, mime: Option<String>, width: u32, height: u32) -> (String, u64) {
        let (leaves, bytes) = (content.leaves.len() as u64, content.bytes as u64);
        let (content_id, count, ops) = content.into_ops(mime, width, height);
        self.pending.push_back(ProductYield::Step(ReconstructionRunReason::ContentPrepared, vec![leaves, bytes]));
        self.pending.extend(ops.into_iter().map(ProductYield::Op));
        (content_id, count)
    }

    fn queue_colours(&mut self) {
        let colours = std::mem::take(&mut self.sparse_colours);
        if colours.is_empty() {
            return;
        }
        let mut content = ContentLeaves::new(RemodelingContentKind::Image);
        for leaf in colours.chunks(REMODELING_DURABLE_CHUNK_RAW_BYTES) {
            content.push(leaf.to_vec());
        }
        let content_id = self.queue_content(content, Some(SPARSE_COLOURS_MIME.into()), 0, 0).0;
        self.assets.push(ReconstructionAssetCommit { id: SPARSE_COLOURS_ASSET_ID.into(), content_id: Some(content_id) });
    }

    pub(super) fn advance(&mut self, engine: &mut ReconstructionEngine) -> ProductYield {
        if let Some(pending) = self.pending.pop_front() {
            return pending;
        }
        match self.phase {
            ProductPhase::Sparse => {
                let chunk = engine.terminal_sparse_chunk(self.camera_cursor, self.point_cursor, TERMINAL_CAMERA_WORK, TERMINAL_POINT_WORK);
                for (entity, pose) in &chunk.camera_poses {
                    self.trajectory.push(camera_pose_preview(*entity, pose));
                }
                self.points_total += chunk.packed_points.len() / 3;
                let room = (RemodelingContentKind::Sparse.max_bytes() - self.sparse_leaves.bytes) / 12 * 3;
                let kept = &chunk.packed_points[..chunk.packed_points.len().min(room)];
                if !kept.is_empty() {
                    self.sparse_leaves.push(kept.iter().flat_map(|value| value.to_le_bytes()).collect());
                    self.sparse_colours.extend_from_slice(&chunk.packed_colors[..chunk.packed_colors.len().min(kept.len())]);
                }
                self.camera_cursor = chunk.next_camera;
                self.point_cursor = chunk.next_point;
                if chunk.complete {
                    self.phase = ProductPhase::Dense;
                    let kept_points = self.sparse_leaves.bytes / 12;
                    if kept_points < self.points_total {
                        self.pending.push_back(ProductYield::Step(ReconstructionRunReason::SparseCapped, vec![kept_points as u64, self.points_total as u64]));
                    }
                    let content = std::mem::replace(&mut self.sparse_leaves, ContentLeaves::new(RemodelingContentKind::Sparse));
                    if !content.leaves.is_empty() {
                        let (content_id, count) = self.queue_content(content, None, 0, 0);
                        self.sparse = Some(SparseCloud { points: Float32Buffer::Content { content_id: content_id.clone(), chunk_count: count }, colors: None });
                        self.queue_colours();
                    }
                }
                ProductYield::Working
            }
            ProductPhase::Dense => {
                let points = engine.dense_positions();
                let dense = self.dense.get_or_insert_with(|| Box::new(DenseEncoding { at: 0, stride: points.len().div_ceil(RemodelingContentKind::Sparse.max_bytes() / 12).max(1), content: ContentLeaves::new(RemodelingContentKind::Sparse) }));
                for _ in 0..CONTENT_LEAVES_PER_TURN {
                    let leaf: Vec<u8> = points.iter().skip(dense.at).step_by(dense.stride).take(MESH_LEAF_VALUE_BYTES / 12).flat_map(|point| point.iter().flat_map(|value| (*value as f32).to_le_bytes())).collect();
                    if leaf.is_empty() {
                        break;
                    }
                    dense.at += leaf.len() / 12 * dense.stride;
                    dense.content.push(leaf);
                }
                if dense.at >= points.len() {
                    let total = points.len() as u64;
                    let content = self.dense.take().expect("dense encoding in progress").content;
                    if !content.leaves.is_empty() {
                        let kept = content.bytes as u64 / 12;
                        if kept < total {
                            self.pending.push_back(ProductYield::Step(ReconstructionRunReason::DenseTraceCapped, vec![kept, total]));
                        }
                        let (content_id, chunk_count) = self.queue_content(content, None, 0, 0);
                        self.pending.push_back(ProductYield::Op(replace_dense(Some(DenseCloud { positions: Float32Buffer::Content { content_id, chunk_count }, colors: None, confidence: None, classification: None }))));
                    }
                    self.phase = ProductPhase::Quality;
                }
                ProductYield::Working
            }
            ProductPhase::Quality => {
                let chunk = engine.terminal_quality_chunk(self.quality_cursor, TERMINAL_QUALITY_WORK);
                self.quality_cursor = chunk.next_observation;
                self.quality_squared_error_sum += chunk.squared_error_sum;
                self.quality_observations += chunk.observation_count;
                self.quality_points.extend(chunk.point_indices);
                if chunk.complete {
                    self.watertight = engine.terminal_watertight_report().as_ref().map(watertight_snapshot);
                    let accepted = engine.accepted_frame_count();
                    let mut warnings = Vec::new();
                    if self.watertight.as_ref().is_some_and(|report| !report.is_watertight) {
                        warnings.push(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QC_WARNING_MESH_NOT_WATERTIGHT.into());
                    }
                    if self.gcp_count > 0 {
                        warnings.push(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QC_WARNING_GCP_CHECKPOINT_RMSE_MISSING.into());
                    }
                    self.qc = Some(QcReportSnapshot {
                        reprojection_rms_px: if self.quality_observations == 0 { 0.0 } else { (self.quality_squared_error_sum / self.quality_observations as f64).sqrt() },
                        gcp_checkpoint_rmse: None,
                        watertight: self.watertight.clone(),
                        mean_track_length: if self.quality_points.is_empty() { 0.0 } else { self.quality_observations as f32 / self.quality_points.len() as f32 },
                        registered_frame_ratio: if accepted == 0 { 0.0 } else { self.trajectory.len() as f32 / accepted as f32 },
                        dense_coverage_ratio: 0.0,
                        warnings,
                    });
                    self.phase = ProductPhase::Mesh;
                }
                ProductYield::Working
            }
            ProductPhase::Mesh => {
                let Some(mesh) = engine.take_mesh().filter(|mesh| !mesh.indices.is_empty()) else {
                    self.phase = ProductPhase::Geo;
                    return ProductYield::Working;
                };
                let (vertices, triangles) = ((mesh.positions.len() / 3) as u64, (mesh.indices.len() / 3) as u64);
                match MeshEncoding::new(mesh) {
                    Some(encoding) => {
                        self.encoding = Some(Box::new(encoding));
                        self.phase = ProductPhase::Encode;
                        ProductYield::Working
                    }
                    None => {
                        self.phase = ProductPhase::Done;
                        self.pending.push_back(ProductYield::Failed(ReconstructionRunReason::MeshNotStored));
                        ProductYield::Step(ReconstructionRunReason::MeshOutsideEnvelope, vec![vertices, triangles])
                    }
                }
            }
            ProductPhase::Encode => {
                let Some(encoding) = self.encoding.as_mut() else { return ProductYield::Failed(ReconstructionRunReason::MeshNotStored) };
                for _ in 0..CONTENT_LEAVES_PER_TURN {
                    match encoding.step() {
                        Some(true) => continue,
                        Some(false) => {
                            let encoding = *self.encoding.take().expect("mesh encoding in progress");
                            let (content_id, count) = self.queue_content(encoding.content, None, 0, 0);
                            let texture_asset_id = (!encoding.texture_content.leaves.is_empty()).then(|| {
                                let (texture_id, _) = self.queue_content(encoding.texture_content, Some(if encoding.texture_jpeg { "image/jpeg" } else { "image/png" }.into()), encoding.texture_size.0, encoding.texture_size.1);
                                self.assets.push(ReconstructionAssetCommit { id: REMODELING_RECONSTRUCTION_TEXTURE_ASSET_ID.into(), content_id: Some(texture_id) });
                                REMODELING_RECONSTRUCTION_TEXTURE_ASSET_ID.to_string()
                            });
                            self.mesh = Some(Box::new(RemodelingMesh { mesh: remodeling_mesh_content_handle(&content_id, count), source: MeshSource::Reconstructed, texture_asset_id, watertight: self.watertight.clone() }));
                            self.phase = ProductPhase::Geo;
                            break;
                        }
                        None => return ProductYield::Failed(ReconstructionRunReason::MeshNotStored),
                    }
                }
                ProductYield::Working
            }
            ProductPhase::Geo => {
                match self.geo_preparation.as_mut() {
                    None => {
                        self.geo_preparation = engine.begin_terminal_geo();
                        if self.geo_preparation.is_none() {
                            self.phase = ProductPhase::Commit;
                        }
                    }
                    Some(preparation) => {
                        if engine.advance_terminal_geo(preparation, TERMINAL_GEO_WORK) {
                            let products = self.geo_preparation.take().and_then(ReconstructionEngine::finish_terminal_geo);
                            match products {
                                Some(products) => {
                                    self.pending_dtm = Some(products.dtm);
                                    self.raster = Some((RasterPngPreparation::new(products.dsm), ContentLeaves::new(RemodelingContentKind::Image), REMODELING_RECONSTRUCTION_DSM_ASSET_ID));
                                    self.phase = ProductPhase::Dsm;
                                }
                                None => self.phase = ProductPhase::Commit,
                            }
                        }
                    }
                }
                ProductYield::Working
            }
            ProductPhase::Dsm | ProductPhase::Dtm => {
                let Some((encoder, content, _)) = self.raster.as_mut() else { return ProductYield::Failed(ReconstructionRunReason::RasterFailed) };
                match encoder.advance(RASTER_CELL_WORK) {
                    RasterPngProgress::Working => ProductYield::Working,
                    RasterPngProgress::Chunk(bytes) => {
                        content.push(bytes);
                        ProductYield::Working
                    }
                    RasterPngProgress::Failed => ProductYield::Failed(ReconstructionRunReason::RasterFailed),
                    RasterPngProgress::Complete => {
                        let (encoder, content, asset_id) = self.raster.take().expect("completed raster");
                        let (content_id, _) = self.queue_content(content, Some("image/png".into()), encoder.width(), encoder.height());
                        self.assets.push(ReconstructionAssetCommit { id: asset_id.into(), content_id: Some(content_id) });
                        if self.phase == ProductPhase::Dsm {
                            let dtm = self.pending_dtm.take().expect("DTM retained through DSM encoding");
                            self.raster = Some((RasterPngPreparation::new(dtm), ContentLeaves::new(RemodelingContentKind::Image), REMODELING_RECONSTRUCTION_DTM_ASSET_ID));
                            self.phase = ProductPhase::Dtm;
                        } else {
                            self.geo = Some(GeoProducts { dsm_asset_id: Some(REMODELING_RECONSTRUCTION_DSM_ASSET_ID.into()), dtm_asset_id: Some(REMODELING_RECONSTRUCTION_DTM_ASSET_ID.into()), ortho_asset_id: None });
                            self.phase = ProductPhase::Commit;
                        }
                        ProductYield::Working
                    }
                }
            }
            ProductPhase::Commit if engine.params.motion.is_some() && !self.motion_stored && (self.sparse.is_some() || self.mesh.is_some()) => {
                self.motion_stored = true;
                let content_id = motion_paths_text(engine.motion_tracks(), &self.stream_ids).map(|text| {
                    let mut content = ContentLeaves::new(RemodelingContentKind::Image);
                    for leaf in text.as_bytes().chunks(REMODELING_DURABLE_CHUNK_RAW_BYTES) {
                        content.push(leaf.to_vec());
                    }
                    self.queue_content(content, Some(MOTION_PATHS_MIME.into()), 0, 0).0
                });
                self.assets.push(ReconstructionAssetCommit { id: MOTION_PATHS_ASSET_ID.into(), content_id });
                ProductYield::Working
            }
            ProductPhase::Commit if !self.lenses_stored && (self.base_lenses || !engine.lens_estimates().is_empty()) && (self.sparse.is_some() || self.mesh.is_some()) => {
                self.lenses_stored = true;
                let content_id = lens_estimates_text(engine.lens_estimates(), &self.stream_ids).map(|text| {
                    let mut content = ContentLeaves::new(RemodelingContentKind::Image);
                    for leaf in text.as_bytes().chunks(REMODELING_DURABLE_CHUNK_RAW_BYTES) {
                        content.push(leaf.to_vec());
                    }
                    self.queue_content(content, Some(LENS_ESTIMATES_MIME.into()), 0, 0).0
                });
                self.assets.push(ReconstructionAssetCommit { id: LENS_ESTIMATES_ASSET_ID.into(), content_id });
                ProductYield::Working
            }
            ProductPhase::Commit => {
                self.phase = ProductPhase::Done;
                let trajectory = (!self.trajectory.is_empty()).then(|| CameraTrajectory { poses: std::mem::take(&mut self.trajectory) });
                if self.sparse.is_none() && self.mesh.is_none() {
                    return ProductYield::Done;
                }
                if engine.params.motion.is_some() {
                    let tracks: Vec<MotionTrackSummary> = engine.motion_tracks().iter().map(motion_track_summary).collect();
                    if tracks != self.base_tracks {
                        self.pending.push_back(ProductYield::Op(replace_tracks(tracks)));
                    }
                }
                ProductYield::Op(commit_reconstruction(CommitReconstruction { sparse: self.sparse.take(), trajectory, mesh: self.mesh.take(), geo: self.geo.take(), qc: self.qc.take(), assets: std::mem::take(&mut self.assets) }))
            }
            ProductPhase::Done => ProductYield::Done,
        }
    }
}
//#endregion 🔖️Products

//#region 📤️Outbox
/// 🧭️ Where one publication stands between the job and its driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OutboxPhase {
    Idle,
    Building,
    Delivered,
    Retiring,
}

/// 📤️ One original payload source and the publication that lends it; the source never moves while the loan lives.
#[derive(Default)]
pub(super) struct Outbox {
    pub(super) publication: RetainedJobPublication,
    pub(super) source: Vec<u8>,
    pub(super) kind: Option<JobPublicationKind>,
    retiring: bool,
}

impl Outbox {
    pub(super) fn begin(&mut self, kind: JobPublicationKind, source: Vec<u8>) {
        self.source = source;
        self.kind = Some(kind);
    }

    pub(super) fn phase(&self, cx: &StepContext<'_>) -> Result<OutboxPhase, ValueError> {
        let Some(kind) = self.kind else { return Ok(OutboxPhase::Idle) };
        if self.retiring {
            return Ok(OutboxPhase::Retiring);
        }
        let demand = self.publication.advance_demands(kind, &self.source, cx)?;
        let delivered = self.publication.published().is_some() && demand.copy_bytes == 0 && demand.capacity_bytes == 0 && demand.release_bytes == 0 && demand.depth == 0;
        Ok(if delivered { OutboxPhase::Delivered } else { OutboxPhase::Building })
    }

    pub(super) fn advance<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        let kind = self.kind.expect("a building outbox owns its publication kind");
        self.publication.advance_from_source(kind, &self.source, cx)
    }

    pub(super) fn retire_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), ValueError> {
        self.retiring = true;
        let grant = cx.retained_grant();
        let publication = &mut self.publication;
        let Some((step, _)) = cx.with_original_effect(grant, |_, effect| publication.close_step(effect).result)? else { return Ok(()) };
        match step? {
            RetainedCloneStep::Progress(progress) => cx.consume_retained(progress),
            RetainedCloneStep::Complete(progress) => {
                cx.consume_retained(progress)?;
                self.kind = None;
                self.retiring = false;
                self.source = Vec::new();
                Ok(())
            }
        }
    }

    pub(super) fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.publication.borrow_outcome(descriptor)
    }

    pub(super) fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        if self.kind.is_none() && self.publication.terminal_is_empty() {
            return Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()));
        }
        self.retiring = true;
        let step = self.publication.close_step(effect).result?;
        if self.publication.terminal_is_empty() {
            self.kind = None;
            self.retiring = false;
            self.source = Vec::new();
        }
        Ok(step)
    }

    pub(super) fn retirement_demands(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.publication.retirement_demands()
    }

    pub(super) fn terminal_is_empty(&self) -> bool {
        self.kind.is_none() && self.publication.terminal_is_empty()
    }
}

pub(super) fn borrow_remodel_outcome<'a>(outbox: &'a Outbox, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
    match descriptor.kind() {
        JobOutcomeKind::Yield => descriptor.yielded(),
        JobOutcomeKind::Cancelled => descriptor.cancelled(),
        JobOutcomeKind::Complete => descriptor.complete(None, None),
        JobOutcomeKind::PreviewReady | JobOutcomeKind::CheckpointReady { .. } | JobOutcomeKind::Fault => outbox.borrow_outcome(descriptor),
    }
}

pub(super) fn close_outbox_turn(outbox: &mut Outbox, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
    if outbox.terminal_is_empty() {
        return Ok(None);
    }
    outbox.close_step(effect).map(Some)
}

pub(super) fn settled(effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, result: Result<RetainedCloneStep, ValueError>, charge: bool) -> semio_framework_value::RetainedWorkPoll<RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {
    let result = result.and_then(|step| match charge {
        true if !effect.performed(1)? => Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "reconstruction close exceeded its original action")),
        _ => Ok(step),
    });
    semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() })
}
//#endregion 📤️Outbox

#[cfg(test)]
#[path = "🧪️tests/📦️mesh-publication/🦀️.rs"]
mod mesh_publication_tests;
