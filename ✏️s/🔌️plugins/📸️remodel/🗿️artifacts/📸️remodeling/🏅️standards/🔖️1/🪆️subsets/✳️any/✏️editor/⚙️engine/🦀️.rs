//! ⚙️ Remodeling app engine — the `RemodelingPlayApp`'s own compute: bridges between the document's
//! `RemodelingSnapshot` param/result types and the ten sibling photogrammetry topic modules
//! (`images`/`video`/`camera`/`feature`/`sfm`/`dense`/`mesh`/`motion`/`geo`/`reconstruction`), none of
//! which reference `RemodelingSnapshot` themselves (pure numeric/geometry algorithms).
//!
//! 🧭️ Relocated from the artifact's `⚙️engine/` (26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES,
//! #2553): an artifact is a schema plus IO, never an engine — behaviour belongs to the app that edits
//! it. Every function here takes or returns one of the ten topic modules' own types, which is exactly
//! why it cannot live in `🧬️schema/` (artifacts must never depend on apps) and instead lives beside the
//! topic modules it bridges.

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_feature::editor::remodeling::engine::feature as remodeling_feature;
use semio_s_artifact_remodel_remodeling_geo::editor::remodeling::engine::geo as remodeling_geo;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction as remodeling_engine;
#[cfg(test)]
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CalibrationState;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraPosePreview;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::DenseResolution;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FeatureDetector;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MatcherKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::QcReportSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{QC_WARNING_GCP_CHECKPOINT_RMSE_MISSING, QC_WARNING_MESH_NOT_WATERTIGHT};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ReconstructionParams;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RobustLossKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::VideoCodec as DocumentVideoCodec;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::WatertightReportSnapshot;

//#region 🔖️EngineMapping
/// 📷️ Selects the calibration bound to a stream, for the stored frame's raster and in the engine's pixel-centre coordinates.
pub fn stream_intrinsics(calibration: &CalibrationState, camera_id: Option<&str>) -> Option<remodeling_camera::Intrinsics> {
    let camera_id = camera_id?;
    let camera = calibration.cameras.iter().find(|camera| camera.id == camera_id)?;
    let [fx, fy, cx, cy, skew] = [camera.fx, camera.fy, camera.cx, camera.cy, camera.skew];
    if fx <= 0.0 || fy <= 0.0 || ![fx, fy, cx, cy, skew].iter().all(|value| value.is_finite()) {
        return None;
    }
    use remodeling_camera::Distortion;
    let distortion = match camera.model.as_str() {
        "pinhole" => Distortion::None,
        "brownConrady" => {
            let [k1, k2, k3, p1, p2] = camera.distortion.map(f64::from);
            if ![k1, k2, k3, p1, p2].iter().all(|value| value.is_finite()) {
                return None;
            }
            Distortion::BrownConrady { k1, k2, k3, p1, p2 }
        }
        "fisheye" => {
            let [k1, k2, k3, k4, _] = camera.distortion.map(f64::from);
            if ![k1, k2, k3, k4].iter().all(|value| value.is_finite()) {
                return None;
            }
            Distortion::FisheyeEquidistant { k1, k2, k3, k4 }
        }
        _ => return None,
    };
    Some(remodeling_camera::Intrinsics { fx, fy, cx, cy, skew, distortion }.in_pixel_centres())
}

