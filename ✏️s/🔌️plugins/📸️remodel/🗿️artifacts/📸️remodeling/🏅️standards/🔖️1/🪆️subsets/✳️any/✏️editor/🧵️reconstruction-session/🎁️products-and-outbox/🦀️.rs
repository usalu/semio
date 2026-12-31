//! 🎁️ Products and outbox of the reconstruction session: the content leaves, the resumable product preparation and the outbox that publishes the outcome in turns. See [`super`].

use super::*;

#[path = "📇️capture-source.rs"]
mod capture_source;
pub use capture_source::{CaptureSource, CaptureSourceCursor};
#[cfg(test)]
#[path = "🧪️tests/📇️capture-source/🦀️.rs"]
mod capture_source_tests;
#[cfg(test)]
#[path = "🧪️tests/📷️terminal-camera/🦀️.rs"]
mod terminal_camera_tests;

#[path = "🎯️.rs"]
mod point_quality_reduction;
use point_quality_reduction::PointQualityReduction;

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
    colours: Vec<u8>,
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

/// 🎯️ Bounded rows and encoded leaves of an optional sparse quality asset.
#[derive(semio_framework_value::RetireOwned)]
struct QualityPreparation {
    reducer: PointQualityReduction,
    valid: bool,
    rows: Vec<Vec<(f32, u16)>>,
    count: usize,
    encoder: Option<PointQualityEncoding>,
    content: ContentLeaves,
    outgoing: VecDeque<Vec<u8>>,
    content_id: Option<String>,
    first: u64,
}

impl QualityPreparation {
    fn new(kept: usize) -> Self {
        Self { reducer: PointQualityReduction::new(kept).expect("nonempty sparse prefix"), valid: true, rows: Vec::new(), count: 0, encoder: None, content: ContentLeaves::new(RemodelingContentKind::Image), outgoing: VecDeque::new(), content_id: None, first: 0 }
    }

    fn push_row(&mut self, row: (f32, u16)) {
        if self.rows.last().is_none_or(|page| page.len() == TERMINAL_POINT_WORK) { self.rows.push(Vec::with_capacity(TERMINAL_POINT_WORK)); }
        self.rows.last_mut().expect("quality page").push(row);
        self.count += 1;
    }

    fn observe(&mut self, point: usize, squared_error: Option<f64>) {
        if !self.valid { return; }
        match self.reducer.push(point, squared_error) {
            Ok(Some(row)) => self.push_row(row),
            Ok(None) => {},
            Err(_) => self.valid = false,
        }
    }

