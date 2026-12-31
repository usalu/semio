//! 🏗️ Core of the reconstruction engine: the engine state, its construction and observation and the budgeted advance loop that drives the stages. See [`super`].

use super::*;

// #region 🔖️Pipeline
/// ⚙️ The cooperative staged pipeline: [`advance`](Self::advance) performs one bounded slice of work per
/// call (one image featurized, one pair matched, one PnP registration, one bundle-adjustment solve, one
/// depth map, one TSDF integration batch, one `remodeling_mesh` pipeline stage) and is genuinely resumable —
/// calling it repeatedly with a small budget or once with a huge budget reaches the same [`EngineStatus::Done`]
/// result, only the call count differs.
#[derive(semio_framework_value::RetireOwned)]
pub struct ReconstructionEngine {
    pub params: EngineParams,
    pub frame_source: FrameSource,
    pub(super) stage: EngineStage,
    /// 🧠️ Most bytes the engine may ask for at once; the allocator may refuse less.
    pub(super) memory_limit: usize,
    /// 🧠️ The stage whose working memory was last asked for.
    pub(super) provided_stage: Option<EngineStage>,
    /// 🧠️ Bytes that could not be had, once a run ended for want of memory.
    pub(super) memory_shortage: Option<usize>,
    pub frames: Vec<AcceptedFrame>,
    pub cursor: usize,
    pub feature_preparation: Option<FeaturePreparation>,

    pub keypoints_per_frame: Vec<Vec<remodeling_feature::Keypoint>>,
    pub(super) keypoint_colors_per_frame: Vec<Vec<[u8; 3]>>,
    pub descriptors_per_frame: Vec<Vec<remodeling_feature::Descriptor256>>,

    pub match_pairs: Vec<(usize, usize)>,
    pub(super) pair_selection_cursor: usize,
    pub(super) picture_index: remodeling_feature::PictureIndex,
    pub(super) selected_pairs: std::collections::BTreeSet<(usize, usize)>,
    match_pairs_ready: bool,
    pub pair_cursor: usize,
    pub pair_match_preparation: Option<PairMatchPreparation>,
    pub pairwise_matches: Vec<(usize, usize, Vec<remodeling_feature::Match>)>,
    /// 🔺️ Rotation from the first to the second picture of every verified pair.
    pub(super) pair_rotations: std::collections::BTreeMap<(usize, usize), semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::So3>,
    /// 🗿️ Verified pairs taken from one spot: they link tracks and seed nothing.
    pub(super) still_pairs: std::collections::BTreeSet<(usize, usize)>,
    pub track_preparation: Option<TrackPreparation>,
    pub tracks: Option<semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::FeatureTracks>,

    /// 🎯️ The photometric alignment of the built tracks, ahead of pose estimation.
    pub track_alignment: Option<TrackAlignmentPreparation>,

    pub sfm: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::IncrementalSfm>,
    /// 🪜️ Places the cameras: seed, next best view, partial models and the repair after the cleanups.
    pub(super) pose_solver: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::CameraSolver>,
    pub(super) bundle_preparation: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::BundlePreparation>,
    /// 🎯️ A global adjustment of the bundle stage in flight, [`BUNDLE_TERMS_PER_STEP`] terms per step.
    pub(super) bundle_iterations: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::BundleAdjustment>,
    pub(super) finalization_preparation: Option<FinalizationPreparation>,
    pub(super) lens_preparation: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::LensEstimatePreparation>,
    pub(super) lens_estimates: Option<Vec<StreamLens>>,
    /// 📶️ Pictures the pose estimation has settled.
    pub pose_cursor: usize,
    pub(super) ba_substep: usize,
    pub reconstruction: Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::Reconstruction>,
    pub observations: Vec<(usize, usize, [f64; 2])>,
    pub(super) quality_invalid_point: Option<usize>,
    pub(super) motion_preparation: Option<remodeling_motion::MotionPreparation>,
    pub(super) motion_tracks: Vec<MotionTrack>,
    pub dense_camera_indices: Vec<usize>,
    /// 🧊️ Voxel size and truncation of this reconstruction's surface lattice, once chosen.
    pub(super) lattice: Option<(f64, f64)>,