/// ⚙️ Maps the document's reconstruction settings into the numeric pipeline. The sampling stride and the frame limit are spent when a video is imported, so every stored frame is offered to the pipeline.
pub fn build_engine_params(params: &ReconstructionParams) -> remodeling_engine::EngineParams {
    let mut engine_params = remodeling_engine::EngineParams::default();
    engine_params.ingest.stride = 1;
    engine_params.ingest.max_frames = 0;
    engine_params.ingest.min_sharpness = params.ingest.min_sharpness;
    let detector = match params.feature.detector {
        FeatureDetector::Akaze => remodeling_feature::BoundedDetector::AKAZE,
        FeatureDetector::Harris => remodeling_feature::BoundedDetector::HARRIS,
        FeatureDetector::Orb => remodeling_feature::BoundedDetector::ORB,
    };
    engine_params.detector = remodeling_feature::BoundedDetector { octaves: Some(params.feature.octaves.clamp(1, 8) as u8), edge_threshold: Some(params.feature.edge_threshold), ..detector };
    engine_params.target_feature_count = params.feature.target_count as usize;
    engine_params.match_ratio = params.matching.ratio_test;
    engine_params.match_mutual = params.matching.cross_check;
    engine_params.sequential_window = params.matching.sequential_window.max(1) as usize;
    let settings = build_stage_settings(params);
    engine_params.max_pairs_per_frame = settings.max_pairs_per_frame;
    engine_params.loop_closure = settings.loop_closure;
    engine_params.sfm.ransac_threshold_px = f64::from(params.sfm.ransac_threshold_px);
    engine_params.sfm.min_track_length = params.sfm.min_track_length as usize;
    engine_params.sfm.ba_max_iterations = params.sfm.ba_max_iterations as usize;
    engine_params.sfm.robust_loss = match params.sfm.robust_loss {
        RobustLossKind::L2 => semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::RobustLoss::Trivial,
        RobustLossKind::Huber => semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::RobustLoss::Huber(f64::from(params.sfm.huber_delta_px)),
        RobustLossKind::Cauchy => semio_s_artifact_remodel_remodeling_optimize::standards::v1::subsets::any::schema::optimize_internals::RobustLoss::Cauchy(f64::from(params.sfm.huber_delta_px)),
    };
    engine_params.dense.window_radius = params.dense.window_radius_px as i32;
    engine_params.dense.iterations = match params.dense.resolution {
        DenseResolution::Low => 2,
        DenseResolution::Medium => 4,
        DenseResolution::High => 8,
    };
    engine_params.dense_source_views = params.dense.min_view_consistency.max(1) as usize;
    engine_params.dense_max_points = params.dense.max_points.max(1) as usize;
    engine_params.dense.confidence_floor = Some(params.dense.confidence_threshold);
    engine_params.tsdf_voxel_size = f64::from(params.mesh.tsdf_voxel_size_mm) / 1000.0;
    engine_params.tsdf_truncation = f64::from(params.mesh.tsdf_truncation_mm) / 1000.0;
    engine_params.mesh.target_triangles = if params.mesh.decimate_target_triangles == 0 { usize::MAX } else { params.mesh.decimate_target_triangles as usize };
    engine_params.mesh.taubin_iterations = params.mesh.smoothing_iterations as usize;
    engine_params.mesh.atlas_size = params.mesh.texture_size;
    engine_params.mesh.guarantee_watertight = params.mesh.guarantee_watertight;
    engine_params.mesh.hole_fill_max_boundary_verts = params.mesh.hole_fill_max_boundary_verts as usize;
    engine_params.mesh.self_intersection_check = params.mesh.self_intersection_check;
    engine_params.texture_enabled = params.mesh.texture_enabled;
    engine_params.motion = params.motion.enabled.then(|| remodeling_engine::MotionConfig {
        max_tracks: params.motion.max_tracks as usize,
        window_px: params.motion.track_window_px,
        min_quality: params.motion.min_track_quality,
        min_length: params.motion.min_track_length_frames as usize,
        static_threshold_px: f64::from(params.sfm.ransac_threshold_px),
    });
    engine_params.geo_enabled = params.geo.enabled;
    engine_params.geo_cell_size = f64::from(params.geo.dsm_cell_m);
    engine_params
}

/// 🧾️ The document settings the engine stages have no field for yet; each stage owner reads them from here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StageSettings {
    /// 🌳️ Descriptor search of the matching stage.
    pub matcher: MatcherKind,
    /// 🔁️ Whether frames far apart in the sequence are matched too.
    pub loop_closure: bool,
    /// 👥️ Most partner frames one frame is matched against.
    pub max_pairs_per_frame: usize,
    /// 🎲️ Most random samples per robust pose or geometry estimate.
    pub ransac_iterations: usize,
    /// ☁️ Most points the fused dense cloud keeps.
    pub dense_max_points: usize,
    /// ⛰️ Reach in metres of the terrain model's hole filling.
    pub dtm_filter_radius_m: f64,
    /// 📏️ Ground distance in metres one orthomosaic pixel covers.
    pub ortho_gsd_m: f64,
    /// 🖼️ Longest orthomosaic edge in pixels.
    pub ortho_max_px: u32,
    /// 🌍️ Latitude, longitude (degrees) and height (metres) of the model origin, when georeferencing has both angles.
    pub geo_origin: Option<[f64; 3]>,
}

