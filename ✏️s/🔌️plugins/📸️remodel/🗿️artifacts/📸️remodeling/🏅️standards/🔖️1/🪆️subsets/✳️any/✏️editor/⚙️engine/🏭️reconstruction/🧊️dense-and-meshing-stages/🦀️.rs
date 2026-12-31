//! 🧊️ Dense and meshing stages of the reconstruction engine: the finalisation, dense stereo, volume bounds, fusion and meshing steps with their preparations. See [`super`].

use super::*;

// #region 🔖️Pipeline
/// 🧊️ Finest voxel in dense-image pixel footprints: below it the lattice samples depth noise.
const VOXEL_PIXEL_FOOTPRINTS: f64 = 2.0;

/// 🧊️ Truncation band in voxels: a thinner band leaves the observed sheet full of gaps, a wider one
/// thickens it.
const TRUNCATION_VOXELS: (f64, f64) = (3.0, 6.0);

/// 🧠️ Pixel bytes all texture views of one mesh may take together.
const TEXTURE_VIEW_BYTES: usize = 64 * 1024 * 1024;

/// 🔎️ Least integer factor by which `views` frames of `width`×`height` fit [`TEXTURE_VIEW_BYTES`].
pub(super) fn texture_factor(width: u32, height: u32, views: usize) -> u32 {
    let bytes = |factor: u32| (width / factor) as usize * (height / factor) as usize * 4 * views;
    (1..width.min(height).max(1)).find(|&factor| bytes(factor) <= TEXTURE_VIEW_BYTES).unwrap_or(1)
}

/// 🟫️ The mean colour of the `factor`×`factor` block at `column`, `row` of the reduced image.
fn block_average(image: &remodeling_image::ImageRgba8, factor: u32, column: usize, row: usize) -> [u8; 4] {
    let factor = factor as usize;
    let mut sum = [0u32; 4];
    for y in row * factor..(row + 1) * factor {
        let start = (y * image.width as usize + column * factor) * 4;
        for pixel in image.data[start..start + factor * 4].chunks_exact(4) {
            sum.iter_mut().zip(pixel).for_each(|(sum, &value)| *sum += u32::from(value));
        }
    }
    sum.map(|sum| ((sum + (factor * factor) as u32 / 2) / (factor * factor) as u32) as u8)
}

/// 📷️ Intrinsics of the image reduced by block averaging `factor`×`factor` pixels.
pub(super) fn reduced_intrinsics(intrinsics: remodeling_camera::Intrinsics, factor: u32) -> remodeling_camera::Intrinsics {
    let scale = 1.0 / f64::from(factor.max(1));
    remodeling_camera::Intrinsics { fx: intrinsics.fx * scale, fy: intrinsics.fy * scale, cx: (intrinsics.cx + 0.5) * scale - 0.5, cy: (intrinsics.cy + 0.5) * scale - 0.5, skew: intrinsics.skew * scale, distortion: intrinsics.distortion }
}

/// 🎨️ Appends the block mean colour of the reduced pixels `range` of `source`.
fn append_colour_slice(source: &remodeling_image::ImageRgba8, into: &mut Vec<u8>, range: std::ops::Range<usize>, width: usize, factor: u32) {
    for index in range {
        into.extend_from_slice(&block_average(source, factor.max(1), index % width, index / width)[..3]);
    }
}

/// 🎨️ The per-channel median of the image colours under `point` in every view whose depth map agrees it is
/// visible there; without any agreement, in every view that frames it; mid grey without any.
pub(super) fn point_colour_in_views(point: [f64; 3], views: &[(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)], maps: &[remodeling_dense::DepthMap], colours: &[Vec<u8>]) -> [u8; 3] {
    let (mut seen, mut framed) = (Vec::new(), Vec::new());
    for (((pose, intrinsics), map), colour) in views.iter().zip(maps).zip(colours) {
        let local = pose.0.act(point);
        let Some([x, y]) = intrinsics.project(local) else { continue };
        let (column, row) = (x.round(), y.round());
        if column < 0.0 || row < 0.0 || column >= f64::from(map.width) || row >= f64::from(map.height) {
            continue;
        }
        let at = row as usize * map.width as usize + column as usize;
        let Some(&[red, green, blue]) = colour.get(at * 3..at * 3 + 3) else { continue };
        framed.push([red, green, blue]);
        let depth = map.depth.get(at).copied().unwrap_or(0.0);
        if depth > 0.0 && (f64::from(depth) - local[2]).abs() <= f64::from(FUSION_MAX_RELATIVE_DEPTH_DIFF) * local[2] {
            seen.push([red, green, blue]);
        }
    }
    median_color(if seen.is_empty() { &mut framed } else { &mut seen }).unwrap_or([128; 3])
}