    pub stage_cursor: usize,
    /// 🧱️ Dense views whose truncation bands the surface volume has reserved blocks for.
    pub(super) reserved_views: usize,
    pub depth_maps: Vec<remodeling_dense::DepthMap>,
    /// 🌫️ World points sampled from the depth maps finished so far, for a preview that fills while the dense stage runs.
    pub(super) dense_preview: Vec<[f64; 3]>,
    pub dense_preparation: Option<DenseStereoPreparation>,
    pub(super) dense_schedule: DenseSchedule,
    pub tsdf: Option<remodeling_dense::TsdfVolume>,
    pub(super) tsdf_preparation: Option<remodeling_dense::TsdfIntegrationPreparation>,
    pub(super) fusion_preparation: Option<remodeling_dense::FusionPreparation>,
    pub(super) fusion_views: Vec<(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)>,
    pub(super) fusion_capacity: usize,
    pub fusion_finalized: bool,
    pub dense_cloud: Option<remodeling_dense::PointCloud>,
    /// 🎨️ Per dense view, the RGB of every pixel of its reduced reference image, until the dense cloud is coloured.
    pub(super) view_colours: Vec<Vec<u8>>,
    /// ✅️ Per dense view, the fusion stage's multi-view consistency bits; the TSDF integrates only
    /// those pixels, so a single view's PatchMatch outliers never reach the volume.
    pub(super) consistency_masks: Vec<Vec<u64>>,

    pub mesh_pipeline: Option<semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline>,
    pub meshing_preparation: Option<MeshingPreparation>,
    pub mesh_data: Option<semio_framework_mesh_engine::MeshData>,
    pub(super) watertight_report: Option<semio_s_artifact_remodel_remodeling_mesh_repair::editor::remodeling::engine::mesh::repair::WatertightReport>,

    pub(super) failure: Option<String>,
    /// 🧠️ Pixel bytes of frames kept resident when the host can supply released frames again.
    resident_budget: Option<usize>,
    /// 🗂️ Slots whose pixels are resident, least recently supplied first.
    resident: std::collections::VecDeque<usize>,
    resident_bytes: usize,
    /// 📨️ The released frame the next unit reads.
    missing: Option<usize>,
    /// 🩹️ Index of the accepted frame whose pixels cannot be reconstructed from.
    unusable_frame: Option<u32>,
    pub recorded: Option<Vec<EngineObservation>>,
    pub(super) tally: CaptureTally,
    /// 🧷️ What is known beforehand about single frames, by [`FrameCapture::entity`].
    pub(super) priors: std::collections::BTreeMap<u64, FramePriors>,
    /// 🎯️ Next track to triangulate when every camera is known beforehand.
    pub(super) known_cursor: Option<usize>,
    /// 📏️ Whether the finished model is in the units of the measured depth and the given poses.
    pub(super) metric: bool,
    pub(super) fixed_centre_tolerance: Option<f64>,
}