/// 🧾️ Reads the [`StageSettings`] of a document.
pub fn build_stage_settings(params: &ReconstructionParams) -> StageSettings {
    StageSettings {
        matcher: params.matching.matcher,
        loop_closure: params.matching.loop_closure,
        max_pairs_per_frame: params.matching.max_pairs_per_frame.max(1) as usize,
        ransac_iterations: params.sfm.ransac_iterations.max(1) as usize,
        dense_max_points: params.dense.max_points.max(1) as usize,
        dtm_filter_radius_m: f64::from(params.geo.dtm_filter_radius_m),
        ortho_gsd_m: f64::from(params.geo.gsd_m),
        ortho_max_px: params.geo.ortho_max_px,
        geo_origin: params.geo.origin_lat.zip(params.geo.origin_lon).map(|(lat, lon)| [lat, lon, params.geo.origin_alt.unwrap_or(0.0)]),
    }
}

/// 📍️ World-space camera center: `inverse().t` of the world→camera `Se3` (i.e. `-R⁻¹·t`).
fn camera_world_position(pose: &remodeling_camera::CameraPose) -> [f32; 3] {
    let center = pose.0.inverse().t;
    [center[0] as f32, center[1] as f32, center[2] as f32]
}

/// 🔭️ A `CameraPosePreview` snapshot keyed by its source capture.
pub fn camera_pose_preview(index: u64, pose: &remodeling_camera::CameraPose) -> CameraPosePreview {
    let translation = camera_world_position(pose);
    let quat = pose.0.inverse().r.to_quat();
    CameraPosePreview { camera_id: format!("cam-{index}"), rotation_wxyz: [quat.w as f32, quat.x as f32, quat.y as f32, quat.z as f32], translation }
}

pub fn watertight_snapshot(report: &semio_s_artifact_remodel_remodeling_mesh_repair::editor::remodeling::engine::mesh::repair::WatertightReport) -> WatertightReportSnapshot {
    WatertightReportSnapshot {
        vertex_count: report.vertex_count as u32,
        triangle_count: report.triangle_count as u32,
        boundary_edge_count: report.boundary_edge_count as u32,
        boundary_loop_count: report.boundary_loop_count as u32,
        non_manifold_edge_count: report.non_manifold_edge_count as u32,
        non_manifold_vertex_count: report.non_manifold_vertex_count as u32,
        connected_components: report.connected_components as u32,
        consistently_oriented: report.consistently_oriented,
        euler_characteristic: report.euler_characteristic,
        genus: report.genus,
        signed_volume: report.signed_volume,
        self_intersection_pairs: report.self_intersection_pairs.map(|value| value as u32),
        closed_fallback_used: report.closed_fallback_used,
        is_closed: report.is_closed,
        is_two_manifold: report.is_two_manifold,
        is_watertight: report.is_watertight,
        filled_area_share: (report.filled_area_share > 0.0).then_some(report.filled_area_share),
    }
}

/// ✅️ Maps `remodeling_geo::QualityReport` (plus counts only the plugin can compute — accepted vs.
/// registered frames, whether any GCPs exist) onto the document's `QcReportSnapshot`.
/// `dense_coverage_ratio` stays `0.0`: the engine doesn't compute a density/overlap raster today —
/// a documented gap.
pub fn build_qc_snapshot(quality: &remodeling_geo::QualityReport, registered_count: usize, accepted_count: usize, gcp_count: usize) -> QcReportSnapshot {
    let mut warnings = Vec::new();
    if let Some(watertight) = &quality.watertight {
        if !watertight.is_watertight {
            warnings.push(QC_WARNING_MESH_NOT_WATERTIGHT.to_string());
        }
    }
    if gcp_count > 0 && quality.gcp_checkpoint_rmse.is_none() {
        warnings.push(QC_WARNING_GCP_CHECKPOINT_RMSE_MISSING.to_string());
    }
    QcReportSnapshot {
        reprojection_rms_px: quality.reprojection_rms_px,
        gcp_checkpoint_rmse: quality.gcp_checkpoint_rmse,
        watertight: quality.watertight.as_ref().map(watertight_snapshot),
        mean_track_length: quality.track_stats.mean_track_length as f32,
        registered_frame_ratio: if accepted_count == 0 { 0.0 } else { registered_count as f32 / accepted_count as f32 },
        dense_coverage_ratio: 0.0,
        warnings,
    }
}