    fn finish(&mut self, kept: usize, invalid_point: Option<usize>) -> bool {
        if self.valid && invalid_point.is_none_or(|point| point >= kept) {
            match self.reducer.finish() {
                Ok(Some(row)) => self.push_row(row),
                Ok(None) => {},
                Err(_) => self.valid = false,
            }
        } else { self.valid = false; }
        if self.valid && self.count == kept { self.encoder = PointQualityEncoding::new(kept); }
        self.valid && self.encoder.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum ProductPhase {
    Sparse,
    Dense,
    Quality,
    QualityWarnings,
    QualityEncode,
    QualityPublish,
    Mesh,
    Encode,
    Geo,
    Dsm,
    Dtm,
    Commit,
    Done,
}

/// 📷️ Fixed solver pose held until its original captured frame is transferred.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct TerminalCamera { pub entity: u64, pub source_row: usize, pub rotation_wxyz: [f32; 4], pub translation: [f32; 3] }

/// 🏁️ What one bounded product unit yielded.
#[derive(semio_framework_value::RetireOwned)]
pub enum ProductYield {
    Camera(TerminalCamera),
    WarningScan,
    Warning(u64, usize),
    Working,
    Op(RemodelingMutation),
    Step(u16, Vec<u64>),
    Failed(u16),
    Done,
}

/// 🏭️ The product preparation after the engine finished: sparse leaves, QC, mesh leaves, DSM/DTM rasters,
/// then the one `commit-reconstruction` op.
#[derive(semio_framework_value::RetireOwned)]
pub struct ProductPreparation {
    /// 🧾️ The rejected pictures the run saw, joined by the unplaced ones in the quality report.
    frame_notes: Vec<String>,
    phase: ProductPhase,
    camera_cursor: usize,
    pending_camera: Option<TerminalCamera>,
    pending_camera_key: Option<String>,
    point_cursor: usize,
    points_total: usize,
    kept_points: usize,
    quality: Option<Box<QualityPreparation>>,
    quality_cursor: usize,
    warning_frame: usize,
    warning_pose: usize,
    warning_count: usize,
    warning_pending: Option<(u64, usize)>,
    warnings_scanned: bool,
    quality_squared_error_sum: f64,
    quality_observations: usize,
    quality_points: BTreeSet<usize>,
    trajectory: Vec<CameraPosePreview>,
    sparse_leaves: ContentLeaves,
    sparse_colours: Vec<u8>,
    sparse: Option<SparseCloud>,
    watertight: Option<WatertightReportSnapshot>,
    qc: Option<QcReportSnapshot>,
    mesh: Option<Box<RemodelingMesh>>,
    encoding: Option<Box<MeshEncoding>>,
    dense: Option<Box<DenseEncoding>>,
    geo_preparation: Option<TerminalGeoPreparation>,
    pending_dtm: Option<remodeling_geo::Raster>,
    raster: Option<(RasterPngPreparation, ContentLeaves, &'static str)>,
    assets: Vec<ReconstructionAssetCommit>,
    geo: Option<GeoProducts>,
    pending: VecDeque<ProductYield>,
    gcp_count: usize,
    base_tracks: Vec<MotionTrackSummary>,
    stream_ids: Vec<String>,
    motion_stored: bool,
    base_lenses: bool,
    lenses_stored: bool,
}

impl ProductPreparation {
    pub fn new(gcp_count: usize, base_tracks: Vec<MotionTrackSummary>, stream_ids: Vec<String>, base_lenses: bool, frame_notes: Vec<String>) -> Self {
        Self {
            phase: ProductPhase::Sparse,
            camera_cursor: 0,
            pending_camera: None,
            pending_camera_key: None,
            point_cursor: 0,
            points_total: 0,
            kept_points: 0,
            quality: None,
            quality_cursor: 0,
            warning_frame: 0,
            warning_pose: 0,
            warning_count: 0,
            warning_pending: None,
            warnings_scanned: false,
            quality_squared_error_sum: 0.0,
            frame_notes,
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

    /// 📏️ Quotes one bounded comparison of sorted engine frame indices.
    pub fn warning_scan_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 3 * std::mem::size_of::<usize>() + std::mem::size_of::<Option<(u64, usize)>>() + std::mem::size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// 🔎️ Advances one original frame or one camera-key comparison under the original turn.
    pub fn scan_warning(&mut self, engine: &ReconstructionEngine, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !matches!(self.phase, ProductPhase::QualityWarnings) || self.warning_pending.is_some() || self.warnings_scanned { return Err(ValueError::invariant("quality warning scan state changed")); }
            let demand = Self::warning_scan_demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let frame = engine.frames.get(self.warning_frame);
            let entity = frame.map(|frame| FrameCapture::entity(frame.capture.stream, frame.index));
            let row = frame.map(|frame| frame.capture.source_row.ok_or_else(|| ValueError::invariant("quality warning source row is absent"))).transpose()?;
            let placed = engine.reconstruction_camera(self.warning_pose).map(|(frame, _)| frame);
            if !effect.performed(1)? { return Err(ValueError::invariant("quality warning scan lost original work")); }
            if entity.is_none() || self.warning_count >= REMODELING_FRAME_NOTES_MAX { self.warnings_scanned = true; }
            else if placed.is_some_and(|frame| frame < self.warning_frame) { self.warning_pose += 1; }
            else if placed == Some(self.warning_frame) { self.warning_frame += 1; self.warning_pose += 1; }
            else { self.warning_pending = Some((entity.expect("frame exists"), row.expect("source row preflighted"))); }
            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("quality warning scan work") }
    }

    /// 📏️ Quotes placing a completed warning without discarding it on refusal.
    pub fn warning_accept_demand(&self) -> Result<(semio_framework_value::RetirementDemand, u64), ValueError> {
        let size = std::mem::size_of::<String>();
        let grow = self.frame_notes.len() == self.frame_notes.capacity();
        let capacity = if grow { self.frame_notes.len().checked_add(1).and_then(|n| n.checked_mul(size)).ok_or_else(|| ValueError::invariant("quality warnings exceed addressable size"))? } else { 0 };
        let release = if grow { self.frame_notes.capacity().saturating_mul(size) } else { 0 };
        let copy = std::mem::size_of::<Option<String>>() + size + std::mem::size_of::<Option<(u64, usize)>>() + 2 * std::mem::size_of::<usize>() + if grow { self.frame_notes.len().saturating_mul(size) } else { 0 };
        Ok((semio_framework_value::RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, release_bytes: release, depth: 1 }, 1 + if grow { self.frame_notes.len() as u64 } else { 0 }))
    }

    /// 📥️ Moves the exact captured-frame warning into the durable report owner.
    pub fn accept_warning(&mut self, entity: u64, warning: &mut Option<String>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.warning_pending.is_none_or(|(pending, _)| pending != entity) || warning.is_none() { return Err(ValueError::invariant("quality warning source changed")); }
            let (demand, work) = self.warning_accept_demand()?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
            if demand.capacity_bytes > 0 && effect.actual().is_some() { return Err(ValueError::invariant("quality warning allocation marker is occupied")); }
            if !effect.performed(work)? { return Err(ValueError::invariant("quality warning placement lost original work")); }
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if demand.capacity_bytes > 0 {
                *effect.actual() = Some(0);
                self.frame_notes.try_reserve_exact(1).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "quality warning directory allocation failed").with_retained_progress(progress))?;
                let actual = self.frame_notes.capacity().saturating_mul(std::mem::size_of::<String>());
                *effect.actual() = Some(actual);
                progress.retained_capacity_bytes = actual;
                progress.released_bytes = demand.release_bytes;
                if actual > demand.capacity_bytes { return Err(ValueError::invariant("quality warning directory exceeded its quote").with_retained_progress(progress)); }
            }
            self.frame_notes.push(warning.take().expect("quality warning retained"));
            self.warning_pending = None; self.warning_frame += 1; self.warning_count += 1;
            Ok(Some(progress))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("quality warning placement work") }
    }