impl ReconstructionEngine {
    /// 🆕️ A fresh engine in [`EngineStage::Idle`], with an internal empty [`FrameSource`] under
    /// `params.ingest`. Push frames via [`push_frame`](Self::push_frame)/[`push_video`](Self::push_video)
    /// before the first [`advance`](Self::advance) call.
    pub fn new(params: &EngineParams) -> Self {
        Self {
            params: params.clone(),
            frame_source: FrameSource::new(IngestParams { skip_still_frames: params.ingest.skip_still_frames && params.motion.is_none(), ..params.ingest.clone() }),
            stage: EngineStage::Idle,
            memory_limit: usize::MAX,
            provided_stage: None,
            memory_shortage: None,
            frames: Vec::new(),
            cursor: 0,
            feature_preparation: None,
            keypoints_per_frame: Vec::new(),
            keypoint_colors_per_frame: Vec::new(),
            descriptors_per_frame: Vec::new(),
            match_pairs: Vec::new(),
            pair_selection_cursor: 0,
            picture_index: Default::default(),
            selected_pairs: Default::default(),
            match_pairs_ready: false,
            pair_cursor: 0,
            pair_match_preparation: None,
            pairwise_matches: Vec::new(),
            pair_rotations: Default::default(),
            still_pairs: Default::default(),
            track_preparation: None,
            tracks: None,
            track_alignment: None,
            sfm: None,
            pose_solver: None,
            bundle_preparation: None,
            bundle_iterations: None,
            lens_preparation: None,
            lens_estimates: None,
            finalization_preparation: None,
            pose_cursor: 0,
            ba_substep: 0,
            reconstruction: None,
            observations: Vec::new(),
            quality_invalid_point: None,
            motion_preparation: None,
            motion_tracks: Vec::new(),
            dense_camera_indices: Vec::new(),
            lattice: None,
            stage_cursor: 0,
            reserved_views: 0,
            depth_maps: Vec::new(),
            dense_preview: Vec::new(),
            dense_preparation: None,
            dense_schedule: DenseSchedule::default(),
            tsdf: None,
            tsdf_preparation: None,
            fusion_preparation: None,
            fusion_views: Vec::new(),
            fusion_capacity: 0,
            fusion_finalized: false,
            dense_cloud: None,
            view_colours: Vec::new(),
            consistency_masks: Vec::new(),
            mesh_pipeline: None,
            meshing_preparation: None,
            mesh_data: None,
            watertight_report: None,
            failure: None,
            resident_budget: None,
            resident: std::collections::VecDeque::new(),
            resident_bytes: 0,
            missing: None,
            unusable_frame: None,
            recorded: None,
            tally: CaptureTally::default(),
            priors: Default::default(),
            known_cursor: None,
            metric: false,
            fixed_centre_tolerance: Some(super::FIXED_CENTRE_TOLERANCE),
        }
    }

    /// 🧠️ Lets the engine keep at most `budget` bytes of frame pixels: the host must answer every
    /// [`Self::missing_frame`] with [`Self::supply_frame`].
    pub fn enable_frame_reload(&mut self, budget: usize) {
        self.resident_budget = Some(budget);
    }

    /// 📚️ How many frames of one capture fit in [`CAPTURE_FEATURE_BYTES`] at the features asked of each.
    pub fn capture_capacity(&self) -> usize {
        CAPTURE_FEATURE_BYTES / (self.params.target_feature_count.max(1) * BYTES_PER_FEATURE)
    }

    /// 🚫️ Whether pose estimation ran and ended without a single placed camera.
    pub fn placed_no_camera(&self) -> bool {
        self.sfm.as_ref().is_some_and(|sfm| sfm.registered_count() == 0)
    }

    /// 🧩️ When the photos fell into parts that could not be joined: how many the reconstructed part holds, then each
    /// other one; empty when it is whole.
    pub fn separate_parts(&self) -> Vec<usize> {
        self.pose_solver.as_ref().zip(self.sfm.as_ref()).map_or_else(Vec::new, |(solver, sfm)| solver.separate_parts(sfm))
    }

    /// 🩺️ Verified partners, visible points, PnP inliers and the last rejection of the picture `frame`, once pose
    /// estimation has begun.
    pub fn pose_report(&self, frame: usize) -> Option<semio_s_artifact_remodel_remodeling_sfm::editor::remodeling::engine::sfm::FrameReport> {
        let (solver, sfm) = self.pose_solver.as_ref().zip(self.sfm.as_ref())?;
        (frame < self.frames.len()).then(|| solver.frame_report(sfm, frame))
    }

    /// 🧠️ The bytes that could not be had, when the run ended for want of memory.
    pub fn memory_shortage(&self) -> Option<usize> {
        self.memory_shortage
    }