/// 🗺️ Normalizes a `remodeling_geo::Raster`'s valid cells to a 16-bit grayscale PNG `ImageAsset` (invalid
/// cells encode as `0`) — `remodeling_image::encode_png_gray16` is the shared 16-bit writer every other
/// raster-shaped asset in this codebase uses.
#[cfg(test)]
pub fn raster_to_png_asset(raster: &remodeling_geo::Raster) -> ImageAsset {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for (index, &value) in raster.values.iter().enumerate() {
        if raster.valid.get(index).copied().unwrap_or(false) {
            min = min.min(value);
            max = max.max(value);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        min = 0.0;
        max = 0.0;
    }
    let span = (max - min).max(1e-6);
    let data: Vec<u16> = raster.values.iter().enumerate().map(|(index, &value)| if raster.valid.get(index).copied().unwrap_or(false) { (((value - min) / span) * 65535.0).round().clamp(0.0, 65535.0) as u16 } else { 0 }).collect();
    let bytes = remodeling_image::encode_png_gray16(&data, raster.width, raster.height).unwrap_or_default();
    ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(bytes), width: raster.width, height: raster.height }
}

//#region 🔖️BoundedRasterPng
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum RasterPngPhase {
    MinMax,
    Header,
    Rows,
    Footer,
    Done,
}

/// ⏱️ One fixed-work raster encoder outcome.
pub enum RasterPngProgress {
    Working,
    Chunk(Vec<u8>),
    Complete,
    Failed,
}

const RASTER_PNG_DURABLE_CHUNK_BYTES: usize = 4_096;

/// 🗜️ Resumable 16-bit grayscale PNG writer using stored DEFLATE blocks. Each call scans at most
/// `cell_budget` cells or emits at most the corresponding fixed row window; no full raster-sized
/// normalization or compression buffer is ever allocated.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPngPreparation {
    raster: remodeling_geo::Raster,
    phase: RasterPngPhase,
    cursor: usize,
    row: u32,
    min: f32,
    max: f32,
    adler_a: u32,
    adler_b: u32,
    digest: [u64; 4],
    digest_len: u64,
    chunk_count: u64,
}

impl RasterPngPreparation {
    pub fn new(raster: remodeling_geo::Raster) -> Self {
        Self {
            raster,
            phase: RasterPngPhase::MinMax,
            cursor: 0,
            row: 0,
            min: f32::INFINITY,
            max: f32::NEG_INFINITY,
            adler_a: 1,
            adler_b: 0,
            digest: [0x6c62272e07bb0142, 0x62b821756295c58d, 0x9e3779b185ebca87, 0xc2b2ae3d27d4eb4f],
            digest_len: 0,
            chunk_count: 0,
        }
    }

    pub fn width(&self) -> u32 {
        self.raster.width
    }

    pub fn height(&self) -> u32 {
        self.raster.height
    }

    pub fn chunk_count(&self) -> u64 {
        self.chunk_count
    }

    pub fn content_id(&self) -> String {
        format!("remodeling-asset-{:016x}{:016x}{:016x}{:016x}-{:016x}", self.digest[0], self.digest[1], self.digest[2], self.digest[3], self.digest_len)
    }