/// ✅️ Relative depth agreement two views' pixels need to count as one surface point. PatchMatch at
/// the interactive iteration counts is ~1.5 % noisy in depth, so the batch default of 1 % rejected
/// most good pixels; 3 % is still well inside one meshing voxel at the orbit's viewing distance.
const FUSION_MAX_RELATIVE_DEPTH_DIFF: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum DenseStereoPhase {
    ReferenceLuma,
    SourceLuma,
    PatchMatch,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct DenseStereoPreparation {
    pub(super) phase: DenseStereoPhase,
    reference_frame: usize,
    reference_camera: (remodeling_camera::CameraPose, remodeling_camera::Intrinsics),
    source_frames: Vec<(usize, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)>,
    pub reference_gray: remodeling_image::ImageGray,
    pub source_grays: Vec<(remodeling_image::ImageGray, remodeling_camera::CameraPose, remodeling_camera::Intrinsics)>,
    pub(super) source: usize,
    pub(super) pixel: usize,
    factor: u32,
    /// 🌫️ The run's PatchMatch configuration with this view's own depth range (see
    /// [`sparse_depth_range`]).
    pub(super) dense: remodeling_dense::PatchMatchConfig,
    pub patch_match: Option<remodeling_dense::PatchMatchPreparation>,
    measured: Option<remodeling_dense::DepthMap>,
    row: u32,
}

/// 🧵️ A dense view beside the one computed here: with a helper while `ticket` is set, finished once `map` is set, and
/// otherwise handed back to be computed here.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct DenseView {
    slot: usize,
    ticket: Option<u64>,
    preparation: DenseStereoPreparation,
    map: Option<remodeling_dense::DepthMap>,
}

/// 🧵️ Where the dense stage stands across this engine and its helpers.
#[derive(Default, semio_framework_value::RetireOwned)]
pub(super) struct DenseSchedule {
    next: usize,
    local: usize,
    feed: Option<(usize, DenseStereoPreparation)>,
    views: Vec<DenseView>,
    pub(super) waiting: bool,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct TextureViewPreparation {
    pub(super) pose: remodeling_camera::CameraPose,
    pub(super) intrinsics: remodeling_camera::Intrinsics,
    pub image: remodeling_image::ImageRgba8,
    pub(super) cursor: usize,
}

#[derive(semio_framework_value::RetireOwned)]
pub struct MeshingPreparation {
    dense_cursor: usize,
    reach: ([f64; 3], [f64; 3]),
    pub bounds_min: [f64; 3],
    pub bounds_max: [f64; 3],
    view_cursor: usize,
    pub active_view: Option<TextureViewPreparation>,
    pub views: Vec<semio_s_artifact_remodel_remodeling_mesh_atlas::editor::remodeling::engine::mesh::atlas::TextureView>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub(super) enum FinalizationPhase {
    Snapshot,
    CameraIndex,
    Observations,
    DenseCameras,
    Done,
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct FinalizationPreparation {
    pub(super) phase: FinalizationPhase,
    snapshot: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::ReconstructionSnapshotPreparation>,
    pub(super) camera_cursor: usize,
    pub(super) camera_index: std::collections::BTreeMap<usize, usize>,
    pub(super) point_cursor: usize,
    pub(super) observation_cursor: usize,
    dense_cursor: usize,
}

impl MeshingPreparation {
    /// 🆕️ A walk seeded with the region of interest; dense points widen it by at most a quarter of its longest side,
    /// and those beyond that are not part of it.
    pub(super) fn new(region: Option<([f64; 3], [f64; 3])>) -> Self {
        let (bounds_min, bounds_max) = region.unwrap_or(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]));
        let margin = (0..3).map(|axis| bounds_max[axis] - bounds_min[axis]).fold(0.0, f64::max) * 0.25;
        let reach = if margin > 0.0 { (bounds_min.map(|value| value - margin), bounds_max.map(|value| value + margin)) } else { ([f64::NEG_INFINITY; 3], [f64::INFINITY; 3]) };
        Self { dense_cursor: 0, bounds_min, bounds_max, reach, view_cursor: 0, active_view: None, views: Vec::new() }
    }