    /// 🧠️ Asks for the working memory of the stage that begins, and before every other unit for
    /// [`MEMORY_HEADROOM_BYTES`], so that a run ends with a readable reason instead of an aborted worker.
    fn provide_memory(&mut self) -> bool {
        if matches!(self.stage, EngineStage::Done | EngineStage::Failed) {
            return true;
        }
        let entering = self.provided_stage != Some(self.stage);
        self.provided_stage = Some(self.stage);
        let needed = if entering { self.stage_bytes().max(MEMORY_HEADROOM_BYTES) } else { MEMORY_HEADROOM_BYTES };
        if needed <= self.memory_limit && allocatable(needed) {
            return true;
        }
        self.memory_shortage = Some(needed);
        self.stage = EngineStage::Failed;
        self.failure = Some(format!("not enough memory for {} MiB more", needed.div_ceil(1 << 20)));
        false
    }

    /// 📏️ The bytes the current stage allocates at most, from the sizes of this run.
    fn stage_bytes(&self) -> usize {
        let pixels = self.frames.first().map_or(0, |frame| frame.image.width as usize * frame.image.height as usize);
        match self.stage {
            EngineStage::Idle | EngineStage::Done | EngineStage::Failed => 0,
            EngineStage::ExtractingFeatures => pixels * FEATURE_BYTES_PER_PIXEL,
            EngineStage::MatchingFeatures | EngineStage::EstimatingPoses | EngineStage::BundleAdjusting | EngineStage::TrackingMotion => SPARSE_STAGE_BYTES,
            EngineStage::DenseStereo => {
                let views = self.dense_camera_indices.len();
                let reduced = self.frames.first().map_or(0, |frame| {
                    let factor = dense_factor(frame.image.width, frame.image.height, views) as usize;
                    pixels / (factor * factor)
                });
                reduced * (views * DEPTH_MAP_BYTES_PER_PIXEL + DENSE_VIEW_BYTES_PER_PIXEL)
            }
            EngineStage::FusingVolume => self.fusion_capacity.min(self.params.dense_max_points) * FUSED_POINT_BYTES,
            EngineStage::ExtractingSurface | EngineStage::CleaningMesh => SURFACE_STAGE_BYTES,
            EngineStage::Texturing => TEXTURING_STAGE_BYTES,
        }
    }

    /// 🩹️ The index of the frame that failed the run, if one did.
    pub fn unusable_frame(&self) -> Option<u32> {
        self.unusable_frame
    }

    /// 📨️ The slot of [`Self::frames`] whose released pixels the next unit needs.
    pub fn missing_frame(&self) -> Option<usize> {
        self.missing
    }

    /// 📥️ Restores the pixels of the frame in `slot`, releasing the longest resident ones over budget.
    /// Refuses an image whose extent differs from the accepted one.
    pub fn supply_frame(&mut self, slot: usize, image: remodeling_image::ImageRgba8) -> bool {
        let Some(frame) = self.frames.get_mut(slot) else { return false };
        if image.width != frame.image.width || image.height != frame.image.height || image.data.len() != image.width as usize * image.height as usize * 4 {
            return false;
        }
        let bytes = image.data.len();
        self.release_frames(bytes);
        self.frames[slot].image = image;
        self.resident.push_back(slot);
        self.resident_bytes += bytes;
        if self.missing == Some(slot) {
            self.missing = None;
        }
        true
    }

    pub(super) fn release_frames(&mut self, incoming: usize) {
        let Some(budget) = self.resident_budget else { return };
        while self.resident_bytes.saturating_add(incoming) > budget {
            let Some(slot) = self.resident.pop_front() else { return };
            let data = std::mem::take(&mut self.frames[slot].image.data);
            self.resident_bytes = self.resident_bytes.saturating_sub(data.len());
        }
    }