    /// 📷️ The camera count while the final trajectory is being prepared.
    pub fn camera_count_pending(&self, engine: &ReconstructionEngine) -> Option<usize> {
        (self.pending.is_empty() && matches!(self.phase, ProductPhase::Sparse)).then(|| engine.reconstruction_extent().0)
    }

    /// 🔎️ Borrows the numeric terminal camera retained for its original capture.
    pub fn pending_camera(&self) -> Option<TerminalCamera> { self.pending_camera }

    /// 📏️ Quotes the placement of the selected numeric terminal camera.
    pub fn camera_begin_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<TerminalCamera>>(), depth: 1, ..Default::default() }
    }

    /// 📍️ Retains the exact engine camera only after its fixed owner placement is funded.
    pub fn begin_camera(&mut self, engine: &ReconstructionEngine, camera: TerminalCamera, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if self.pending_camera.is_some() { return Err(ValueError::invariant("terminal camera is already retained")); }
            let (frame, actual_pose) = engine.reconstruction_camera(self.camera_cursor).ok_or_else(|| ValueError::invariant("terminal camera disappeared"))?;
            let source = engine.frames.get(frame).ok_or_else(|| ValueError::invariant("terminal camera frame disappeared"))?;
            let (rotation_wxyz, translation) = camera_pose_components(&actual_pose);
            if FrameCapture::entity(source.capture.stream, source.index) != camera.entity || source.capture.source_row != Some(camera.source_row) || rotation_wxyz != camera.rotation_wxyz || translation != camera.translation { return Err(ValueError::invariant("terminal camera selection changed")); }
            let demand = Self::camera_begin_demand();
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(ValueError::invariant("terminal camera placement lost original work")); }
            self.pending_camera = Some(camera);
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("terminal camera placement work") }
    }

    /// 📏️ Quotes the next allocation or fixed transfer for one captured terminal camera.
    pub fn camera_accept_demand(&self, total: usize) -> Result<(semio_framework_value::RetirementDemand, u64), ValueError> {
        use semio_framework_value::RetirementDemand;
        let entity = self.pending_camera.ok_or_else(|| ValueError::invariant("terminal camera is absent"))?.entity;
        if self.camera_cursor >= total { return Err(ValueError::invariant("terminal camera count changed")); }
        if self.trajectory.capacity() < total {
            if !self.trajectory.is_empty() { return Err(ValueError::invariant("terminal camera directory changed")); }
            let capacity = total.checked_mul(std::mem::size_of::<CameraPosePreview>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| ValueError::invariant("terminal camera directory is too large"))?;
            return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<Vec<CameraPosePreview>>(), capacity_bytes: capacity, depth: 1, ..Default::default() }, 1));
        }
        if self.pending_camera_key.is_none() {
            let length = 4usize + entity.checked_ilog10().unwrap_or(0) as usize + 1;
            return Ok((RetirementDemand { copy_bytes: std::mem::size_of::<String>() + std::mem::size_of::<Option<String>>() + length, capacity_bytes: length, depth: 1, ..Default::default() }, 21 + length as u64));
        }
        Ok((RetirementDemand { copy_bytes: 2 * std::mem::size_of::<CameraPosePreview>() + std::mem::size_of::<usize>() + std::mem::size_of::<Option<TerminalCamera>>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📸️ Admits one genuine source capture into the terminal trajectory without losing it on refusal.
    pub fn accept_camera(&mut self, entity: u64, capture: &mut Option<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture>, total: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::RetainedWorkOutcome<(bool, RetainedCloneProgress)> {
        let before = effect.performed_boundary();
        let result = (|| {
            let (demand, work) = self.camera_accept_demand(total)?;
            if capture.is_none() || self.pending_camera.as_ref().is_none_or(|selected| selected.entity != entity) { return Err(ValueError::invariant("terminal camera capture does not match the selected source")); }
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok((false, RetainedCloneProgress::default())); }
            if effect.actual().is_some() && demand.capacity_bytes != 0 { return Err(ValueError::invariant("terminal camera allocation marker is occupied")); }
            let next = self.camera_cursor.checked_add(1).ok_or_else(|| ValueError::invariant("terminal camera cursor overflow"))?;
            if !effect.performed(work)? { return Err(ValueError::invariant("terminal camera lost original work")); }
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            if self.trajectory.capacity() < total {
                *effect.actual() = Some(0);
                self.trajectory.try_reserve_exact(total).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "terminal camera directory allocation failed").with_retained_progress(progress))?;
                let actual = self.trajectory.capacity().saturating_mul(std::mem::size_of::<CameraPosePreview>());
                *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual;
                if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("terminal camera directory exceeded its grant").with_retained_progress(progress)); }
                return Ok((false, progress));
            }
            if self.pending_camera_key.is_none() {
                let entity = self.pending_camera.expect("selected terminal camera").entity;
                let mut digits = [0u8; 20]; let mut index = digits.len(); let mut number = entity;
                loop { index -= 1; digits[index] = b'0' + (number % 10) as u8; number /= 10; if number == 0 { break; } }
                self.pending_camera_key = Some(String::new());
                let key = self.pending_camera_key.as_mut().expect("terminal camera key retained");
                *effect.actual() = Some(0);
                key.try_reserve_exact(demand.capacity_bytes).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "terminal camera key allocation failed").with_retained_progress(progress))?;
                let actual = key.capacity(); *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual;
                if actual > effect.grant().maximum_capacity_bytes { return Err(ValueError::invariant("terminal camera key exceeded its grant").with_retained_progress(progress)); }
                key.push_str("cam-"); key.push_str(std::str::from_utf8(&digits[index..]).expect("decimal digits are UTF-8"));
                return Ok((false, progress));
            }
            let camera = self.pending_camera.take().expect("selected terminal camera");
            let key = self.pending_camera_key.take().expect("terminal camera key retained");
            let capture = capture.take().expect("terminal camera capture retained");
            self.trajectory.push(CameraPosePreview { camera_id: key, rotation_wxyz: camera.rotation_wxyz, translation: camera.translation, capture: Some(capture) });
            self.camera_cursor = next;
            Ok((true, progress))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_since(before).expect("terminal camera original work") }
    }

    fn queue_content(&mut self, content: ContentLeaves, mime: Option<String>, width: u32, height: u32) -> (String, u64) {
        let (leaves, bytes) = (content.leaves.len() as u64, content.bytes as u64);
        let (content_id, count, ops) = content.into_ops(mime, width, height);
        self.pending.push_back(ProductYield::Step(ReconstructionRunReason::ContentPrepared.code(), vec![leaves, bytes]));
        self.pending.extend(ops.into_iter().map(ProductYield::Op));
        (content_id, count)
    }

    fn queue_colours(&mut self, asset_id: &str, colours: Vec<u8>) {
        if colours.is_empty() {
            return;
        }
        let mut content = ContentLeaves::new(RemodelingContentKind::Image);
        for leaf in colours.chunks(REMODELING_DURABLE_CHUNK_RAW_BYTES) {
            content.push(leaf.to_vec());
        }
        let content_id = self.queue_content(content, Some(SPARSE_COLOURS_MIME.into()), 0, 0).0;
        self.assets.push(ReconstructionAssetCommit { id: asset_id.into(), content_id: Some(content_id) });
    }

    pub fn advance(&mut self, engine: &mut ReconstructionEngine) -> ProductYield {
        if let Some(pending) = self.pending.pop_front() {
            return pending;
        }
        match self.phase {
            ProductPhase::Sparse => {
                if let Some(camera) = self.pending_camera { return ProductYield::Camera(camera); }
                let camera_count = engine.reconstruction_extent().0;
                if self.camera_cursor < camera_count {
                    let Some((frame, pose)) = engine.reconstruction_camera(self.camera_cursor) else { return ProductYield::Failed(ReconstructionRunReason::PipelineFailed.code()) };
                    let Some(source) = engine.frames.get(frame) else { return ProductYield::Failed(ReconstructionRunReason::PipelineFailed.code()) };
                    let entity = FrameCapture::entity(source.capture.stream, source.index);
                    let Some(source_row) = source.capture.source_row else { return ProductYield::Failed(ReconstructionRunReason::PipelineFailed.code()) };
                    let (rotation_wxyz, translation) = camera_pose_components(&pose);
                    return ProductYield::Camera(TerminalCamera { entity, source_row, rotation_wxyz, translation });
                }
                let chunk = engine.terminal_sparse_chunk(self.camera_cursor, self.point_cursor, 0, TERMINAL_POINT_WORK);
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
                    self.kept_points = kept_points;
                    if kept_points > 0 { self.quality = Some(Box::new(QualityPreparation::new(kept_points))); }
                    if kept_points < self.points_total {
                        self.pending.push_back(ProductYield::Step(ReconstructionRunReason::SparseCapped.code(), vec![kept_points as u64, self.points_total as u64]));
                    }
                    let content = std::mem::replace(&mut self.sparse_leaves, ContentLeaves::new(RemodelingContentKind::Sparse));
                    if !content.leaves.is_empty() {
                        let (content_id, count) = self.queue_content(content, None, 0, 0);
                        self.sparse = Some(SparseCloud { points: Float32Buffer::Content { content_id: content_id.clone(), chunk_count: count }, colors: None });
                        let colours = std::mem::take(&mut self.sparse_colours);
                        self.queue_colours(SPARSE_COLOURS_ASSET_ID, colours);
                    }
                }
                ProductYield::Working
            }
            ProductPhase::Dense => {
                let points = engine.dense_positions();
                let colours = engine.dense_colours();
                let dense = self.dense.get_or_insert_with(|| Box::new(DenseEncoding { at: 0, stride: points.len().div_ceil(RemodelingContentKind::Sparse.max_bytes() / 12).max(1), content: ContentLeaves::new(RemodelingContentKind::Sparse), colours: Vec::new() }));
                for _ in 0..CONTENT_LEAVES_PER_TURN {
                    let leaf: Vec<u8> = points.iter().skip(dense.at).step_by(dense.stride).take(MESH_LEAF_VALUE_BYTES / 12).flat_map(|point| point.iter().flat_map(|value| (*value as f32).to_le_bytes())).collect();
                    if leaf.is_empty() {
                        break;
                    }
                    dense.colours.extend(colours.iter().skip(dense.at).step_by(dense.stride).take(leaf.len() / 12).flatten());
                    dense.at += leaf.len() / 12 * dense.stride;
                    dense.content.push(leaf);
                }
                if dense.at >= points.len() {
                    let total = points.len() as u64;
                    let DenseEncoding { content, colours, .. } = *self.dense.take().expect("dense encoding in progress");
                    if !content.leaves.is_empty() {
                        let kept = content.bytes as u64 / 12;
                        if kept < total {
                            self.pending.push_back(ProductYield::Step(ReconstructionRunReason::DenseTraceCapped.code(), vec![kept, total]));
                        }
                        let (content_id, chunk_count) = self.queue_content(content, None, 0, 0);
                        self.pending.push_back(ProductYield::Op(replace_dense(Some(DenseCloud { positions: Float32Buffer::Content { content_id, chunk_count }, colors: None, confidence: None, classification: None }))));
                        self.queue_colours(DENSE_COLOURS_ASSET_ID, colours);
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
                if let Some(quality) = self.quality.as_mut() {
                    for (point, squared_error) in chunk.point_residuals { quality.observe(point, squared_error); }
                }
                if chunk.complete {
                    self.phase = ProductPhase::QualityWarnings;
                }
                ProductYield::Working
            }
            ProductPhase::QualityWarnings => {
                if let Some((entity, row)) = self.warning_pending { return ProductYield::Warning(entity, row); }
                if !self.warnings_scanned { return ProductYield::WarningScan; }
                    self.watertight = engine.terminal_watertight_report().as_ref().map(watertight_snapshot);
                    let accepted = engine.accepted_frame_count();
                    let mut warnings = vec![FRAMES_RECORDED.to_string()];
                    warnings.append(&mut self.frame_notes);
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
                    let kept_points = self.kept_points;
                    let invalid_point = engine.terminal_quality_invalid_point();
                    let publish = self.quality.as_mut().is_some_and(|quality| quality.finish(kept_points, invalid_point));
                    if publish {
                        self.phase = ProductPhase::QualityEncode;
                    } else {
                        self.assets.push(ReconstructionAssetCommit { id: POINT_QUALITY_ASSET_ID.into(), content_id: None });
                        self.phase = ProductPhase::Mesh;
                    }
                ProductYield::Working
            }
            ProductPhase::QualityEncode => {
                let quality = self.quality.as_mut().expect("quality preparation");
                for _ in 0..CONTENT_LEAVES_PER_TURN {
                    let (encoder, rows) = (quality.encoder.as_mut().expect("quality encoder"), &quality.rows);
                    if encoder.is_complete() { break; }
                    let page = encoder.advance(REMODELING_DURABLE_CHUNK_RAW_BYTES, |index| rows[index / TERMINAL_POINT_WORK][index % TERMINAL_POINT_WORK]);
                    if page.len() > RemodelingContentKind::Image.max_bytes().saturating_sub(quality.content.bytes) { quality.valid = false; break; }
                    if !page.is_empty() { quality.content.push(page); }
                }
                if !quality.valid {
                    self.assets.push(ReconstructionAssetCommit { id: POINT_QUALITY_ASSET_ID.into(), content_id: None });
                    self.phase = ProductPhase::Mesh;
                } else if quality.encoder.as_ref().is_some_and(PointQualityEncoding::is_complete) {
                    quality.content_id = Some(quality.content.digest.content_id(RemodelingContentKind::Image));
                    let leaves = std::mem::take(&mut quality.content.leaves);
                    self.pending.push_back(ProductYield::Step(ReconstructionRunReason::ContentPrepared.code(), vec![leaves.len() as u64, quality.content.bytes as u64]));
                    quality.outgoing = leaves.into();
                    self.phase = ProductPhase::QualityPublish;
                }
                ProductYield::Working
            }
            ProductPhase::QualityPublish => {
                let quality = self.quality.as_mut().expect("quality preparation");
                let mut chunks = Vec::new();
                for _ in 0..CONTENT_LEAVES_PER_OP {
                    let Some(leaf) = quality.outgoing.pop_front() else { break };
                    chunks.push(ByteBuffer(leaf));
                }
                if chunks.is_empty() {
                    self.assets.push(ReconstructionAssetCommit { id: POINT_QUALITY_ASSET_ID.into(), content_id: quality.content_id.take() });
                    self.phase = ProductPhase::Mesh;
                    ProductYield::Working
                } else {
                    let first = quality.first;
                    quality.first += chunks.len() as u64;
                    ProductYield::Op(append_content::append_content(AppendContent { content_id: quality.content_id.as_ref().expect("quality content id").clone(), kind: RemodelingContentKind::Image, mime: Some(INSPECTION_MIME.into()), width: 0, height: 0, first, chunks }))
                }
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
                        self.pending.push_back(ProductYield::Failed(ReconstructionRunReason::MeshNotStored.code()));
                        ProductYield::Step(ReconstructionRunReason::MeshOutsideEnvelope.code(), vec![vertices, triangles])
                    }
                }
            }
            ProductPhase::Encode => {
                let Some(encoding) = self.encoding.as_mut() else { return ProductYield::Failed(ReconstructionRunReason::MeshNotStored.code()) };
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
                        None => return ProductYield::Failed(ReconstructionRunReason::MeshNotStored.code()),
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
                let Some((encoder, content, _)) = self.raster.as_mut() else { return ProductYield::Failed(ReconstructionRunReason::RasterFailed.code()) };
                match encoder.advance(RASTER_CELL_WORK) {
                    RasterPngProgress::Working => ProductYield::Working,
                    RasterPngProgress::Chunk(bytes) => {
                        content.push(bytes);
                        ProductYield::Working
                    }
                    RasterPngProgress::Failed => ProductYield::Failed(ReconstructionRunReason::RasterFailed.code()),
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
pub enum OutboxPhase {
    Idle,
    Building,
    Delivered,
    Retiring,
}

/// 📤️ One original payload source and the publication that lends it; the source never moves while the loan lives.
#[derive(Default)]
pub struct Outbox {
    publication: RetainedJobPublication,
    source: Vec<u8>,
    kind: Option<JobPublicationKind>,
    retiring: bool,
}

impl Outbox {
    pub fn kind(&self) -> Option<JobPublicationKind> { self.kind }

    pub fn begin(&mut self, kind: JobPublicationKind, source: Vec<u8>) {
        self.source = source;
        self.kind = Some(kind);
    }

    pub fn phase(&self, cx: &StepContext<'_>) -> Result<OutboxPhase, ValueError> {
        let Some(kind) = self.kind else { return Ok(OutboxPhase::Idle) };
        if self.retiring {
            return Ok(OutboxPhase::Retiring);
        }
        let demand = self.publication.advance_demands(kind, &self.source, cx)?;
        let delivered = self.publication.published().is_some() && demand.copy_bytes == 0 && demand.capacity_bytes == 0 && demand.release_bytes == 0 && demand.depth == 0;
        Ok(if delivered { OutboxPhase::Delivered } else { OutboxPhase::Building })
    }

    pub fn advance<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        let kind = self.kind.expect("a building outbox owns its publication kind");
        self.publication.advance_from_source(kind, &self.source, cx)
    }

    pub fn retire_step(&mut self, cx: &mut StepContext<'_>) -> Result<(), ValueError> {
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

    pub fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        self.publication.borrow_outcome(descriptor)
    }

    pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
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

    pub fn retirement_demands(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.publication.retirement_demands()
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.kind.is_none() && self.publication.terminal_is_empty()
    }
}

pub fn borrow_remodel_outcome<'a>(outbox: &'a Outbox, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
    match descriptor.kind() {
        JobOutcomeKind::Yield => descriptor.yielded(),
        JobOutcomeKind::Cancelled => descriptor.cancelled(),
        JobOutcomeKind::Complete => descriptor.complete(None, None),
        JobOutcomeKind::PreviewReady | JobOutcomeKind::CheckpointReady { .. } | JobOutcomeKind::Fault => outbox.borrow_outcome(descriptor),
    }
}

pub fn close_outbox_turn(outbox: &mut Outbox, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneStep>, ValueError> {
    if outbox.terminal_is_empty() {
        return Ok(None);
    }
    outbox.close_step(effect).map(Some)
}

pub fn settled(effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, result: Result<RetainedCloneStep, ValueError>, charge: bool) -> semio_framework_value::RetainedWorkPoll<RetainedCloneStep, semio_framework_value::OriginalRetirementFailure> {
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


#[cfg(test)]
mod point_quality_tests {
    use super::*;

    #[test]
    fn streamed_quality_matches_independent_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/🎯️quality.json")).unwrap();
        let kept = fixture["kept"].as_u64().unwrap() as usize;
        let mut quality = QualityPreparation::new(kept);
        for row in fixture["observations"].as_array().unwrap() { quality.observe(row[0].as_u64().unwrap() as usize, Some(row[1].as_f64().unwrap())); }
        assert!(quality.finish(kept, None));
        let mut output = Vec::new();
        let (encoder, rows) = (quality.encoder.as_mut().unwrap(), &quality.rows);
        while !encoder.is_complete() { output.extend(encoder.advance(7, |i| rows[i / TERMINAL_POINT_WORK][i % TERMINAL_POINT_WORK])); }
        assert_eq!(output, fixture["canonical"].as_str().unwrap().as_bytes());
    }

    #[test]
    fn missing_invalid_and_overflow_never_prepare_an_asset() {
        let mut missing = QualityPreparation::new(2);
        missing.observe(0, Some(1.0));
        assert!(!missing.finish(2, None));
        let mut invalid = QualityPreparation::new(1);
        invalid.observe(0, Some(1.0));
        assert!(!invalid.finish(1, Some(0)));
        let mut bad = QualityPreparation::new(1);
        bad.observe(0, None);
        assert!(!bad.finish(1, None));
        let mut overflow = QualityPreparation::new(1);
        for _ in 0..=u16::MAX { overflow.observe(0, Some(0.0)); }
        assert!(!overflow.finish(1, None));
    }
}