    fn include(&mut self, point: [f64; 3]) {
        if (0..3).any(|axis| point[axis] < self.reach.0[axis] || point[axis] > self.reach.1[axis]) {
            return;
        }
        for (axis, coordinate) in point.into_iter().enumerate() {
            self.bounds_min[axis] = self.bounds_min[axis].min(coordinate);
            self.bounds_max[axis] = self.bounds_max[axis].max(coordinate);
        }
    }
}

const PATCH_SAMPLES_PER_STEP: usize = 4_096;

impl ReconstructionEngine {
    /// 📦️ Moves the final sparse snapshot, observation table, and dense-camera index through bounded
    /// item cursors. No camera/point/observation collection is materialized in one continuation.
    pub(super) fn step_finalize_reconstruction(&mut self) -> bool {
        const ITEMS_PER_STEP: usize = 64;
        if self.finalization_preparation.is_none() {
            let snapshot = self.sfm.as_ref().map(semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::IncrementalSfm::begin_reconstruction_snapshot);
            self.finalization_preparation = Some(FinalizationPreparation { phase: FinalizationPhase::Snapshot, snapshot, camera_cursor: 0, camera_index: std::collections::BTreeMap::new(), point_cursor: 0, observation_cursor: 0, dense_cursor: 0 });
        }
        let preparation = self.finalization_preparation.as_mut().expect("finalization preparation");
        match preparation.phase {
            FinalizationPhase::Snapshot => {
                let Some(snapshot) = preparation.snapshot.as_mut() else {
                    preparation.phase = FinalizationPhase::Done;
                    return true;
                };
                let sfm = self.sfm.as_ref().expect("snapshot SfM");
                if sfm.advance_reconstruction_snapshot(snapshot, ITEMS_PER_STEP) {
                    let snapshot = preparation.snapshot.take().expect("completed snapshot");
                    let mut reconstruction = semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::IncrementalSfm::finish_reconstruction_snapshot(snapshot);
                    if self.known_cursor.is_some() {
                        self.metric = true;
                    } else {
                        normalize_reconstruction_frame(&mut reconstruction);
                        if let Err(reason) = self.apply_priors(&mut reconstruction) {
                            self.failure = Some(reason.into());
                            self.stage = EngineStage::Failed;
                            return false;
                        }
                    }
                    self.reconstruction = Some(reconstruction);
                    self.finalization_preparation.as_mut().expect("finalization preparation").phase = FinalizationPhase::CameraIndex;
                    if let Some(recorded) = self.recorded.as_mut() {
                        recorded.push(EngineObservation::FrameNormalized);
                    }
                    return false;
                }
            }
            FinalizationPhase::CameraIndex => {
                let reconstruction = self.reconstruction.as_ref().expect("final reconstruction");
                let end = preparation.camera_cursor.saturating_add(ITEMS_PER_STEP).min(reconstruction.cameras.len());
                for index in preparation.camera_cursor..end {
                    preparation.camera_index.insert(reconstruction.cameras[index].0, index);
                }
                preparation.camera_cursor = end;
                if end == reconstruction.cameras.len() {
                    preparation.phase = FinalizationPhase::Observations;
                }
            }
            FinalizationPhase::Observations => {
                let reconstruction = self.reconstruction.as_ref().expect("final reconstruction");
                let tracks = self.tracks.as_ref().expect("feature tracks");
                let mut remaining = ITEMS_PER_STEP;
                while preparation.point_cursor < reconstruction.point_track_ids.len() && remaining > 0 {
                    let track_id = reconstruction.point_track_ids[preparation.point_cursor];
                    let Some(track) = tracks.tracks.get(track_id) else {
                        preparation.point_cursor += 1;
                        preparation.observation_cursor = 0;
                        continue;
                    };
                    if preparation.observation_cursor >= track.len() {
                        preparation.point_cursor += 1;
                        preparation.observation_cursor = 0;
                        continue;
                    }
                    let (frame, keypoint) = track[preparation.observation_cursor];
                    preparation.observation_cursor += 1;
                    remaining -= 1;
                    let Some(&camera) = preparation.camera_index.get(&frame) else { continue };
                    let Some(keypoints) = self.keypoints_per_frame.get(frame) else { self.quality_invalid_point.get_or_insert(preparation.point_cursor); continue };
                    let Some(keypoint) = keypoints.get(keypoint as usize) else { self.quality_invalid_point.get_or_insert(preparation.point_cursor); continue };
                    self.observations.push((camera, preparation.point_cursor, [f64::from(keypoint.x), f64::from(keypoint.y)]));
                }
                if preparation.point_cursor == reconstruction.point_track_ids.len() {
                    preparation.phase = FinalizationPhase::DenseCameras;
                }
            }
            FinalizationPhase::DenseCameras => {
                let cameras = self.reconstruction.as_ref().map_or(0, |reconstruction| reconstruction.cameras.len());
                if let Some(reconstruction) = &self.reconstruction {
                    let max = if self.params.max_dense_cameras == 0 { DENSE_VIEWS_MAX } else { self.params.max_dense_cameras.min(DENSE_VIEWS_MAX) };
                    let centres: Vec<[f64; 3]> = reconstruction.cameras.iter().map(|(_, pose)| pose.0.inverse().act([0.0; 3])).collect();
                    let axes: Vec<[f64; 3]> = reconstruction.cameras.iter().zip(&centres).map(|((_, pose), centre)| {
                        let ahead = pose.0.inverse().act([0.0, 0.0, 1.0]);
                        std::array::from_fn(|axis| ahead[axis] - centre[axis])
                    }).collect();
                    let mut seen = vec![Vec::new(); cameras];
                    for &(camera, point, _) in &self.observations {
                        seen[camera].push(point);
                    }
                    let mut depths: Vec<f64> = self.observations.iter().step_by(self.observations.len().div_ceil(256).max(1)).map(|&(camera, point, _)| reconstruction.cameras[camera].1 .0.act(reconstruction.points[point])[2]).filter(|depth| *depth > 0.0).collect();
                    depths.sort_by(f64::total_cmp);
                    let depth = depths.get(depths.len() / 2).copied().unwrap_or(0.0);
                    self.dense_camera_indices = dense_view_indices(&centres, &axes, &seen, reconstruction.points.len(), depth, max);
                }
                let views = self.dense_camera_indices.len();
                self.depth_maps = Vec::with_capacity(views);
                self.stage_cursor = 0;
                preparation.phase = FinalizationPhase::Done;
                if views < cameras {
                    self.record(EngineObservation::DenseViewsChosen { views, cameras });
                }
                return true;
            }
            FinalizationPhase::Done => return true,
        }
        preparation.phase == FinalizationPhase::Done
    }