    /// 🔎️ Whether the frame in `slot` must be supplied before its pixels can be read.
    pub(super) fn lacks_frame(&mut self, slot: usize) -> bool {
        let lacking = self.resident_budget.is_some() && self.frames.get(slot).is_some_and(|frame| frame.image.data.is_empty());
        if lacking {
            self.missing = Some(slot);
        }
        lacking
    }

    /// 🔭️ Starts recording [`EngineObservation`]s; an unobserved engine records nothing.
    pub fn observe(&mut self) {
        self.recorded.get_or_insert_with(Vec::new);
    }

    /// 📤️ Moves every recorded observation into `into`, oldest first.
    pub fn drain_observations(&mut self, into: &mut Vec<EngineObservation>) {
        if let (Some(sfm), Some(observations)) = (self.sfm.as_mut(), self.recorded.as_mut()) {
            sfm.drain_point_events(|track, point, kept| observations.push(if kept { EngineObservation::PointTriangulated { track, point } } else { EngineObservation::PointPruned { track, point } }));
        }
        if let Some(observations) = self.recorded.as_mut() {
            into.append(observations);
        }
    }

    pub(super) fn record(&mut self, observation: EngineObservation) {
        if let Some(observations) = self.recorded.as_mut() {
            observations.push(observation);
        }
    }

    /// 📏️ `(completed, total)` units of the current stage; `total` is absent where the stage has no
    /// countable extent.
    pub fn stage_progress(&self) -> (u64, Option<u64>) {
        let count = |value: usize| value as u64;
        match self.stage {
            EngineStage::ExtractingFeatures => (count(self.cursor), Some(count(self.frames.len()))),
            EngineStage::MatchingFeatures if self.match_pairs_ready => (count(self.pair_cursor + self.track_alignment.as_ref().map_or(0, TrackAlignmentPreparation::passes)), Some(count(self.match_pairs.len() + 2 * self.frames.len()))),
            EngineStage::EstimatingPoses => (count(self.pose_cursor.min(self.frames.len())), Some(count(self.frames.len()))),
            EngineStage::TrackingMotion => self.motion_preparation.as_ref().map_or((0, None), |preparation| {
                let (completed, total) = preparation.progress(self.frames.len());
                (completed, Some(total))
            }),
            EngineStage::DenseStereo => {
                let views = count(self.dense_camera_indices.len());
                let view = self.dense_preparation.as_ref().and_then(|preparation| Some(preparation.patch_match.as_ref()?.progress(preparation.dense.iterations))).map_or(0, |(done, total)| done * 100 / total.max(1));
                ((count(self.stage_cursor + self.finished_beyond_cursor()) * 100 + view.min(99)).min(views * 100), Some(views * 100))
            }
            EngineStage::FusingVolume => (count((self.reserved_views + self.stage_cursor).min(2 * self.dense_camera_indices.len())), Some(count(2 * self.dense_camera_indices.len()))),
            EngineStage::BundleAdjusting => {
                let (completed, total) = self.bundle_stage_progress();
                (completed, Some(total))
            }
            _ => (0, None),
        }
    }

    /// 🔬️ The raw matching inputs an independent match oracle recomputes verdicts from: descriptor words
    /// per frame, the scheduled pairs, the ratio and whether the cross check runs.
    #[cfg(any(test, feature = "testkit"))]
    pub fn match_oracle_inputs(&self) -> (Vec<Vec<[u64; 4]>>, Vec<(usize, usize)>, f32, bool) {
        (self.descriptors_per_frame.iter().map(|frame| frame.iter().map(|descriptor| descriptor.0).collect()).collect(), self.match_pairs.clone(), self.params.match_ratio, self.params.match_mutual)
    }

    /// ⏳️ Whether the last unit found nothing to do but wait for a helper.
    pub fn waiting_for_helpers(&self) -> bool {
        self.stage == EngineStage::DenseStereo && self.dense_schedule.waiting
    }

    /// 🌫️ The preview sample of the depth maps finished so far; it only grows, up to [`DENSE_PREVIEW_MAX`].
    pub fn dense_preview_points(&self) -> &[[f64; 3]] {
        &self.dense_preview
    }