    pub fn advance(&mut self, cell_budget: usize) -> RasterPngProgress {
        let Some(cell_count) = usize::try_from(self.raster.width).ok().and_then(|width| usize::try_from(self.raster.height).ok().and_then(|height| width.checked_mul(height))) else { return RasterPngProgress::Failed };
        let maximum_width = (RASTER_PNG_DURABLE_CHUNK_BYTES - 18) / 2;
        if self.raster.width == 0 || self.raster.height == 0 || self.raster.width as usize > maximum_width || cell_count != self.raster.values.len() {
            return RasterPngProgress::Failed;
        }
        match self.phase {
            RasterPngPhase::MinMax => {
                let Some(end) = self.cursor.checked_add(cell_budget.max(1)).map(|end| end.min(self.raster.values.len())) else { return RasterPngProgress::Failed };
                for index in self.cursor..end {
                    if self.raster.valid.get(index).copied().unwrap_or(false) {
                        self.min = self.min.min(self.raster.values[index]);
                        self.max = self.max.max(self.raster.values[index]);
                    }
                }
                self.cursor = end;
                if end == self.raster.values.len() {
                    if !self.min.is_finite() || !self.max.is_finite() {
                        self.min = 0.0;
                        self.max = 0.0;
                    }
                    self.phase = RasterPngPhase::Header;
                }
                RasterPngProgress::Working
            }
            RasterPngPhase::Header => {
                let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
                let mut ihdr = Vec::with_capacity(13);
                ihdr.extend_from_slice(&self.raster.width.to_be_bytes());
                ihdr.extend_from_slice(&self.raster.height.to_be_bytes());
                ihdr.extend_from_slice(&[16, 0, 0, 0, 0]);
                if append_png_chunk(&mut bytes, b"IHDR", &ihdr).and_then(|()| append_png_chunk(&mut bytes, b"IDAT", &[0x78, 0x01])).is_err() {
                    return RasterPngProgress::Failed;
                }
                self.phase = RasterPngPhase::Rows;
                self.record_chunk(bytes)
            }
            RasterPngPhase::Rows => {
                if self.row >= self.raster.height {
                    self.phase = RasterPngPhase::Footer;
                    return RasterPngProgress::Working;
                }
                let row_bytes = usize::try_from(self.raster.width).expect("raster width fits usize").checked_mul(2).and_then(|bytes| bytes.checked_add(1)).expect("bounded raster row bytes");
                let stored_row_bytes = row_bytes.checked_add(5).expect("bounded stored DEFLATE row bytes");
                let durable_payload_bytes = RASTER_PNG_DURABLE_CHUNK_BYTES.checked_sub(12).expect("PNG chunk framing fits durable chunk");
                assert!(stored_row_bytes <= durable_payload_bytes, "admitted raster width must fit one durable PNG row");
                let row_budget_by_cells = (cell_budget.max(1) / row_bytes).max(1);
                let row_budget_by_chunk = (durable_payload_bytes / stored_row_bytes).max(1);
                let row_budget = row_budget_by_cells.min(row_budget_by_chunk);
                let Some(end_row) = self.row.checked_add(u32::try_from(row_budget).expect("bounded raster row budget")).map(|row| row.min(self.raster.height)) else { return RasterPngProgress::Failed };
                let Some(deflate_capacity) = row_bytes.checked_add(5).and_then(|bytes| bytes.checked_mul(usize::try_from(end_row - self.row).ok()?)) else { return RasterPngProgress::Failed };
                let mut deflate = Vec::with_capacity(deflate_capacity);
                while self.row < end_row {
                    let mut raw = Vec::with_capacity(row_bytes);
                    raw.push(0);
                    let Some(width) = usize::try_from(self.raster.width).ok() else { return RasterPngProgress::Failed };
                    let Some(start) = usize::try_from(self.row).ok().and_then(|row| row.checked_mul(width)) else { return RasterPngProgress::Failed };
                    let Some(row_end) = start.checked_add(width) else { return RasterPngProgress::Failed };
                    let span = (self.max - self.min).max(1e-6);
                    for index in start..row_end {
                        let sample = if self.raster.valid.get(index).copied().unwrap_or(false) { (((self.raster.values[index] - self.min) / span) * 65_535.0).round().clamp(0.0, 65_535.0) as u16 } else { 0 };
                        raw.extend_from_slice(&sample.to_be_bytes());
                    }
                    update_adler(&mut self.adler_a, &mut self.adler_b, &raw);
                    if append_stored_deflate_block(&mut deflate, false, &raw).is_err() {
                        return RasterPngProgress::Failed;
                    }
                    let Some(row) = self.row.checked_add(1) else { return RasterPngProgress::Failed };
                    self.row = row;
                }
                let mut bytes = Vec::new();
                if append_png_chunk(&mut bytes, b"IDAT", &deflate).is_err() {
                    return RasterPngProgress::Failed;
                }
                self.record_chunk(bytes)
            }
            RasterPngPhase::Footer => {
                let mut deflate = Vec::new();
                if append_stored_deflate_block(&mut deflate, true, &[]).is_err() {
                    return RasterPngProgress::Failed;
                }
                deflate.extend_from_slice(&((self.adler_b << 16) | self.adler_a).to_be_bytes());
                let mut bytes = Vec::new();
                if append_png_chunk(&mut bytes, b"IDAT", &deflate).and_then(|()| append_png_chunk(&mut bytes, b"IEND", &[])).is_err() {
                    return RasterPngProgress::Failed;
                }
                self.phase = RasterPngPhase::Done;
                self.record_chunk(bytes)
            }
            RasterPngPhase::Done => RasterPngProgress::Complete,
        }
    }