    /// 🌫️ One registered camera's `remodeling_dense::patchmatch_mvs` depth map against its nearest
    /// registered neighbors; returns whether more cameras remain.
    /// 🌫️ One unit of dense stereo. Views are computed here one at a time and, while `helpers` have capacity, further ones
    /// are handed to them; depth maps are kept in view order, so the result does not depend on who computed them.
    pub(super) fn step_dense_stereo(&mut self, helpers: &mut dyn DepthHelpers) -> bool {
        self.dense_schedule.waiting = false;
        let n_dense = self.dense_camera_indices.len();
        if n_dense == 0 || self.stage_cursor >= n_dense {
            return false;
        }
        self.collect_depth_maps(helpers);
        let cursor = self.stage_cursor;
        if let Some(at) = self.dense_schedule.views.iter().position(|view| view.slot == cursor && view.map.is_some()) {
            let view = self.dense_schedule.views.swap_remove(at);
            let mut map = view.map.expect("finished view");
            self.mask_depth_map(&mut map, view.preparation.reference_frame);
            self.keep_depth_map(view.preparation.reference_camera, map);
            return self.stage_cursor < n_dense;
        }
        if self.dense_preparation.is_none() {
            if let Some(at) = self.dense_schedule.views.iter().position(|view| view.ticket.is_none() && view.map.is_none()) {
                let view = self.dense_schedule.views.swap_remove(at);
                self.dense_schedule.local = view.slot;
                self.dense_preparation = Some(view.preparation);
            } else if self.dense_schedule.feed.is_none() && self.dense_schedule.next < n_dense {
                self.dense_schedule.local = self.dense_schedule.next;
                self.dense_preparation = Some(self.prepare_dense_view(self.dense_schedule.next));
                self.dense_schedule.next += 1;
            }
        }
        let busy = self.dense_schedule.views.iter().filter(|view| view.ticket.is_some()).count();
        if self.dense_schedule.feed.is_some() || (busy < helpers.capacity() && self.dense_schedule.next < n_dense) {
            self.step_feeding(helpers);
            return true;
        }
        let Some(mut preparation) = self.dense_preparation.take() else {
            self.dense_schedule.waiting = true;
            return true;
        };
        if preparation.phase != DenseStereoPhase::PatchMatch {
            self.step_dense_luma(self.dense_schedule.local, &mut preparation);
            self.dense_preparation = Some(preparation);
            return true;
        }
        let map = if let Some(measured) = preparation.measured.take() {
            measured
        } else {
            let window_samples = remodeling_dense::window_offsets(self.params.dense.window_radius.clamp(1, 4)).count();
            let patch_sources = self.params.dense_source_views.clamp(1, 8);
            let budget = (PATCH_SAMPLES_PER_STEP / (window_samples * patch_sources)).max(1);
            let patch_match = preparation.patch_match.get_or_insert_with(|| remodeling_dense::PatchMatchPreparation::new(preparation.reference_gray.width, preparation.reference_gray.height));
            if !patch_match.advance(&preparation.reference_gray, &preparation.reference_camera, &preparation.source_grays, &preparation.dense, budget) {
                self.dense_preparation = Some(preparation);
                return true;
            }
            preparation.patch_match.take().expect("completed patch match").finish().expect("finished depth map")
        };
        let slot = self.dense_schedule.local;
        preparation.reference_gray.data = Vec::new();
        preparation.source_grays = Vec::new();
        self.dense_schedule.views.push(DenseView { slot, ticket: None, preparation, map: Some(map) });
        true
    }

    pub(super) fn finished_beyond_cursor(&self) -> usize {
        self.dense_schedule.views.iter().filter(|view| view.map.is_some()).count()
    }

    /// 📥️ Takes the answers the helpers have; a view a helper failed is computed here.
    fn collect_depth_maps(&mut self, helpers: &mut dyn DepthHelpers) {
        for view in &mut self.dense_schedule.views {
            let Some(answer) = view.ticket.and_then(|ticket| helpers.poll(ticket)) else { continue };
            let gray = &view.preparation.reference_gray;
            view.map = remodeling_dense::decode_depth_map(&answer).filter(|map| (map.width, map.height) == (gray.width, gray.height));
            view.ticket = None;
            if view.map.is_some() {
                view.preparation.reference_gray.data = Vec::new();
                view.preparation.source_grays = Vec::new();
            }
        }
    }

    /// 📮️ One unit of the view being readied for a helper: its luma, then the hand-over.
    fn step_feeding(&mut self, helpers: &mut dyn DepthHelpers) {
        let (slot, mut preparation) = match self.dense_schedule.feed.take() {
            Some(feed) => feed,
            None => {
                let slot = self.dense_schedule.next;
                self.dense_schedule.next += 1;
                (slot, self.prepare_dense_view(slot))
            }
        };
        if preparation.phase != DenseStereoPhase::PatchMatch {
            self.step_dense_luma(slot, &mut preparation);
            self.dense_schedule.feed = Some((slot, preparation));
            return;
        }
        if let Some(map) = preparation.measured.take() {
            preparation.reference_gray.data = Vec::new();
            self.dense_schedule.views.push(DenseView { slot, ticket: None, preparation, map: Some(map) });
            return;
        }
        let task = remodeling_dense::encode_depth_task(&preparation.reference_gray, &preparation.reference_camera, &preparation.source_grays, &preparation.dense);
        let ticket = helpers.submit(&task);
        self.dense_schedule.views.push(DenseView { slot, ticket, preparation, map: None });
    }