    /// 📷️ How many cameras the normalized reconstruction holds, and how many points.
    pub fn reconstruction_extent(&self) -> (usize, usize) {
        self.reconstruction.as_ref().map_or((0, 0), |reconstruction| (reconstruction.cameras.len(), reconstruction.points.len()))
    }

    /// 📷️ The frame and pose of camera `index` of the normalized reconstruction.
    pub fn reconstruction_camera(&self, index: usize) -> Option<(usize, remodeling_camera::CameraPose)> {
        self.reconstruction.as_ref()?.cameras.get(index).copied()
    }

    /// ✨️ The track and position of point `index` of the normalized reconstruction.
    pub fn reconstruction_point(&self, index: usize) -> Option<(usize, [f64; 3])> {
        let reconstruction = self.reconstruction.as_ref()?;
        Some((*reconstruction.point_track_ids.get(index)?, *reconstruction.points.get(index)?))
    }

    /// ☁️ The fused dense cloud positions once [`EngineStage::FusingVolume`] finished, else empty.
    pub fn dense_colours(&self) -> &[[u8; 3]] {
        self.dense_cloud.as_ref().map_or(&[], |cloud| cloud.colors.as_slice())
    }

    /// ☁️ The world positions of the fused dense cloud, empty before fusion.
    pub fn dense_positions(&self) -> &[[f64; 3]] {
        self.dense_cloud.as_ref().map_or(&[], |cloud| cloud.positions.as_slice())
    }

    /// 📥️ Delegates to the internal [`FrameSource::push_frame`].
    #[cfg(any(test, feature = "testkit"))]
    pub fn push_frame(&mut self, index: u32, image: remodeling_image::ImageRgba8, timestamp_ms: f64) -> FrameAcceptance {
        self.frame_source.push_frame(index, image, timestamp_ms)
    }

    /// ⏱️ Commits a frame after its gradient score was computed by the outer resumable ingestion cursor.
    pub fn push_frame_with_sharpness(&mut self, index: u32, image: remodeling_image::ImageRgba8, timestamp_ms: f64, sharpness: f32, capture: FrameCapture) -> FrameAcceptance {
        let held: Vec<usize> = self.frame_source.frames.iter().map(|frame| frame.image.data.len()).collect();
        let luma = mean_luma(&image);
        let acceptance = self.frame_source.accept_with_sharpness(index, image, timestamp_ms, capture, true, sharpness);
        match acceptance {
            FrameAcceptance::Accepted => {
                self.tally.dark += u32::from(luma < DARK_PHOTO_LUMA);
                self.tally.bright += u32::from(luma > BRIGHT_PHOTO_LUMA);
            }
            FrameAcceptance::RejectedBlur => self.tally.blurred += 1,
            _ => {}
        }
        if let FrameAcceptance::ReplacedStill { slot, .. } = acceptance {
            self.resident_bytes = self.resident_bytes.saturating_sub(if self.resident_budget.is_some() { held[slot] } else { 0 });
        }
        let kept = match acceptance {
            FrameAcceptance::Accepted => self.frame_source.frames.len().checked_sub(1),
            FrameAcceptance::ReplacedStill { slot, .. } => Some(slot),
            _ => None,
        };
        if let Some(slot) = kept {
            if let (Some(budget), Some(frame)) = (self.resident_budget, self.frame_source.frames.get_mut(slot)) {
                let bytes = frame.image.data.len();
                if self.resident_bytes.saturating_add(bytes) > budget {
                    frame.image.data = Vec::new();
                } else {
                    self.resident_bytes += bytes;
                }
            }
        }
        acceptance
    }

    /// 🎞️ Delegates to the internal [`FrameSource::push_video`].
    #[cfg(any(test, feature = "testkit"))]
    pub fn push_video(&mut self, bytes: &[u8], opts: &semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoIngestOptions) -> Result<PushVideoReport, EngineError> {
        self.frame_source.push_video(bytes, opts)
    }