    fn record_chunk(&mut self, bytes: Vec<u8>) -> RasterPngProgress {
        for byte in &bytes {
            let Some(digest_len) = self.digest_len.checked_add(1) else { return RasterPngProgress::Failed };
            self.digest_len = digest_len;
            self.digest[0] = (self.digest[0] ^ u64::from(*byte)).wrapping_mul(0x00000100000001b3);
            self.digest[1] = (self.digest[1] ^ self.digest[0].rotate_left(17) ^ self.digest_len).wrapping_mul(0x9e3779b185ebca87);
            self.digest[2] = (self.digest[2] ^ self.digest[1].rotate_left(29) ^ u64::from(*byte)).wrapping_mul(0xc2b2ae3d27d4eb4f);
            self.digest[3] = (self.digest[3] ^ self.digest[2].rotate_left(41) ^ self.digest_len.rotate_left(7)).wrapping_mul(0x165667b19e3779f9);
        }
        let Some(chunk_count) = self.chunk_count.checked_add(1) else { return RasterPngProgress::Failed };
        self.chunk_count = chunk_count;
        RasterPngProgress::Chunk(bytes)
    }
}

fn update_adler(a: &mut u32, b: &mut u32, bytes: &[u8]) {
    for byte in bytes {
        *a = (*a + u32::from(*byte)) % 65_521;
        *b = (*b + *a) % 65_521;
    }
}

fn append_stored_deflate_block(output: &mut Vec<u8>, final_block: bool, bytes: &[u8]) -> Result<(), ()> {
    output.push(u8::from(final_block));
    let len = u16::try_from(bytes.len()).map_err(|_| ())?;
    output.extend_from_slice(&len.to_le_bytes());
    output.extend_from_slice(&(!len).to_le_bytes());
    output.extend_from_slice(bytes);
    Ok(())
}

fn append_png_chunk(output: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) -> Result<(), ()> {
    output.extend_from_slice(&u32::try_from(data.len()).map_err(|_| ())?.to_be_bytes());
    output.extend_from_slice(kind);
    output.extend_from_slice(data);
    let mut crc_bytes = Vec::with_capacity(4 + data.len());
    crc_bytes.extend_from_slice(kind);
    crc_bytes.extend_from_slice(data);
    output.extend_from_slice(&png_crc32(&crc_bytes).to_be_bytes());
    Ok(())
}

fn png_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}
//#endregion 🔖️BoundedRasterPng

pub fn video_codec_to_artifact(codec: semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec) -> DocumentVideoCodec {
    match codec {
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Avc => DocumentVideoCodec::Avc,
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Hevc => DocumentVideoCodec::Hevc,
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Vp9 => DocumentVideoCodec::Vp9,
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Av1 => DocumentVideoCodec::Av1,
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Mjpeg => DocumentVideoCodec::Mjpeg,
        semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec::Unknown(_) => DocumentVideoCodec::Unknown,
    }
}

/// 🏷️ Owned codec, dimensions, duration and container identity from the admitted probe.
pub fn describe_video_probe(probe: &semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoProbe) -> (semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoCodec, u32, u32, f64, &str) {
    (probe.codec, probe.width, probe.height, probe.duration_ms, &probe.container)
}
//#endregion 🔖️EngineMapping

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