    fn prepare_dense_view(&self, slot: usize) -> DenseStereoPreparation {
        let n_dense = self.dense_camera_indices.len();
        let ci = self.dense_camera_indices[slot];
        let reconstruction = self.reconstruction.as_ref().expect("dense requires reconstruction");
        let (reference_frame, pose) = reconstruction.cameras[ci];
        let reference = &self.frames[reference_frame].image;
        let factor = dense_factor(reference.width, reference.height, n_dense);
        let intrinsics = reduced_intrinsics(reconstruction.intrinsics[&reference_frame], factor);
        let (depth_min, depth_max) = sparse_depth_range(&reconstruction.points, &self.observations, ci, &pose, &self.params.dense);
        let centres: Vec<[f64; 3]> = reconstruction.cameras.iter().map(|(_, pose)| pose.0.inverse().act([0.0; 3])).collect();
        let min_baseline = MIN_SOURCE_BASELINE_SHARE * f64::from(depth_min * depth_max).sqrt();
        let axes: Vec<[f64; 3]> = reconstruction.cameras.iter().zip(&centres).map(|((_, pose), centre)| {
            let ahead = pose.0.inverse().act([0.0, 0.0, 1.0]);
            std::array::from_fn(|axis| ahead[axis] - centre[axis])
        }).collect();
        let source_frames = source_camera_indices(ci, &centres, &axes, min_baseline, self.params.dense_source_views.min(8)).into_iter().map(|neighbor| {
            let (frame, pose) = reconstruction.cameras[neighbor];
            (frame, pose, reduced_intrinsics(reconstruction.intrinsics[&frame], factor))
        }).collect();
        let (width, height) = (reference.width / factor, reference.height / factor);
        DenseStereoPreparation {
            phase: DenseStereoPhase::ReferenceLuma,
            reference_frame,
            reference_camera: (pose, intrinsics),
            source_frames,
            reference_gray: remodeling_image::ImageGray { width, height, data: Vec::with_capacity(width as usize * height as usize) },
            source_grays: Vec::new(),
            source: 0,
            pixel: 0,
            factor,
            dense: remodeling_dense::PatchMatchConfig { depth_min, depth_max, ..self.params.dense },
            patch_match: None,
            measured: (self.metric && self.depth_prior(reference_frame).is_some()).then(|| remodeling_dense::DepthMap::new(width, height)),
            row: 0,
        }
    }

    /// 📏️ One band of rows of a view whose depth was measured, which replaces its stereo.
    fn step_measured_depth(&mut self, preparation: &mut DenseStereoPreparation) {
        const MEASURED_ROWS_PER_STEP: u32 = 16;
        let frame = &self.frames[preparation.reference_frame];
        let priors = self.priors.get(&FrameCapture::entity(frame.capture.stream, frame.index)).expect("measured depth has priors");
        let depth = priors.depth.as_ref().expect("measured depth");
        let map = preparation.measured.as_mut().expect("measured depth map");
        let end = preparation.row.saturating_add(MEASURED_ROWS_PER_STEP).min(map.height);
        for row in preparation.row..end {
            depth.fill_row(map, &preparation.reference_camera.1, 1.0, priors.mask.as_ref(), row);
        }
        preparation.row = end;
        if end == map.height {
            preparation.phase = DenseStereoPhase::PatchMatch;
        }
    }

    fn step_dense_luma(&mut self, slot: usize, preparation: &mut DenseStereoPreparation) {
        const LUMA_PIXELS_PER_STEP: usize = 2_048;
        if preparation.phase == DenseStereoPhase::SourceLuma && preparation.measured.is_some() {
            self.step_measured_depth(preparation);
            return;
        }
        let reads = match preparation.phase {
            DenseStereoPhase::ReferenceLuma => Some(preparation.reference_frame),
            DenseStereoPhase::SourceLuma => preparation.source_frames.get(preparation.source).map(|&(frame, _, _)| frame),
            DenseStereoPhase::PatchMatch => None,
        };
        if reads.is_some_and(|frame| self.lacks_frame(frame)) {
            return;
        }
        match preparation.phase {
            DenseStereoPhase::ReferenceLuma => {
                if self.view_colours.len() <= slot {
                    self.view_colours.resize_with(slot + 1, Vec::new);
                }
                let from = preparation.pixel;
                if from == 0 {
                    self.view_colours[slot].reserve_exact(preparation.reference_gray.width as usize * preparation.reference_gray.height as usize * 3);
                }
                let complete = append_luma_slice(&self.frames[preparation.reference_frame].image, &mut preparation.reference_gray, &mut preparation.pixel, LUMA_PIXELS_PER_STEP, preparation.factor);
                append_colour_slice(&self.frames[preparation.reference_frame].image, &mut self.view_colours[slot], from..preparation.pixel, preparation.reference_gray.width as usize, preparation.factor);
                if complete {
                    preparation.pixel = 0;
                    preparation.phase = DenseStereoPhase::SourceLuma;
                }
            }
            DenseStereoPhase::SourceLuma => {
                if preparation.source == preparation.source_frames.len() {
                    preparation.phase = DenseStereoPhase::PatchMatch;
                } else {
                    let (frame, pose, intrinsics) = preparation.source_frames[preparation.source];
                    if preparation.source_grays.len() == preparation.source {
                        let image = &self.frames[frame].image;
                        let (width, height) = (image.width / preparation.factor, image.height / preparation.factor);
                        preparation.source_grays.push((remodeling_image::ImageGray { width, height, data: Vec::with_capacity(width as usize * height as usize) }, pose, intrinsics));
                    }
                    let complete = append_luma_slice(&self.frames[frame].image, &mut preparation.source_grays[preparation.source].0, &mut preparation.pixel, LUMA_PIXELS_PER_STEP, preparation.factor);
                    if complete {
                        preparation.source += 1;
                        preparation.pixel = 0;
                    }
                }
            }
            DenseStereoPhase::PatchMatch => {}
        }
    }

    fn keep_depth_map(&mut self, camera: (remodeling_camera::CameraPose, remodeling_camera::Intrinsics), map: remodeling_dense::DepthMap) {
        let slot = self.stage_cursor;
        sample_depth_map(&map, &camera, DENSE_PREVIEW_MAX / self.dense_camera_indices.len().max(1), &mut self.dense_preview);
        self.record(EngineObservation::DepthMapEstimated { view: slot, samples: map.depth.iter().filter(|depth| depth.is_finite() && **depth > 0.0).count() });
        self.fusion_capacity = self.fusion_capacity.saturating_add(map.depth.len());
        self.depth_maps.push(map);
        self.stage_cursor += 1;
    }