    /// 🔍️ The internal frame source, for inspecting accepted frames/counts without driving the pipeline.
    pub fn frame_source(&self) -> &FrameSource {
        &self.frame_source
    }

    /// 🧮️ Counts accepted frames before and after the working set takes ownership at start.
    pub fn accepted_frame_count(&self) -> usize {
        self.frames.len() + self.frame_source.accepted_count()
    }

    /// 🚦️ Current stage.
    pub fn stage(&self) -> EngineStage {
        self.stage
    }

    /// 📸️ Snapshots [`FrameSource::frames`] into the engine's own working set; fails if fewer than 2
    /// frames were accepted (the minimum an [`crate::editor::remodeling::engine::sfm::IncrementalSfm`] two-view init needs).
    pub fn start(&mut self) -> Result<(), String> {
        self.frames = std::mem::take(&mut self.frame_source.frames);
        if self.frames.len() < 2 {
            return Err(format!("reconstruction requires at least 2 accepted frames, got {}", self.frames.len()));
        }
        self.frames.sort_by(|a, b| a.timestamp_ms.total_cmp(&b.timestamp_ms).then(a.capture.stream.cmp(&b.capture.stream)).then(a.index.cmp(&b.index)));
        if self.frames.len() > self.capture_capacity() {
            return Err(format!("{} frames exceed the {} that fit in memory", self.frames.len(), self.capture_capacity()));
        }
        for frame in &self.frames {
            let pixels = frame.image.width as usize * frame.image.height as usize;
            let released = self.resident_budget.is_some() && frame.image.data.is_empty();
            if pixels == 0 || frame.image.width.max(frame.image.height) > MAX_FRAME_LONG_EDGE_PX || (!released && frame.image.data.len() != pixels * 4) {
                self.unusable_frame = Some(frame.index);
                return Err(format!("frame {} is not a usable image: {}x{} / {} bytes", frame.index, frame.image.width, frame.image.height, frame.image.data.len()));
            }
        }
        self.resident = self.frames.iter().enumerate().filter(|(_, frame)| !frame.image.data.is_empty()).map(|(slot, _)| slot).collect();
        self.resident_bytes = self.frames.iter().map(|frame| frame.image.data.len()).sum();
        self.cursor = 0;
        Ok(())
    }
}

impl ReconstructionEngine {
    /// 📈️ Coarse `[0, 1]` progress from the current stage's ordinal alone (no intra-stage fraction — the
    /// per-stage cursors have wildly different, not-necessarily-comparable totals).
    pub(super) fn progress(&self) -> f32 {
        stage_ordinal(self.stage) as f32 / 10.0
    }

    /// ⚙️ Advances the pipeline through at most `step_budget` bounded units of work (never fewer than 1),
    /// crossing stage boundaries within the same call whenever a stage finishes with budget still left —
    /// the same style `crate::editor::remodeling::engine::mesh::mesh_pipeline_step` uses internally. Genuinely resumable: calling
    /// this repeatedly with a small budget or once with `usize::MAX` reaches the same terminal
    /// [`EngineStatus`], only the call count differs.
    pub fn advance(&mut self, step_budget: usize) -> EngineStatus {
        self.advance_with(step_budget, &mut NoDepthHelpers)
    }