    /// 🎨️ Colours a bounded slice of the dense cloud from the views that see each point; `false` once all are coloured.
    fn step_colouring_cloud(&mut self) -> bool {
        const POINTS_PER_STEP: usize = 512;
        let Some(cloud) = &mut self.dense_cloud else { return false };
        let from = cloud.colors.len();
        if from >= cloud.positions.len() {
            self.view_colours = Vec::new();
            return false;
        }
        for &point in &cloud.positions[from..from.saturating_add(POINTS_PER_STEP).min(cloud.positions.len())] {
            cloud.colors.push(point_colour_in_views(point, &self.fusion_views, &self.depth_maps, &self.view_colours));
        }
        true
    }

    /// 🎯️ The region of interest of the reconstruction (see [`region_of_interest`]).
    pub(super) fn meshing_region(&self) -> Option<([f64; 3], [f64; 3])> {
        let reconstruction = self.reconstruction.as_ref()?;
        let mut observed = vec![0u32; reconstruction.points.len()];
        for &(_, point, _) in &self.observations {
            if let Some(count) = observed.get_mut(point) {
                *count += 1;
            }
        }
        let views: Vec<ViewCone> = reconstruction
            .cameras
            .iter()
            .filter_map(|(frame, pose)| {
                let intrinsics = reconstruction.intrinsics.get(frame)?;
                let to_world = pose.0.inverse();
                let (centre, ahead) = (to_world.act([0.0; 3]), to_world.act([0.0, 0.0, 1.0]));
                Some((centre, std::array::from_fn(|axis| ahead[axis] - centre[axis]), intrinsics.cx.min(intrinsics.cy) / intrinsics.fx))
            })
            .collect();
        region_of_interest(&reconstruction.points, &observed, &views)
    }

    /// 🧮️ One fuel-bounded slice of the sparse+dense extrema walk that fixes the meshing lattice (and
    /// with it the TSDF integration box); `true` once both clouds are walked. The cursors live in
    /// [`MeshingPreparation`], so the fusion stage and [`Self::step_begin_meshing`] share one walk
    /// rather than each performing their own.
    fn step_meshing_bounds(&mut self) -> bool {
        const POINTS_PER_STEP: usize = 2_048;
        if self.meshing_preparation.is_none() {
            self.meshing_preparation = Some(MeshingPreparation::new(self.meshing_region()));
        }
        let preparation = self.meshing_preparation.as_mut().expect("just ensured");
        if let Some(cloud) = &self.dense_cloud {
            if preparation.dense_cursor < cloud.positions.len() {
                let end = preparation.dense_cursor.saturating_add(POINTS_PER_STEP).min(cloud.positions.len());
                for &point in &cloud.positions[preparation.dense_cursor..end] {
                    preparation.include(point);
                }
                preparation.dense_cursor = end;
                return false;
            }
        }
        true
    }

    /// 🧊️ The fusion stage, in the one order that keeps the volume small: first the cross-view
    /// `fuse_depth_maps` aggregate for the QC/geo cloud (it reads every depth map and never touches the
    /// volume), then the extrema walk that fixes the meshing lattice, and only then the per-camera TSDF
    /// integration — restricted to that lattice, releasing each depth map as it is consumed. Returns
    /// whether more work remains in this stage.
    ///
    /// 🧠️ Why the integration is bounded rather than global: PatchMatch hypothesises depths anywhere in
    /// `[dense.depth_min, dense.depth_max]` (a 0.1–100 m range for uncalibrated input), so an
    /// unconstrained integration scatters one 4 KiB `8³` block per touched neighbourhood across a
    /// hundred-metre frustum — measured at ~300 MiB and still climbing on a ten-view 320x240 run, which
    /// is what used to abort the guest's allocator mid-stage. `remodeling_mesh`'s surface extraction only
    /// ever samples the `compute_voxel_bounds_from_extrema` lattice (itself clamped to 32 cells per axis)
    /// plus one voxel past each face, so every voxel it can read is still integrated bit-identically
    /// while nothing is allocated beyond the margin.
    pub(super) fn step_fusing_volume(&mut self) -> bool {
        const TSDF_SAMPLES_PER_STEP: usize = 2_048;
        const FUSION_COMPARISONS_PER_STEP: usize = 2_048;
        /// 🧱️ Voxels of slack around the meshing lattice: the surface net reads one voxel past each
        /// face through its cube corners, two keeps that provably inside the integrated region.
        const TSDF_INTEGRATION_MARGIN_VOXELS: i32 = 2;
        let n_dense = self.dense_camera_indices.len();
        if !self.fusion_finalized {
            if self.fusion_views.is_empty() {
                self.release_frames(usize::MAX);
            }
            let recon = self.reconstruction.as_ref().expect("fusion requires reconstruction");
            if self.fusion_views.len() < n_dense {
                let camera = self.dense_camera_indices[self.fusion_views.len()];
                let (frame, pose) = recon.cameras[camera];
                let image = &self.frames[frame].image;
                self.fusion_views.push((pose, reduced_intrinsics(recon.intrinsics[&frame], dense_factor(image.width, image.height, n_dense))));
                return true;
            }
            let config = self.fusion_config();
            let preparation = self.fusion_preparation.get_or_insert_with(|| remodeling_dense::FusionPreparation::new(self.fusion_capacity, self.params.dense_max_points));
            if preparation.advance(&self.fusion_views, &self.depth_maps, &config, FUSION_COMPARISONS_PER_STEP) {
                let consistent = preparation.consistent_points();
                if let Some((cloud, masks)) = self.fusion_preparation.take().and_then(remodeling_dense::FusionPreparation::finish_with_consistency) {
                    self.dense_cloud = Some(cloud);
                    self.consistency_masks = masks;
                }
                self.fusion_finalized = true;
                let points = self.dense_positions().len();
                self.record(EngineObservation::DenseCloudFused { points });
                if points < consistent {
                    self.record(EngineObservation::DenseCloudThinned { kept: points, consistent });
                }
            }
            return true;
        }
        if self.step_colouring_cloud() || !self.step_meshing_bounds() {
            return true;
        }
        if self.tsdf.is_none() {
            let preparation = self.meshing_preparation.as_ref().expect("walked meshing preparation");
            let (voxel_size, truncation, extent) = self.choose_lattice();
            self.lattice = Some((voxel_size, truncation));
            let (lattice_min, lattice_max) = compute_voxel_bounds_from_extrema(preparation.bounds_min, preparation.bounds_max, voxel_size);
            self.tsdf = Some(
                remodeling_dense::TsdfVolume::new(voxel_size, truncation)
                    .with_voxel_bounds(lattice_min.map(|coordinate| coordinate.saturating_sub(TSDF_INTEGRATION_MARGIN_VOXELS)), lattice_max.map(|coordinate| coordinate.saturating_add(TSDF_INTEGRATION_MARGIN_VOXELS))),
            );
            if extent > 0.0 {
                let cells = |voxel: f64| (extent / voxel.max(f64::MIN_POSITIVE)).round().clamp(0.0, f64::from(u32::MAX)) as u32;
                self.record(EngineObservation::LatticeChosen { cells: cells(voxel_size), requested_cells: cells(self.params.tsdf_voxel_size) });
            }
        }
        let reserving = self.reserved_views < n_dense;
        let slot = if reserving { self.reserved_views } else { self.stage_cursor };
        if slot < n_dense {
            let ci = self.dense_camera_indices[slot];
            let (pose, intrinsics) = self.fusion_views.get(slot).copied().unwrap_or_else(|| {
                let recon = self.reconstruction.as_ref().expect("fusion requires reconstruction");
                let (frame, pose) = recon.cameras[ci];
                (pose, recon.intrinsics[&frame])
            });
            let preparation = self.tsdf_preparation.get_or_insert_with(if reserving { remodeling_dense::TsdfIntegrationPreparation::new } else { remodeling_dense::TsdfIntegrationPreparation::observing });
            let mask = self.consistency_masks.get(slot).map(Vec::as_slice);
            let volume = self.tsdf.as_mut().expect("just ensured");
            if reserving {
                if preparation.reserve(volume, &self.depth_maps[slot], mask, &(pose, intrinsics), TSDF_SAMPLES_PER_STEP) {
                    self.tsdf_preparation = None;
                    self.reserved_views += 1;
                }
            } else if preparation.advance_masked(volume, &self.depth_maps[slot], mask, &(pose, intrinsics), true, TSDF_SAMPLES_PER_STEP) {
                self.tsdf_preparation = None;
                self.depth_maps[slot] = remodeling_dense::DepthMap::new(0, 0);
                if let Some(mask) = self.consistency_masks.get_mut(slot) {
                    *mask = Vec::new();
                }
                self.stage_cursor += 1;
            }
            return true;
        }
        false
    }

    /// ✅️ Cross-view agreement the fusion stage demands of a depth pixel before the TSDF takes it: the document's
    /// `min-view-consistency` views (counting the pixel's own) within [`FUSION_MAX_RELATIVE_DEPTH_DIFF`], or fewer
    /// that agree tightly. A background pixel beside the object's silhouette takes the object's depth in PatchMatch
    /// (its patch holds object texture) and two neighbouring views fatten the silhouette alike; the other views see
    /// the background behind it, which drops it again.
    pub fn fusion_config(&self) -> remodeling_dense::FusionConfig {
        remodeling_dense::FusionConfig { max_relative_depth_diff: FUSION_MAX_RELATIVE_DEPTH_DIFF, min_consistent_views: self.params.dense_source_views.max(2), ..remodeling_dense::FusionConfig::default() }
    }

    /// 🧊️ Voxel size, truncation and object extent of the surface lattice, both within the region of interest. A monocular reconstruction
    /// has no metric scale, so the lattice follows its own geometry: the document's voxel size, held
    /// between the finest voxel the dense images resolve ([`VOXEL_PIXEL_FOOTPRINTS`] footprints at the
    /// median viewing depth, at most [`MAX_OBJECT_CELLS`] across the object) and the coarsest useful
    /// one ([`MIN_OBJECT_CELLS`] across it).
    pub(super) fn choose_lattice(&self) -> (f64, f64, f64) {
        let requested = self.params.tsdf_voxel_size;
        let points = self.reconstruction.as_ref().map_or(&[][..], |reconstruction| reconstruction.points.as_slice());
        let region = self.meshing_region();
        let extent = region.map_or(0.0, |(low, high)| (0..3).map(|axis| high[axis] - low[axis]).fold(0.0, f64::max));
        let inside: Vec<[f64; 3]> = points.iter().copied().filter(|point| region.is_some_and(|(low, high)| (0..3).all(|axis| point[axis] >= low[axis] && point[axis] <= high[axis]))).collect();
        let stride = inside.len().div_ceil(256).max(1);
        let mut footprints: Vec<f64> = self.fusion_views.iter().flat_map(|(pose, intrinsics)| inside.iter().step_by(stride).map(move |&point| pose.0.act(point)[2] / intrinsics.fx)).filter(|footprint| footprint.is_finite() && *footprint > 0.0).collect();
        footprints.sort_by(f64::total_cmp);
        let footprint = footprints.get(footprints.len() / 2).copied().unwrap_or(0.0);
        let voxel = if extent > 0.0 {
            let finest = (VOXEL_PIXEL_FOOTPRINTS * footprint).max(extent / MAX_OBJECT_CELLS);
            requested.max(finest).min((extent / MIN_OBJECT_CELLS).max(finest))
        } else {
            requested.max(1e-3)
        };
        (voxel, self.params.tsdf_truncation.clamp(TRUNCATION_VOXELS.0 * voxel, TRUNCATION_VOXELS.1 * voxel), extent)
    }