    /// 🧵️ [`Self::advance`] with `helpers` that compute depth maps beside this engine; it returns early while only they
    /// have work left.
    pub fn advance_with(&mut self, step_budget: usize, helpers: &mut dyn DepthHelpers) -> EngineStatus {
        for _ in 0..step_budget.max(1) {
            if self.missing.is_some() {
                break;
            }
            if !self.provide_memory() {
                return EngineStatus::Failed(self.failure.clone().unwrap_or_default());
            }
            match self.stage {
                EngineStage::Idle => {
                    if let Err(msg) = self.start() {
                        self.stage = EngineStage::Failed;
                        self.failure = Some(msg.clone());
                        return EngineStatus::Failed(msg);
                    }
                    self.stage = EngineStage::ExtractingFeatures;
                }
                EngineStage::ExtractingFeatures => {
                    if !self.step_extracting_features() {
                        self.stage = EngineStage::MatchingFeatures;
                    }
                }
                EngineStage::MatchingFeatures => {
                    if !self.match_pairs_ready {
                        self.match_pairs_ready = self.step_build_match_pairs();
                    } else if !self.step_matching_features() {
                        if self.tracks.is_none() {
                            if let Some(tracks) = self.step_build_tracks() {
                                self.record(EngineObservation::TracksBuilt { tracks: tracks.tracks.len() });
                                self.tracks = Some(tracks);
                            }
                        } else if !self.step_aligning_tracks() {
                            self.stage = EngineStage::EstimatingPoses;
                        }
                    }
                }
                EngineStage::EstimatingPoses => match self.step_estimating_poses() {
                    Ok(true) => {}
                    Ok(false) if self.placed_no_camera() => {
                        let message = "no camera could be placed: the photos share too few recognisable points".to_string();
                        self.stage = EngineStage::Failed;
                        self.failure = Some(message.clone());
                        return EngineStatus::Failed(message);
                    }
                    Ok(false) => {
                        self.ba_substep = 0;
                        self.lens_preparation = None;
                        self.lens_estimates = None;
                        self.stage = EngineStage::BundleAdjusting;
                    }
                    Err(msg) => {
                        self.stage = EngineStage::Failed;
                        self.failure = Some(msg.clone());
                        return EngineStatus::Failed(msg);
                    }
                },
                EngineStage::BundleAdjusting => {
                    if !self.step_bundle_adjusting() && self.step_finalize_reconstruction() {
                        self.stage = if self.params.motion.is_some() { EngineStage::TrackingMotion } else { EngineStage::DenseStereo };
                    }
                }
                EngineStage::TrackingMotion => {
                    if !self.step_tracking_motion() {
                        self.stage = EngineStage::DenseStereo;
                    }
                }
                EngineStage::DenseStereo => {
                    if !self.step_dense_stereo(helpers) {
                        self.stage_cursor = 0;
                        self.stage = EngineStage::FusingVolume;
                    }
                }
                EngineStage::FusingVolume => {
                    if !self.step_fusing_volume() && self.step_begin_meshing() {
                        self.stage = EngineStage::ExtractingSurface;
                    }
                }
                EngineStage::ExtractingSurface | EngineStage::CleaningMesh | EngineStage::Texturing => match self.step_meshing() {
                    MeshStepOutcome::Working(stage) => self.stage = stage,
                    MeshStepOutcome::Done => {
                        self.mesh_data = self.mesh_pipeline.as_ref().and_then(semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline::result).cloned();
                        self.watertight_report = self.mesh_pipeline.as_ref().and_then(semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline::report).cloned();
                        let (vertices, triangles) = self.mesh_data.as_ref().map_or((0, 0), |mesh| (mesh.positions.len() / 3, mesh.indices.len() / 3));
                        self.record(EngineObservation::MeshExtracted { vertices, triangles });
                        self.tally.mesh = triangles > 0;
                        self.stage = EngineStage::Done;
                        return EngineStatus::Done;
                    }
                    MeshStepOutcome::Failed(msg) => {
                        self.stage = EngineStage::Failed;
                        self.failure = Some(msg.clone());
                        return EngineStatus::Failed(msg);
                    }
                },
                EngineStage::Done => return EngineStatus::Done,
                EngineStage::Failed => return EngineStatus::Failed(self.failure.clone().unwrap_or_default()),
            }
        }
        match self.stage {
            EngineStage::Done => EngineStatus::Done,
            EngineStage::Failed => EngineStatus::Failed(self.failure.clone().unwrap_or_default()),
            stage => EngineStatus::Working { stage, progress: self.progress() },
        }
    }
}
// #endregion 🔖️Pipeline