    /// 📏️ The chosen lattice's voxel size and truncation; before the fusion stage chose one, the
    /// document's own.
    pub fn meshing_voxel(&self) -> (f64, f64) {
        self.lattice.unwrap_or((self.params.tsdf_voxel_size, self.params.tsdf_truncation))
    }

    /// 🏗️ Advances the shared extrema walk, texture-view copying and pipeline creation with finite
    /// point/byte fuel.
    pub(super) fn step_begin_meshing(&mut self) -> bool {
        const PIXELS_PER_STEP: usize = 1_024;
        if self.tsdf.is_none() {
            return true;
        }
        if !self.step_meshing_bounds() {
            return false;
        }
        let view = self.meshing_preparation.as_ref().map_or(0, |preparation| preparation.view_cursor);
        if self.params.texture_enabled {
            if let Some(frame) = self.dense_camera_indices.get(view).and_then(|&camera| Some(self.reconstruction.as_ref()?.cameras[camera].0)) {
                if self.lacks_frame(frame) {
                    return false;
                }
            }
        }
        let preparation = self.meshing_preparation.as_mut().expect("walked meshing preparation");
        if self.params.texture_enabled {
            if let Some(reconstruction) = &self.reconstruction {
                if preparation.view_cursor < self.dense_camera_indices.len() {
                    let camera = self.dense_camera_indices[preparation.view_cursor];
                    let (frame, pose) = reconstruction.cameras[camera];
                    let source = &self.frames[frame].image;
                    let factor = texture_factor(source.width, source.height, self.dense_camera_indices.len());
                    let (width, height) = (source.width / factor, source.height / factor);
                    if preparation.active_view.is_none() {
                        preparation.active_view =
                            Some(TextureViewPreparation { pose, intrinsics: reduced_intrinsics(reconstruction.intrinsics[&frame], factor), image: remodeling_image::ImageRgba8 { width, height, data: Vec::with_capacity(width as usize * height as usize * 4) }, cursor: 0 });
                    }
                    let active = preparation.active_view.as_mut().expect("active texture view");
                    let total = width as usize * height as usize;
                    let end = active.cursor.saturating_add(PIXELS_PER_STEP).min(total);
                    for pixel in active.cursor..end {
                        active.image.data.extend_from_slice(&block_average(source, factor, pixel % width as usize, pixel / width as usize));
                    }
                    active.cursor = end;
                    if end == total {
                        let complete = preparation.active_view.take().expect("completed texture view");
                        preparation.views.push(semio_s_artifact_remodel_remodeling_mesh_atlas::editor::remodeling::engine::mesh::atlas::TextureView { pose: complete.pose, intrinsics: complete.intrinsics, image: complete.image });
                        preparation.view_cursor += 1;
                    }
                    return false;
                }
            }
        }
        let preparation = self.meshing_preparation.take().expect("completed meshing preparation");
        let (bounds_min, bounds_max) = compute_voxel_bounds_from_extrema(preparation.bounds_min, preparation.bounds_max, self.meshing_voxel().0);
        let volume = self.tsdf.take().expect("meshing volume");
        self.mesh_pipeline = Some(semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline::new_bounded(volume, 0.0, bounds_min, bounds_max, semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshParams { textured: self.params.texture_enabled, ..self.params.mesh.clone() }).with_observed_only_surface().with_views(preparation.views));
        for frame in &mut self.frames {
            frame.image = remodeling_image::ImageRgba8 { width: 0, height: 0, data: Vec::new() };
        }
        self.keypoints_per_frame = Vec::new();
        true
    }

    /// 🕸️ Drives one cursor-bounded internal mesh unit per call and maps its stage name back onto
    /// [`EngineStage`].
    pub(super) fn step_meshing(&mut self) -> MeshStepOutcome {
        let Some(pipeline) = self.mesh_pipeline.as_mut() else {
            return MeshStepOutcome::Failed("mesh pipeline not initialized".to_string());
        };
        match semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::mesh_pipeline_step(pipeline, 1) {
            semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Working { stage, .. } => MeshStepOutcome::Working(mesh_stage_to_engine_stage(stage)),
            semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Done => MeshStepOutcome::Done,
            semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Failed(msg) => MeshStepOutcome::Failed(msg),
        }
    }
}

/// 🕸️ Internal result of one `mesh_pipeline_step` call, translated to engine vocabulary.
pub(super) enum MeshStepOutcome {
    Working(EngineStage),
    Done,
    Failed(String),
}
// #endregion 🔖️Pipeline
