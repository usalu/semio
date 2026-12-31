//! 🏃️ Run job of the reconstruction session: the run phases and remnant and the interactive reconstruction run job that advances the engine under the budget. See [`super`].

use super::*;

//#region 🧵️RunJob
/// 🧵️ Most match verdicts a run keeps as trace records; a large set has millions of candidates.
/// 🧵️ The host's `offload` imports as the engine's dense helpers.
struct HostHelpers;

impl DepthHelpers for HostHelpers {
    fn capacity(&self) -> usize {
        semio_plugin_abi::pure::offload_capacity() as usize
    }

    fn submit(&mut self, task: &[u8]) -> Option<u64> {
        Some(semio_plugin_abi::pure::offload_submit(DEPTH_TASK, task)).filter(|ticket| *ticket != 0)
    }

    fn poll(&mut self, ticket: u64) -> Option<Vec<u8>> {
        semio_plugin_abi::pure::offload_poll(ticket)
    }
}

const MATCH_TRACE_MAX: u64 = 262_144;

/// 📏️ Seven mandatory f64 values each require a Pack tag and eight payload bytes.
const CAMERA_POSE_WIRE_FLOOR: usize = 7 * (1 + std::mem::size_of::<f64>());

/// 📍️ Non-excluded input frames whose camera centres must survive admission.
pub(super) fn requested_fixed_centres(scene: &RemodelingSnapshot) -> usize {
    let fixed: std::collections::BTreeSet<&str> = scene.frame_priors.iter().filter(|prior| prior.pose.as_ref().is_some_and(|pose| pose.position_fixed)).map(|prior| prior.asset_id.as_str()).collect();
    let excluded = excluded_photos(scene);
    scene.streams.iter().flat_map(|stream| &stream.frames).filter(|frame| fixed.contains(frame.asset_id.as_str()) && !excluded.contains(&frame.asset_id)).count()
}


/// 🧷️ Attaches a frame's pose prior only after that exact stream and index are admitted.
pub(super) fn apply_frame_prior(engine: &mut ReconstructionEngine, scene: &RemodelingSnapshot, stream: u32, index: u32, asset_id: &str, acceptance: FrameAcceptance) -> Result<(), ()> {
    use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::{FramePriors, PosePrior};
    if !matches!(acceptance, FrameAcceptance::Accepted | FrameAcceptance::ReplacedStill { .. }) { return Ok(()); }
    let Some(pose) = scene.frame_priors.iter().find(|prior| prior.asset_id == asset_id).and_then(|prior| prior.pose.as_ref()) else { return Ok(()) };
    let prior = PosePrior { centre: pose.position, rotation_wxyz: pose.rotation_wxyz, centre_fixed: pose.position_fixed, rotation_fixed: pose.rotation_fixed, centre_sigma: pose.position_sigma_m, rotation_sigma_deg: pose.rotation_sigma_deg };
    engine.set_priors(FrameCapture::entity(stream, index), FramePriors { pose: Some(prior), ..Default::default() }).map_err(|_| ())
}


/// 🖼️ What one decode slice of a stored frame yielded.
enum DecodeSlice {
    Working,
    Ready,
    Unreadable,
}

/// 📐️ The long edge a stored frame is reduced to: the document's downscale setting, never beyond what
/// the engine keeps.
fn working_long_edge(downscale_long_edge_px: u32) -> u32 {
    match downscale_long_edge_px {
        0 => MAX_FRAME_LONG_EDGE_PX,
        edge => edge.min(MAX_FRAME_LONG_EDGE_PX),
    }
}

/// 🧩️ One bounded decode or resize slice of `current`; `Ready` once its image has the working extent.
fn advance_decode(current: &mut FrameIngestion, long_edge: u32) -> DecodeSlice {
    if let Some(decoder) = current.decoder.as_mut() {
        return match decoder.advance() {
            BoundedDecodeProgress::Working => DecodeSlice::Working,
            BoundedDecodeProgress::Complete(image) => {
                current.decoder = None;
                current.source_extent = [image.width, image.height];
                let [width, height] = frame_extent(image.width, image.height, long_edge);
                if [width, height] == current.source_extent {
                    current.image = Some(image);
                    return DecodeSlice::Working;
                }
                let source = semio_framework_pixels::RasterImage { width: image.width, height: image.height, pixels: image.data };
                match semio_framework_pixels::editing::PixelEditJob::new(source, semio_framework_pixels::editing::PixelOperation::Resize { width, height, bilinear: true }, None) {
                    Ok(resize) => {
                        current.resize = Some(resize);
                        DecodeSlice::Working
                    }
                    Err(_) => DecodeSlice::Unreadable,
                }
            }
            BoundedDecodeProgress::Failed(_) => DecodeSlice::Unreadable,
        };
    }
    let Some(resize) = current.resize.as_mut() else { return DecodeSlice::Ready };
    match resize.advance_bounded(1024, 4096) {
        Ok(progress) if !progress.done => DecodeSlice::Working,
        Ok(_) => {
            let storage = current.resize.take().expect("completed resize").into_storage();
            current.image = Some(ImageRgba8 { width: storage.output.width, height: storage.output.height, data: storage.output.pixels });
            DecodeSlice::Working
        }
        Err(_) => DecodeSlice::Unreadable,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub(super) enum Owed {
    Checkpoint,
    Complete,
    Fault,
}

#[derive(semio_framework_value::RetireOwned)]
enum RunPhase {
    Ingest { stream: usize, frame: usize, ingestion: Option<FrameIngestion> },
    Pipeline,
    DenseTrace { cursor: usize },
    Products(Box<ProductPreparation>),
    Settled(Option<Box<ProductPreparation>>),
}

impl RunPhase {
    fn settle_products(&mut self) {
        if matches!(self, Self::Products(_)) {
            let Self::Products(products) = std::mem::replace(self, Self::Settled(None)) else { unreachable!() };
            *self = Self::Settled(Some(products));
        } else if !matches!(self, Self::Settled(_)) {
            *self = Self::Settled(None);
        }
    }
}

/// 🧺️ Selected run owners retired in bounded turns through one controlled owner.
#[derive(semio_framework_value::RetireOwned)]
struct RunRemnant {
    pub(super) phase: RunPhase,
    pub(super) engine: Option<Box<ReconstructionEngine>>,
    pub(super) scene: Option<semio_framework_value::retirement::arc_custody::ArcLease<RemodelingSnapshot>>,
    pub(super) observations: Vec<EngineObservation>,
    pub(super) owed: VecDeque<Owed>,
    pub(super) reload: Option<(usize, FrameIngestion)>,
    pub(super) writer: ToolRunTickWriter,
    pub(super) base_tracks: Vec<MotionTrackSummary>,
    pub(super) stream_ids: Vec<String>,
    pub(super) frame_notes: Vec<String>,
    capture_lease: Option<semio_framework_value::retirement::arc_custody::ArcLease<RemodelingSnapshot>>,
    capture_output: Option<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture>,
    preview: Option<PreviewPublication>,
    preview_output: Option<RemodelingMutation>,
    warning: Option<CaptureWarning>,
    warning_output: Option<String>,
    pending_note: Option<(u64, usize, CaptureWarningKind)>,
    frame_validation: Option<FrameIndexAdmission>,
}

fn run_remnant_move_bytes() -> usize {
    std::mem::size_of::<RunRemnant>() + std::mem::size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<RunRemnant>>() + std::mem::size_of::<bool>()
}

/// ⏯️ The reconstruction `runJob`. Each bounded pipeline advance spends one Work unit, including
/// silent preparation and checkpoint replay. A rebuilt job replays silently to the checkpoint's decision count.
pub struct ReconstructionRunJob {
    pub(super) identity: ToolRunIdentity,
    pub(super) writer: ToolRunTickWriter,
    pub(super) scene: Option<Arc<RemodelingSnapshot>>,
    pub(super) inputs: RemodelingContentDigest,
    pub(super) engine: Option<Box<ReconstructionEngine>>,
    pub(super) phase: RunPhase,
    pub(super) observations: Vec<EngineObservation>,
    pub(super) counters: [u64; 8],
    frames_total: u64,
    fixed_centres_requested: usize,
    pub(super) frames_decided: u64,
    /// ⏳️ Dense stereo progress the last preview carried.
    dense_reported: u64,
    published_at: Option<u64>,
    pub(super) gcp_count: usize,
    /// 🛤️ The base document's tracks, which a motion run replaces only when its result differs.
    pub(super) base_tracks: Vec<MotionTrackSummary>,
    /// 🔢️ The stream ids by the ordinal the engine tracks under.
    pub(super) stream_ids: Vec<String>,
    pub(super) base_lenses: bool,
    pub(super) decisions: u64,
    replay_to: u64,
    ops_emitted: u32,
    frames_strided: u64,
    placed: Option<u64>,
    checkpoint_at: u64,
    pub(super) stage: ReconstructionRunStage,
    published_stage: Option<ReconstructionRunStage>,
    pub(super) owed: VecDeque<Owed>,
    pub(super) outbox: Outbox,
    remnant: Option<semio_framework_value::retirement::controlled::ControlledRetirement<RunRemnant>>,
    capture_lease: Option<semio_framework_value::retirement::arc_custody::ArcLease<RemodelingSnapshot>>,
    capture_copy: Option<CaptureCopy>,
    auxiliary_retirement: Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,
    frame_validation: Option<FrameIndexAdmission>,
    validated_stream: Option<usize>,
    validation_passed: Option<usize>,
    preview_requested: bool,
    preview: Option<PreviewPublication>,
    preview_output: Option<RemodelingMutation>,
    preview_published: bool,
    warning: Option<CaptureWarning>,
    warning_output: Option<String>,
    warning_size_checked: bool,
    pending_note: Option<(u64, usize, CaptureWarningKind)>,
    capture_output: Option<semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCapture>,
    pub(super) closing: bool,
    selected_owners_transferred: bool,
    /// 📨️ The released frame being decoded again for the engine.
    reload: Option<(usize, FrameIngestion)>,
    matches_traced: u64,
    still_frames: u64,
    /// ⏱️ Time spent running, the clock reading of the last turn and the highest overall percent reported.
    elapsed_us: u64,
    turned_at: Option<u64>,
    percent: u64,
    /// 🧾️ The rejected pictures the report of the run names.
    frame_notes: Vec<String>,
    pub(super) mesh_empty: bool,
    pub(super) view: ProvisionalView,
    placement_reported: bool,
    /// 🧭️ Cameras and points of the normalized reconstruction shown again so far, while that is going on.
    reframing: Option<usize>,
    depth_maps_seen: usize,
    /// 🌡️ Reads the size of the guest's linear memory; absent off wasm.
    pub(super) memory: fn() -> Option<usize>,
}

/// 📉️ Whether a run placed fewer than half of its accepted photos, which its result alone does not show.
pub(super) fn too_few_placed(placed: u64, frames: u64) -> bool {
    placed * 2 < frames
}

impl ReconstructionRunJob {
    /// 🌱️ A run over `scene`; `checkpoint` resumes it when its inputs still match, `provisional` is the
    /// ledger's provisional op count the writer continues from.
    pub fn new(identity: ToolRunIdentity, scene: Arc<RemodelingSnapshot>, checkpoint: Option<&[u8]>, provisional: u32) -> Self {
        let inputs = reconstruction_inputs(&scene);
        let mut engine = Box::new(ReconstructionEngine::new(&build_engine_params(&scene.params)));
        engine.observe();
        engine.set_fixed_centre_world_scale(scene.placement.scale);
        engine.enable_frame_reload(FRAME_RESIDENT_BYTES);
        let mut writer = ToolRunTickWriter::with_provisional_base(identity, provisional);
        let resume = checkpoint.and_then(ReconstructionRunCheckpoint::decode).filter(|checkpoint| checkpoint.inputs == inputs && checkpoint.provisional_ops <= provisional);
        match resume {
            Some(checkpoint) => writer.retract_to(checkpoint.provisional_ops),
            None if checkpoint.is_some() || provisional > 0 => {
                writer.clear_trace();
                writer.retract_to(0);
            }
            None => {}
        }
        let excluded = excluded_photos(&scene);
        let frames_total = scene.streams.iter().flat_map(|stream| &stream.frames).filter(|frame| !excluded.contains(&frame.asset_id)).count() as u64;
        let fixed_centres_requested = requested_fixed_centres(&scene);
        let gcp_count = scene.gcps.len();
        let base_tracks = scene.results.tracks.clone();
        let stream_ids = scene.streams.iter().map(|stream| stream.id.clone()).collect();
        let base_lenses = remodeling_asset(&scene, LENS_ESTIMATES_ASSET_ID).is_some();
        Self {
            identity,
            writer,
            scene: Some(scene),
            inputs,
            engine: Some(engine),
            phase: RunPhase::Ingest { stream: 0, frame: 0, ingestion: None },
            observations: Vec::new(),
            counters: [0; 8],
            frames_total,
            fixed_centres_requested,
            frames_decided: 0,
            frames_strided: 0,
            placed: None,
            dense_reported: 0,
            published_at: None,
            gcp_count,
            base_tracks,
            stream_ids,
            base_lenses,
            decisions: 0,
            replay_to: resume.map_or(0, |checkpoint| checkpoint.decisions),
            ops_emitted: 0,
            checkpoint_at: 0,
            stage: ReconstructionRunStage::Ingest,
            published_stage: None,
            owed: VecDeque::from(if resume.is_some() { Vec::new() } else { vec![Owed::Checkpoint] }),
            outbox: Outbox::default(),
            remnant: None,
            capture_lease: None,
            capture_copy: None,
            auxiliary_retirement: None,
            frame_validation: None,
            validated_stream: None,
            validation_passed: None,
            preview_requested: false,
            preview: None,
            preview_output: None,
            preview_published: false,
            warning: None,
            warning_output: None,
            warning_size_checked: false,
            pending_note: None,
            capture_output: None,
            closing: false,
            selected_owners_transferred: false,
            reload: None,
            matches_traced: 0,
            still_frames: 0,
            elapsed_us: 0,
            turned_at: None,
            percent: 0,
            frame_notes: Vec::new(),
            mesh_empty: false,
            view: ProvisionalView::default(),
            placement_reported: false,
            reframing: None,
            depth_maps_seen: 0,
            memory: semio_framework_trace::guest_linear_memory_bytes,
        }
    }

    /// 📍️ The checkpoint this job reports now.
    pub fn checkpoint(&self) -> ReconstructionRunCheckpoint {
        ReconstructionRunCheckpoint { base_revision: self.identity.base_revision, inputs: self.inputs, decisions: self.decisions, provisional_ops: self.ops_emitted }
    }

    /// 🔢️ Counter values in [`ReconstructionRunCounter::ALL`] order.
    pub fn counters(&self) -> [u64; 8] {
        self.counters
    }

    /// 📥️ Whether frames are still being read in.
    #[cfg(test)]
    pub(super) fn ingesting(&self) -> bool {
        matches!(self.phase, RunPhase::Ingest { .. })
    }

    fn live(&self) -> bool {
        self.decisions >= self.replay_to
    }

    pub(super) fn count(&mut self, counter: ReconstructionRunCounter, delta: i64) {
        let slot = &mut self.counters[usize::from(counter.index())];
        *slot = slot.saturating_add_signed(delta);
    }

    pub(super) fn step(&mut self, reason: ReconstructionRunReason, args: &[u64]) {
        self.step_with(reason, args.iter().map(|value| ToolRunStepArg::Unsigned(*value)).collect());
    }

    fn step_with(&mut self, reason: ReconstructionRunReason, args: Vec<ToolRunStepArg>) {
        if self.live() {
            let _ = self.writer.step(reason.step_kind(), self.stage.index(), reason.code(), None, &args);
        }
    }

    fn upsert(&mut self, key: u64, reason: ReconstructionRunReason, subject: ToolRunTraceSubject) {
        debug_assert!(RECONSTRUCTION_TRACED_REASONS.contains(&reason), "a traced reason reads complete without arguments");
        let subject = match (&self.scene, subject) {
            (Some(scene), ToolRunTraceSubject::Instance3d { mesh, position, rotation, scale }) => {
                let (position, rotation, scale) = placed_instance(&scene.placement, position, rotation, scale);
                ToolRunTraceSubject::Instance3d { mesh, position, rotation, scale }
            }
            (_, subject) => subject,
        };
        if self.live() {
            self.writer.upsert(key, reason.verdict(), reason.code(), subject);
        }
    }

    fn append(&mut self, op: &RemodelingMutation) -> Result<(), &'static str> {
        self.ops_emitted += 1;
        if self.ops_emitted > self.writer.provisional_len() {
            let bytes = protocol::OpBinary::encode_op(op).map_err(|_| "remodeling.reconstruction.op-encode")?;
            self.writer.append_op(bytes).map_err(|_| "remodeling.reconstruction.provisional-cap")?;
        }
        Ok(())
    }

    /// 🎯️ Completes one visible decision and owes a checkpoint every `CHECKPOINT_DECISIONS` decisions.
    fn decide(&mut self) {
        let was_live = self.live();
        self.decisions += 1;
        if was_live {
            if self.decisions - self.checkpoint_at >= CHECKPOINT_DECISIONS {
                self.checkpoint_at = self.decisions;
                self.owed.push_back(Owed::Checkpoint);
            }
        } else if self.live() {
            self.step(ReconstructionRunReason::Resuming, &[self.decisions]);
        }
    }

    fn stage_progress(&self) -> (u64, Option<u64>) {
        match &self.phase {
            RunPhase::Ingest { .. } => (self.frames_decided, Some(self.frames_total)),
            RunPhase::Pipeline => self.engine.as_ref().filter(|engine| ReconstructionRunStage::of(engine.stage()) == self.stage).map_or((0, None), |engine| engine.stage_progress()),
            RunPhase::DenseTrace { cursor } => (*cursor as u64, self.engine.as_ref().map(|engine| engine.dense_positions().len().min(RECONSTRUCTION_DENSE_TRACE_MAX) as u64)),
            RunPhase::Products(_) | RunPhase::Settled(_) => (u64::from(self.ops_emitted), None),
        }
    }

    pub(super) fn progress(&self, state: ToolRunState) -> ToolRunProgress {
        let (completed, total) = self.stage_progress();
        ToolRunProgress {
            identity: self.identity,
            sequence: 0,
            state,
            stage: self.stage.index(),
            completed: total.map_or(completed, |total| completed.min(total)),
            total,
            counters: ReconstructionRunCounter::ALL.iter().zip(self.counters).map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }).chain([ToolRunCounter { counter: RUN_ELAPSED_SECONDS_COUNTER, value: self.elapsed_us / 1_000_000 }, ToolRunCounter { counter: RUN_PERCENT_COUNTER, value: self.percent.max(overall_percent(self.stage.index(), completed, total)) }]).collect(),
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        }
    }

    /// 🧵️ Records one match verdict while the run has room for it, and says once when it has none.
    fn trace_match(&mut self, frame_a: usize, frame_b: usize, query: u32, reason: ReconstructionRunReason) {
        self.matches_traced += 1;
        if self.matches_traced <= MATCH_TRACE_MAX {
            let key = match_trace_key(frame_a, frame_b, query);
            self.upsert(key, reason, ToolRunTraceSubject::Entity { entity: key & !KEY_MATCH });
        } else if self.matches_traced == MATCH_TRACE_MAX + 1 {
            self.step(ReconstructionRunReason::MatchTraceCapped, &[MATCH_TRACE_MAX]);
        }
    }

    /// 🔭️ Turns every engine observation of the last slice into trace records, steps and counters;
    /// `true` when the slice produced visible evidence.
    pub(super) fn observe(&mut self) -> Result<bool, &'static str> {
        let mut observations = std::mem::take(&mut self.observations);
        if let Some(engine) = self.engine.as_mut() {
            engine.drain_observations(&mut observations);
        }
        let evidence = !observations.is_empty();
        let (mut triangulated, mut pruned) = (0u64, 0u64);
        let mut missing_camera_source = false;
        for observation in observations.drain(..) {
            match observation {
                EngineObservation::FeaturesExtracted { frame, keypoints } => {
                    self.count(ReconstructionRunCounter::Keypoints, keypoints as i64);
                    self.upsert(KEY_FEATURES | frame as u64, ReconstructionRunReason::FeaturesExtracted, ToolRunTraceSubject::Entity { entity: frame as u64 });
                    self.step(ReconstructionRunReason::FeaturesExtracted, &[frame as u64, keypoints as u64]);
                }
                EngineObservation::MatchAccepted { frame_a, frame_b, query, .. } => {
                    self.count(ReconstructionRunCounter::MatchesAccepted, 1);
                    self.trace_match(frame_a, frame_b, query, ReconstructionRunReason::MatchAccepted);
                }
                EngineObservation::MatchRatioRejected { frame_a, frame_b, query, .. } => {
                    self.count(ReconstructionRunCounter::MatchesRejected, 1);
                    self.trace_match(frame_a, frame_b, query, ReconstructionRunReason::MatchAmbiguous);
                }
                EngineObservation::MatchCrossCheckRejected { frame_a, frame_b, query, .. } => {
                    self.count(ReconstructionRunCounter::MatchesRejected, 1);
                    self.trace_match(frame_a, frame_b, query, ReconstructionRunReason::MatchAsymmetric);
                }
                EngineObservation::PairMatched { frame_a, frame_b, matches } => self.step(ReconstructionRunReason::PairMatched, &[frame_a as u64, frame_b as u64, matches as u64]),
                EngineObservation::PairGeometryRejected { frame_a, frame_b, dropped } => {
                    self.count(ReconstructionRunCounter::MatchesRejected, dropped as i64);
                    self.step(ReconstructionRunReason::PairGeometryRejected, &[frame_a as u64, frame_b as u64, dropped as u64]);
                }
                EngineObservation::TracksBuilt { tracks } => self.step(ReconstructionRunReason::TracksBuilt, &[tracks as u64]),
                EngineObservation::CameraRegistered { frame, pose } => {
                    self.count(ReconstructionRunCounter::Cameras, 1);
                    missing_camera_source |= self.show_camera(frame, &pose).is_err();
                    self.step(ReconstructionRunReason::CameraRegistered, &[frame as u64]);
                }
                EngineObservation::CameraRejected { frame } => {
                    self.view.cameras.remove(&frame);
                    self.upsert(camera_trace_key(frame), ReconstructionRunReason::CameraRejected, ToolRunTraceSubject::Entity { entity: frame as u64 });
                    self.step(ReconstructionRunReason::CameraRejected, &[frame as u64]);
                }
                EngineObservation::SeedPairFailed { .. } => self.step(ReconstructionRunReason::SeedPairFailed, &[]),
                EngineObservation::PointTriangulated { track, point } => {
                    triangulated += 1;
                    self.view.points.insert(track, point);
                    self.count(ReconstructionRunCounter::SparsePoints, 1);
                    self.upsert(point_trace_key(track), ReconstructionRunReason::PointsTriangulated, point_subject(point));
                }
                EngineObservation::PointPruned { track, point } => {
                    pruned += 1;
                    self.view.points.remove(&track);
                    self.count(ReconstructionRunCounter::SparsePoints, -1);
                    self.upsert(point_trace_key(track), ReconstructionRunReason::PointsPruned, point_subject(point));
                }
                EngineObservation::FrameNormalized => self.reframing = Some(0),
                EngineObservation::DepthMapEstimated { view, samples } => {
                    self.depth_maps_seen += 1;
                    self.step(ReconstructionRunReason::DepthMapEstimated, &[view as u64, samples as u64]);
                }
                EngineObservation::DenseCloudThinned { kept, consistent } => self.step(ReconstructionRunReason::DenseCloudThinned, &[kept as u64, consistent as u64]),
                EngineObservation::DenseViewsChosen { views, cameras } => self.step(ReconstructionRunReason::DenseViewsChosen, &[views as u64, cameras as u64]),
                EngineObservation::DenseCloudFused { points } => {
                    self.counters[usize::from(ReconstructionRunCounter::DensePoints.index())] = points.min(RECONSTRUCTION_DENSE_TRACE_MAX) as u64;
                    self.step(ReconstructionRunReason::DenseCloudFused, &[points as u64]);
                    if points > RECONSTRUCTION_DENSE_TRACE_MAX {
                        self.step(ReconstructionRunReason::DenseTraceCapped, &[RECONSTRUCTION_DENSE_TRACE_MAX as u64, points as u64]);
                    }
                }
                EngineObservation::MeshExtracted { vertices, triangles } => {
                    self.step(ReconstructionRunReason::MeshExtracted, &[vertices as u64, triangles as u64]);
                    if triangles == 0 {
                        self.mesh_empty = true;
                        let dense = self.engine.as_ref().map_or(0, |engine| engine.dense_positions().len());
                        self.step(ReconstructionRunReason::MeshEmpty, &[dense as u64]);
                    }
                }
                EngineObservation::LatticeChosen { cells, requested_cells } => self.step(ReconstructionRunReason::SurfaceLattice, &[u64::from(cells), u64::from(requested_cells)]),
                EngineObservation::FeaturesCapped { per_frame, requested } => self.step(ReconstructionRunReason::FeaturesCapped, &[per_frame as u64, requested as u64]),
                EngineObservation::MotionFrameTracked { frame, tracks } => self.step(ReconstructionRunReason::MotionFrameTracked, &[frame as u64, tracks as u64]),
                EngineObservation::MotionTracksClassified { tracks, moving } => self.step(ReconstructionRunReason::MotionTracksClassified, &[tracks as u64, moving as u64]),
                EngineObservation::BundleIteration { pass, iteration, error_px } => self.step_with(ReconstructionRunReason::BundleIteration, vec![ToolRunStepArg::Unsigned(pass as u64 + 1), ToolRunStepArg::Unsigned(iteration as u64), ToolRunStepArg::Float((error_px * 1000.0).round() / 1000.0)]),
            }
        }
        self.observations = observations;
        if triangulated > 0 {
            self.step(ReconstructionRunReason::PointsTriangulated, &[triangulated]);
        }
        if pruned > 0 {
            self.step(ReconstructionRunReason::PointsPruned, &[pruned]);
        }
        if missing_camera_source { return Err("remodeling.reconstruction.camera-source"); }
        Ok(evidence)
    }

    /// 📥️ One bounded ingestion slice; `Some(reason)` once a frame verdict was taken.
    pub(super) fn ingest(&mut self) -> Result<Option<(u64, u64, usize, ReconstructionRunReason)>, ()> {
        let RunPhase::Ingest { stream, frame, ingestion } = &mut self.phase else { return Err(()) };
        let scene = self.scene.as_ref().ok_or(())?;
        let stream_ordinal = u32::try_from(*stream).map_err(|_| ())?;
        let Some(current) = ingestion.as_mut() else {
            let Some(stream_ref) = scene.streams.get(*stream) else {
                self.phase = RunPhase::Pipeline;
                if self.still_frames > 0 {
                    self.step(ReconstructionRunReason::StillFramesSkipped, &[self.still_frames]);
                }
                return Ok(None);
            };
            let Some(frame_ref) = stream_ref.frames.get(*frame) else {
                *stream += 1;
                *frame = 0;
                return Ok(None);
            };
            if excluded_photos(scene).contains(&frame_ref.asset_id) {
                *frame += 1;
                return Ok(None);
            }
            let source_row = *frame;
            let index = u64::from(frame_ref.index);
            let entity = FrameCapture::entity(stream_ordinal, frame_ref.index);
            *frame += 1;
            return Ok(match frame_ingestion(scene, frame_ref) {
                Some(next) => {
                    *ingestion = Some(next);
                    None
                }
                None => Some((entity, index, source_row, ReconstructionRunReason::FrameUnreadable)),
            });
        };
        let source_row = frame.checked_sub(1).ok_or(())?;
        let index = u64::from(current.frame.index);
        let entity = FrameCapture::entity(stream_ordinal, current.frame.index);
        match advance_decode(current, working_long_edge(scene.params.ingest.downscale_long_edge_px)) {
            DecodeSlice::Working => return Ok(None),
            DecodeSlice::Ready => {}
            DecodeSlice::Unreadable => {
                *ingestion = None;
                return Ok(Some((entity, index, source_row, ReconstructionRunReason::FrameUnreadable)));
            }
        }
        if !advance_frame_sharpness(current) {
            return Ok(None);
        }
        let done = ingestion.take().expect("scored frame");
        let image = done.image.expect("decoded frame");
        let pixels = image.width as usize * image.height as usize;
        let sharpness = relative_sharpness(done.sharpness_sum, done.luma_sum, pixels);
        let engine = self.engine.as_mut().ok_or(())?;
        let stream_ref = &scene.streams[*stream];
        let mut intrinsics = stream_intrinsics(&scene.calibration, Some(stream_camera_id(stream_ref)));
        if let Some(camera) = intrinsics.as_mut().filter(|_| [image.width, image.height] != done.source_extent) {
            let sx = f64::from(image.width) / f64::from(done.source_extent[0]);
            let sy = f64::from(image.height) / f64::from(done.source_extent[1]);
            camera.fx *= sx;
            camera.fy *= sy;
            camera.skew *= sx;
            camera.cx = (camera.cx + 0.5) * sx - 0.5;
            camera.cy = (camera.cy + 0.5) * sy - 0.5;
        }
        let locked = scene.calibration.cameras.iter().any(|camera| camera.locked && camera.id == stream_camera_id(stream_ref));
        let capture = FrameCapture { stream: stream_ordinal, source_row: Some(source_row), intrinsics, locked };
        let setting = scene.params.ingest.downscale_long_edge_px;
        let [source_width, source_height] = done.source_extent;
        let reduced = (source_width.max(source_height) > MAX_FRAME_LONG_EDGE_PX && (setting == 0 || setting > MAX_FRAME_LONG_EDGE_PX)).then_some([u64::from(done.frame.index), u64::from(image.width), u64::from(image.height)]);
        let acceptance = engine.push_frame_with_sharpness(done.frame.index, image, done.frame.timestamp_ms + stream_ref.sync_offset_ms, sharpness, capture);
        apply_frame_prior(engine, scene, stream_ordinal, done.frame.index, &done.frame.asset_id, acceptance)?;
        let reason = match acceptance {
            FrameAcceptance::Accepted => ReconstructionRunReason::FrameAccepted,
            FrameAcceptance::RejectedStride | FrameAcceptance::RejectedMaxFrames => ReconstructionRunReason::FrameSkipped,
            FrameAcceptance::RejectedBlur => ReconstructionRunReason::FrameBlurred,
            FrameAcceptance::RejectedStill => ReconstructionRunReason::FrameStill,
            FrameAcceptance::ReplacedStill { replaced, .. } => {
                self.count(ReconstructionRunCounter::FramesAccepted, -1);
                self.count(ReconstructionRunCounter::FramesRejected, 1);
                self.still_frames += 1;
                let entity = FrameCapture::entity(stream_ordinal, replaced);
                self.upsert(frame_trace_key(entity), ReconstructionRunReason::FrameStill, ToolRunTraceSubject::Entity { entity });
                ReconstructionRunReason::FrameAccepted
            }
        };
        if let Some(args) = reduced {
            self.step(ReconstructionRunReason::FrameReduced, &args);
        }
        Ok(Some((entity, index, source_row, reason)))
    }

    /// 📨️ One bounded slice of decoding the released frame the engine asks for again.
    fn reload(&mut self) -> Result<(), &'static str> {
        const FAILURE: &str = "remodeling.reconstruction.reload";
        let scene = self.scene.as_ref().ok_or(FAILURE)?;
        let engine = self.engine.as_mut().ok_or(FAILURE)?;
        let Some(slot) = engine.missing_frame() else { return Ok(()) };
        if self.reload.as_ref().is_none_or(|(current, _)| *current != slot) {
            let accepted = engine.frames.get(slot).ok_or(FAILURE)?;
            let stream = scene.streams.get(accepted.capture.stream as usize).ok_or(FAILURE)?;
            let row = accepted.capture.source_row.ok_or(FAILURE)?;
            let frame = stream.frames.get(row).filter(|frame| frame.index == accepted.index).ok_or(FAILURE)?;
            self.reload = Some((slot, frame_ingestion(scene, frame).ok_or(FAILURE)?));
        }
        let (_, ingestion) = self.reload.as_mut().ok_or(FAILURE)?;
        match advance_decode(ingestion, working_long_edge(scene.params.ingest.downscale_long_edge_px)) {
            DecodeSlice::Working => Ok(()),
            DecodeSlice::Unreadable => Err(FAILURE),
            DecodeSlice::Ready => {
                let image = self.reload.take().and_then(|(_, ingestion)| ingestion.image).ok_or(FAILURE)?;
                if engine.supply_frame(slot, image) { Ok(()) } else { Err(FAILURE) }
            }
        }
    }

    /// 🟫️ Turns a finished reconstruction upright on its dominant ground plane, unless the document already places it or
    /// control points georeference it.
    fn stand_upright(&mut self) -> Result<(), &'static str> {
        let (Some(scene), Some(engine)) = (&self.scene, &self.engine) else { return Ok(()) };
        if scene.placement != Placement::default() || self.gcp_count > 0 || engine.has_fixed_centres() {
            return Ok(());
        }
        let dense = engine.dense_positions();
        let cloud: Vec<[f64; 3]> = if dense.is_empty() { self.view.points.values().copied().collect() } else { dense.iter().step_by(dense.len().div_ceil(PROVISIONAL_POINTS_MAX)).copied().collect() };
        let cameras: Vec<[f64; 3]> = self.view.cameras.values().map(|camera| camera.translation.map(f64::from)).collect();
        match automatic_ground_placement(&scene.placement, &cloud, &cameras) {
            Some(placement) => self.append(&update_placement(placement)),
            None => Ok(()),
        }
    }

    /// 📣️ Leaves how many of the run's photos were placed, and why a faulted run made no model, for its end.
    fn note_ending(&self, fault: Option<ReconstructionRunReason>) {
        let photos = self.frames_total.saturating_sub(self.still_frames + self.frames_strided);
        let placed = self.placed.unwrap_or(self.view.cameras.len() as u64).min(photos);
        let facts = self.engine.as_ref().map(|engine| engine.capture_facts());
        let refusal = fault.and_then(|reason| refusal_of(Some(reason), facts.as_ref()));
        record_run_ending(self.identity.id, RunEnding { placed, photos, refusal });
    }

    /// 🏁️ Settles a run whose products are published: complete with a mesh, faulted with the reason without one.
    pub(super) fn finish(&mut self) {
        let ops = [u64::from(self.ops_emitted)];
        if self.mesh_empty {
            self.fault(ReconstructionRunReason::ResultWithoutMesh, &ops);
            return;
        }
        self.step(ReconstructionRunReason::ResultReady, &ops);
        self.note_ending(None);
        self.phase.settle_products();
        self.owed.push_back(Owed::Checkpoint);
        self.owed.push_back(Owed::Complete);
    }

    fn fault(&mut self, reason: ReconstructionRunReason, args: &[u64]) {
        self.replay_to = self.replay_to.min(self.decisions);
        self.step(reason, args);
        self.note_ending(Some(reason));
        self.phase.settle_products();
        self.owed.push_back(Owed::Fault);
    }

    /// 🦶️ One bounded unit of the current phase; `true` when it completed a decision.
    pub(super) fn advance(&mut self) -> Result<bool, &'static str> {
        if let Some(bytes) = self.past_memory_ceiling() {
            self.fault(ReconstructionRunReason::MemoryCeiling, &[bytes as u64 >> 20, semio_framework_trace::guest_linear_memory_grant_bytes() as u64 >> 20]);
            return Ok(true);
        }
        match self.phase {
            RunPhase::Ingest { .. } => self.advance_ingest(),
            RunPhase::Pipeline => self.advance_pipeline(),
            RunPhase::DenseTrace { cursor } => self.advance_dense(cursor),
            RunPhase::Products(_) => Ok(false),
            RunPhase::Settled(_) => Ok(false),
        }
    }

    /// 🛑️ The linear memory in use once it has reached the refusal share of the grant, past which a guest does no
    /// further unbounded work: the run ends with its reason while the worker can still say it.
    fn past_memory_ceiling(&self) -> Option<usize> {
        if matches!(self.phase, RunPhase::Settled(_)) {
            return None;
        }
        (self.memory)().filter(|bytes| *bytes >= semio_framework_trace::guest_linear_memory_refusal_ceiling_bytes())
    }

    fn advance_ingest(&mut self) -> Result<bool, &'static str> {
        let result = self.ingest();
        if matches!(self.phase, RunPhase::Pipeline) && self.engine.as_ref().is_some_and(|engine| engine.unsupported_fixed_rotations() || engine.fixed_centre_count() != self.fixed_centres_requested) {
            self.fault(ReconstructionRunReason::FixedPosesUnsupported, &[]);
            return Ok(true);
        }
        match result {
            Ok(Some((entity, frame, source_row, reason))) => {
                self.frames_decided += 1;
                self.frames_strided += u64::from(reason == ReconstructionRunReason::FrameSkipped);
                let note = match reason {
                    ReconstructionRunReason::FrameBlurred => Some(CaptureWarningKind::Blurred),
                    ReconstructionRunReason::FrameUnreadable => Some(CaptureWarningKind::Unreadable),
                    _ => None,
                };
                if let Some(kind) = note.filter(|_| self.frame_notes.len() < REMODELING_FRAME_NOTES_MAX) {
                    self.pending_note = Some((entity, source_row, kind));
                }
                let counter = if reason == ReconstructionRunReason::FrameAccepted { ReconstructionRunCounter::FramesAccepted } else { ReconstructionRunCounter::FramesRejected };
                self.count(counter, 1);
                self.upsert(frame_trace_key(entity), reason, ToolRunTraceSubject::Entity { entity });
                if reason == ReconstructionRunReason::FrameStill {
                    self.still_frames += 1;
                } else {
                    self.step(reason, &[frame]);
                }
                Ok(true)
            }
            Ok(None) => Ok(false),
            Err(()) => Err("remodeling.reconstruction.ingest"),
        }
    }

    fn advance_pipeline(&mut self) -> Result<bool, &'static str> {
        if self.engine.as_ref().is_some_and(|engine| engine.missing_frame().is_some()) {
            self.reload()?;
            return Ok(false);
        }
        let engine = self.engine.as_mut().ok_or("remodeling.reconstruction.engine")?;
        if self.reframing.is_some() {
            return self.reframe();
        }
        let ran = engine.stage();
        let status = engine.advance_with(1, &mut HostHelpers);
        if ran != EngineStage::Failed {
            self.stage = self.stage.max(ReconstructionRunStage::of(ran));
        }
        let shown = self.depth_maps_seen;
        let evidence = self.observe()?;
        if self.depth_maps_seen > shown {
            self.publish_dense()?;
        }
        if !self.placement_reported && self.stage > ReconstructionRunStage::Bundle && !matches!(status, EngineStatus::Failed(_)) {
            self.placement_reported = true;
            let (placed, frames) = (self.view.cameras.len() as u64, self.counters[usize::from(ReconstructionRunCounter::FramesAccepted.index())]);
            if too_few_placed(placed, frames) {
                self.step(ReconstructionRunReason::FewCamerasPlaced, &[placed, frames]);
            }
        }
        if self.view.due(self.stage >= ReconstructionRunStage::Dense) {
            self.preview_requested = true;
        }
        match status {
            EngineStatus::Working { .. } => Ok(evidence),
            EngineStatus::Done => {
                self.stage = self.stage.max(ReconstructionRunStage::Fusion);
                self.phase = RunPhase::DenseTrace { cursor: 0 };
                Ok(evidence)
            }
            EngineStatus::Failed(message) => {
                if message == semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::FIXED_POSE_CONSTRAINTS_UNSATISFIED {
                    self.fault(ReconstructionRunReason::FixedPosesUnsupported, &[]);
                    return Ok(true);
                }
                let accepted = self.counters[usize::from(ReconstructionRunCounter::FramesAccepted.index())];
                let (unusable, dense, unplaced) = self.engine.as_ref().map_or((None, 0, false), |engine| (engine.unusable_frame(), engine.dense_positions().len() as u64, engine.placed_no_camera()));
                let capacity = self.engine.as_ref().map_or(u64::MAX, |engine| engine.capture_capacity() as u64);
                let short = self.engine.as_ref().and_then(|engine| engine.memory_shortage());
                if let Some(bytes) = short {
                    self.fault(ReconstructionRunReason::NotEnoughMemory, &[bytes.div_ceil(1 << 20) as u64]);
                } else if accepted < 2 {
                    self.fault(ReconstructionRunReason::TooFewFrames, &[accepted]);
                } else if accepted > capacity {
                    self.fault(ReconstructionRunReason::TooManyFrames, &[accepted, capacity]);
                } else if let Some(frame) = unusable {
                    self.fault(ReconstructionRunReason::FrameUnusable, &[u64::from(frame)]);
                } else if unplaced || dense == 0 {
                    self.fault(ReconstructionRunReason::NoCameraRegistered, &[accepted]);
                } else if matches!(self.stage, ReconstructionRunStage::Surface | ReconstructionRunStage::Texturing) {
                    self.fault(ReconstructionRunReason::SurfaceFailed, &[dense]);
                } else {
                    self.fault(ReconstructionRunReason::PipelineFailed, &[u64::from(self.stage.index()) + 1]);
                }
                Ok(true)
            }
        }
    }

    fn show_camera(&mut self, frame: usize, pose: &remodeling_camera::CameraPose) -> Result<(), &'static str> {
        let source = self.engine.as_ref().and_then(|engine| engine.frames.get(frame)).ok_or("remodeling.reconstruction.camera-source")?;
        let entity = FrameCapture::entity(source.capture.stream, source.index);
        let source_row = source.capture.source_row.ok_or("remodeling.reconstruction.camera-source")?;
        let (rotation_wxyz, translation) = camera_pose_components(pose);
        self.view.cameras.insert(frame, ProvisionalCamera { entity, source_row, rotation_wxyz, translation });
        let [w, x, y, z] = rotation_wxyz;
        self.upsert(camera_trace_key(frame), ReconstructionRunReason::CameraRegistered, ToolRunTraceSubject::Instance3d { mesh: RECONSTRUCTION_TRACE_CAMERA_MESH, position: translation, rotation: [x, y, z, w], scale: RECONSTRUCTION_TRACE_CAMERA_SCALE });
        Ok(())
    }

    /// 🧭️ Shows one batch of the normalized cameras and points in place of the ones shown while the run solved them, and
    /// publishes the view once all are.
    fn reframe(&mut self) -> Result<bool, &'static str> {
        let cursor = self.reframing.unwrap_or(0);
        let engine = self.engine.as_ref().ok_or("remodeling.reconstruction.engine")?;
        let (cameras, points) = engine.reconstruction_extent();
        let end = (cursor + RECONSTRUCTION_DENSE_TRACE_BATCH).min(cameras + points);
        let shown: Vec<_> = (cursor..end.min(cameras)).filter_map(|index| engine.reconstruction_camera(index)).collect();
        let placed: Vec<_> = (cursor.max(cameras)..end).filter_map(|index| engine.reconstruction_point(index - cameras)).collect();
        if cursor == 0 {
            self.view.cameras.clear();
            self.view.points.clear();
        }
        let mut missing_camera_source = false;
        for (frame, pose) in shown {
            missing_camera_source |= self.show_camera(frame, &pose).is_err();
        }
        for (track, point) in placed {
            self.view.points.insert(track, point);
            self.upsert(point_trace_key(track), ReconstructionRunReason::PointsTriangulated, point_subject(point));
        }
        if missing_camera_source { return Err("remodeling.reconstruction.camera-source"); }
        self.reframing = (end < cameras + points).then_some(end);
        if self.reframing.is_none() {
            self.preview_requested = true;
        }
        Ok(true)
    }

    /// 🌫️ Counts the preview sample of the finished depth maps and publishes it.
    fn publish_dense(&mut self) -> Result<(), &'static str> {
        let Some(engine) = self.engine.as_ref() else { return Ok(()) };
        let (points, views) = (engine.dense_preview_points(), engine.dense_camera_indices.len());
        self.counters[usize::from(ReconstructionRunCounter::DensePoints.index())] = points.len() as u64;
        if points.is_empty() || !ProvisionalView::dense_due(self.depth_maps_seen, views) {
            return Ok(());
        }
        let op = ProvisionalView::dense_mutation(points);
        self.append(&op)?;
        self.owed.push_back(Owed::Checkpoint);
        Ok(())
    }

    fn advance_dense(&mut self, cursor: usize) -> Result<bool, &'static str> {
        let engine = self.engine.as_ref().ok_or("remodeling.reconstruction.engine")?;
        let total = engine.dense_positions().len().min(RECONSTRUCTION_DENSE_TRACE_MAX);
        if cursor >= total {
            self.stage = ReconstructionRunStage::Products;
            let products = ProductPreparation::new(self.gcp_count, std::mem::take(&mut self.base_tracks), std::mem::take(&mut self.stream_ids), self.base_lenses, std::mem::take(&mut self.frame_notes));
            self.phase = RunPhase::Products(Box::new(products));
            return Ok(false);
        }
        let end = (cursor + RECONSTRUCTION_DENSE_TRACE_BATCH).min(total);
        let batch: Vec<[f64; 3]> = engine.dense_positions()[cursor..end].to_vec();
        self.phase = RunPhase::DenseTrace { cursor: end };
        for (offset, point) in batch.into_iter().enumerate() {
            self.upsert(KEY_DENSE | (cursor + offset) as u64, ReconstructionRunReason::DenseCloudFused, point_subject(point));
        }
        Ok(true)
    }

    fn advance_stream_validation(&mut self, stream_index: usize, cx: &mut StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, RetirementDemand};
        if self.validation_passed == Some(stream_index) {
            if let Some(ticket) = self.auxiliary_retirement.as_ref() {
                let demand = semio_framework_value::factory_ticket_demands(ticket, 4096)?;
                if cx.retained_work_can_enter(demand) && cx.fuel_remaining() >= ticket.next_computational_work(4096)?.max(1) {
                    semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(&mut self.auxiliary_retirement, 4096, effect))?;
                }
                return Ok(());
            }
            if self.frame_validation.is_some() {
                let demand = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(self.frame_validation.as_ref().expect("frame validation retained"))?;
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(()); }
                if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                    let turn = semio_framework_value::retirement::admit_owned_retirement(&mut self.frame_validation, effect);
                    RetainedWorkOutcome { result: turn.result.map(|value| match value { Some((owner, progress)) => { self.auxiliary_retirement = Some(owner); RetainedCloneStep::Progress(progress) }, None => RetainedCloneStep::Progress(Default::default()) }), work: turn.work }
                })? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
                return Ok(());
            }
            let bytes = 2 * std::mem::size_of::<Option<usize>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(()); }
            if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.validated_stream = Some(stream_index); self.validation_passed = None;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
            })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
            return Ok(());
        }
        if self.frame_validation.is_none() {
            let demand = FrameIndexAdmission::admit_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < FrameIndexAdmission::admit_work_demand() { return Ok(()); }
            let stream = self.scene.as_ref().and_then(|scene| scene.streams.get(stream_index)).ok_or_else(|| ValueError::invariant("frame validation source is absent"))?;
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| FrameIndexAdmission::admit(stream, &mut self.frame_validation, effect))? {
                let admitted = turn.result.as_ref().is_ok_and(Option::is_some);
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work: turn.work })?;
                if admitted { self.step(ReconstructionRunReason::ValidatingFrameIndices, &[]); }
            }
            return Ok(());
        }
        let owner = self.frame_validation.as_mut().expect("frame validation retained");
        if owner.complete() {
            if owner.duplicate().is_some() {
                if cx.fuel_remaining() == 0 { return Ok(()); }
                cx.consume_fuel(1);
                self.fault(ReconstructionRunReason::DuplicateFrameIndices, &[]);
                return Ok(());
            }
            let bytes = std::mem::size_of::<Option<usize>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(()); }
            if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.validation_passed = Some(stream_index);
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
            })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
            return Ok(());
        }
        let (demand, work) = owner.next_demand()?;
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
        let stream = self.scene.as_ref().and_then(|scene| scene.streams.get(stream_index)).ok_or_else(|| ValueError::invariant("frame validation source is absent"))?;
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.step(stream, effect))? {
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|(_, p)| RetainedCloneStep::Progress(p)), work: turn.work })?;
        }
        Ok(())
    }

    fn advance_capture(&mut self, entity: u64, source_row: usize, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, RetirementDemand};
        use semio_framework_value::retirement::arc_custody::ArcLease;
        if self.capture_copy.is_none() {
            if self.capture_lease.is_none() {
                let bytes = std::mem::size_of::<Option<ArcLease<RemodelingSnapshot>>>();
                let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(false); }
                let scene = self.scene.as_ref().ok_or_else(|| ValueError::invariant("capture source snapshot is absent"))?;
                if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.capture_lease = Some(ArcLease::new(Arc::clone(scene)));
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
                })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
                return Ok(false);
            }
            let demand = CaptureCopy::admit_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < CaptureCopy::admit_work_demand() { return Ok(false); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| CaptureCopy::admit(semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX, &mut self.capture_lease, &mut self.capture_copy, effect))? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
            return Ok(false);
        }
        if self.capture_copy.as_ref().is_some_and(CaptureCopy::source_too_large) {
            if cx.fuel_remaining() == 0 { return Ok(false); }
            cx.consume_fuel(1); self.fault(ReconstructionRunReason::OutputTooLarge, &[]); return Ok(false);
        }
        if self.capture_copy.as_ref().is_some_and(CaptureCopy::source_missing) {
            if cx.fuel_remaining() == 0 { return Ok(false); }
            cx.consume_fuel(1);
            self.fault(ReconstructionRunReason::PipelineFailed, &[u64::from(self.stage.index()) + 1]);
            return Ok(false);
        }
        let owner = self.capture_copy.as_mut().expect("capture owner retained");
        if self.capture_output.is_none() && owner.idle() {
            let demand = CaptureCopy::begin_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < CaptureCopy::begin_work_demand() { return Ok(false); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.begin(entity, source_row, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work: turn.work })?;
            }
            return Ok(false);
        }
        if self.capture_output.is_none() && !owner.output_ready() {
            let body = cx.retained_grant().maximum_copy_bytes.min(4096);
            let (demand, work) = owner.next_demand(body, cx.fuel_remaining())?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(false); }
            if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
                let before = effect.performed_boundary();
                let result = owner.step(body, effect);
                let worked = effect.performed_since(before)?;
                result.map(|_| RetainedCloneStep::Progress(if worked == 0 { Default::default() } else { owner.progress() }))
            })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
            return Ok(false);
        }
        if self.capture_output.is_none() {
            let demand = CaptureCopy::take_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < CaptureCopy::take_work_demand() { return Ok(false); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.take(&mut self.capture_output, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work: turn.work })?;
            }
            return Ok(false);
        }
        Ok(true)
    }

    fn advance_preview_retirement(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::RetainedWorkOutcome;
        if let Some(ticket) = self.auxiliary_retirement.as_ref() {
            let demand = semio_framework_value::factory_ticket_demands(ticket, 4096)?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < ticket.next_computational_work(4096)?.max(1) { return Ok(false); }
            semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(&mut self.auxiliary_retirement, 4096, effect))?;
            return Ok(false);
        }
        if self.preview_output.is_none() { return Ok(true); }
        let demand = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(self.preview_output.as_ref().expect("preview output retained"))?;
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(false); }
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
            let turn = semio_framework_value::retirement::admit_owned_retirement(&mut self.preview_output, effect);
            let result = turn.result.map(|value| match value { Some((owner, progress)) => { self.auxiliary_retirement = Some(owner); RetainedCloneStep::Progress(progress) }, None => RetainedCloneStep::Progress(Default::default()) });
            RetainedWorkOutcome { result, work: turn.work }
        })? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
        Ok(false)
    }

    fn advance_preview(&mut self, cx: &mut StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, RetirementDemand};
        if self.preview_published {
            if !self.advance_preview_retirement(cx)? { return Ok(()); }
            let op = self.view.points_mutation();
            self.append(&op).map_err(ValueError::invariant)?;
            self.owed.push_back(Owed::Checkpoint);
            self.preview_published = false;
            self.preview_requested = false;
            return Ok(());
        }
        if self.preview.is_none() && self.preview_output.is_none() {
            let demand = PreviewPublication::admit_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < PreviewPublication::admit_work_demand() { return Ok(()); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| PreviewPublication::admit(&self.view, &mut self.preview, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work: turn.work })?;
            }
            return Ok(());
        }
        if let Some(camera) = self.preview.as_ref().and_then(PreviewPublication::pending_camera) {
            if !self.advance_capture(camera.entity, camera.source_row, cx)? { return Ok(()); }
            let owner = self.preview.as_mut().expect("preview owner retained");
            let (demand, work) = owner.accept_demand()?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.accept(camera.entity, &mut self.capture_output, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|(_, p)| RetainedCloneStep::Progress(p)), work: turn.work })?;
            }
            return Ok(());
        }
        if let Some(owner) = self.preview.as_mut() {
            if self.preview_output.is_none() && !owner.output_ready() {
                let (demand, work) = owner.advance_demand()?;
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
                if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.advance(&self.view, effect))? {
                    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|(_, p)| RetainedCloneStep::Progress(p)), work: turn.work })?;
                }
                return Ok(());
            }
            if self.preview_output.is_none() {
                let demand = PreviewPublication::take_demand();
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < PreviewPublication::take_work_demand() { return Ok(()); }
                if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.take(&mut self.preview_output, effect))? {
                    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work: turn.work })?;
                }
                return Ok(());
            }
            let bytes = std::mem::size_of::<Option<PreviewPublication>>();
            let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(()); }
            if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
                if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                self.preview = None;
                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
            })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
            return Ok(());
        }
        self.ops_emitted += 1;
        if self.ops_emitted > self.writer.provisional_len() {
            let op = self.preview_output.as_ref().ok_or_else(|| ValueError::invariant("preview output is absent"))?;
            let bytes = protocol::OpBinary::encode_op(op).map_err(|_| ValueError::invariant("remodeling.reconstruction.op-encode"))?;
            self.writer.append_op(bytes).map_err(|_| ValueError::invariant("remodeling.reconstruction.provisional-cap"))?;
        }
        self.preview_published = true;
        Ok(())
    }

    fn advance_warning_capture_retirement(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::RetainedWorkOutcome;
        if let Some(ticket) = self.auxiliary_retirement.as_ref() {
            let demand = semio_framework_value::factory_ticket_demands(ticket, 4096)?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < ticket.next_computational_work(4096)?.max(1) { return Ok(false); }
            semio_framework_job::close_original_effect_step(cx, demand, |effect| semio_framework_value::close_factory_ticket(&mut self.auxiliary_retirement, 4096, effect))?;
            return Ok(false);
        }
        if self.capture_output.is_none() { return Ok(true); }
        let demand = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(self.capture_output.as_ref().expect("warning capture retained"))?;
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(false); }
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
            let turn = semio_framework_value::retirement::admit_owned_retirement(&mut self.capture_output, effect);
            let result = turn.result.map(|value| match value { Some((owner, progress)) => { self.auxiliary_retirement = Some(owner); RetainedCloneStep::Progress(progress) }, None => RetainedCloneStep::Progress(Default::default()) });
            RetainedWorkOutcome { result, work: turn.work }
        })? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
        Ok(false)
    }

    fn advance_warning(&mut self, entity: u64, source_row: usize, kind: CaptureWarningKind, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, RetirementDemand};
        if self.warning_output.is_some() {
            if self.warning.is_some() {
                let bytes = std::mem::size_of::<Option<CaptureWarning>>();
                let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(false); }
                if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    self.warning = None;
                    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
                })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
                return Ok(false);
            }
            return self.advance_warning_capture_retirement(cx);
        }
        if self.warning.is_none() {
            if !self.advance_capture(entity, source_row, cx)? { return Ok(false); }
            if !self.warning_size_checked {
                let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
                if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 33 { return Ok(false); }
                if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| -> Result<(bool, RetainedCloneProgress), ValueError> {
                    let capture = self.capture_output.as_ref().ok_or_else(|| ValueError::invariant("warning capture is absent"))?;
                    if !effect.performed(32)? { return Ok((false, Default::default())); }
                    let kind_bytes = match kind { CaptureWarningKind::Blurred => FRAME_BLURRED.len(), CaptureWarningKind::Unreadable => FRAME_UNREADABLE.len(), CaptureWarningKind::Unplaced => FRAME_UNPLACED.len() };
                    let decimal = |n: usize| n.checked_ilog10().unwrap_or(0) as usize + 1;
                    let total = kind_bytes.checked_add(4).and_then(|n| n.checked_add(decimal(capture.stream_id.len()))).and_then(|n| n.checked_add(capture.stream_id.len())).and_then(|n| n.checked_add(decimal(capture.frame_index as usize))).and_then(|n| n.checked_add(capture.asset_id.len()));
                    let too_large = total.is_none_or(|n| n > semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX);
                    self.warning_size_checked = !too_large;
                    Ok((too_large, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() }))
                })? {
                    let too_large = result.as_ref().is_ok_and(|(too_large, _)| *too_large);
                    semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: result.map(|(_, progress)| RetainedCloneStep::Progress(progress)), work })?;
                    if too_large { cx.consume_fuel(1); self.fault(ReconstructionRunReason::OutputTooLarge, &[]); }
                }
                return Ok(false);
            }
            let demand = CaptureWarning::admit_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < CaptureWarning::admit_work_demand() { return Ok(false); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| CaptureWarning::admit(kind, &mut self.capture_output, &mut self.warning, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work: turn.work })?;
            }
            return Ok(false);
        }
        let owner = self.warning.as_mut().expect("warning formatter retained");
        if !owner.output_ready() {
            let body = cx.retained_grant().maximum_copy_bytes.min(4096);
            let (demand, work) = owner.next_demand(body, cx.fuel_remaining())?;
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(false); }
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.step(body, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|(_, p)| RetainedCloneStep::Progress(p)), work: turn.work })?;
            }
            return Ok(false);
        }
        let demand = CaptureWarning::take_demand();
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < CaptureWarning::take_work_demand() { return Ok(false); }
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| owner.take(&mut self.warning_output, &mut self.capture_output, effect))? {
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|p| RetainedCloneStep::Progress(p.unwrap_or_default())), work: turn.work })?;
        }
        Ok(false)
    }

    fn advance_unplaced_warning(&mut self, entity: u64, source_row: usize, cx: &mut StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::RetainedWorkOutcome;
        if !self.advance_warning(entity, source_row, CaptureWarningKind::Unplaced, cx)? { return Ok(()); }
        let RunPhase::Products(product) = &mut self.phase else { return Err(ValueError::invariant("quality warning product is absent").into()) };
        let (mut demand, work) = product.warning_accept_demand()?;
        demand.copy_bytes = demand.copy_bytes.checked_add(std::mem::size_of::<bool>()).ok_or_else(|| ValueError::invariant("warning placement quote overflow"))?;
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
            let turn = product.accept_warning(entity, &mut self.warning_output, effect);
            RetainedWorkOutcome { result: turn.result.map(|p| match p { Some(mut progress) => { self.warning_size_checked = false; progress.copied_bytes += std::mem::size_of::<bool>(); RetainedCloneStep::Progress(progress) }, None => RetainedCloneStep::Progress(Default::default()) }), work: turn.work }
        })? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
        Ok(())
    }

    fn advance_ingest_warning(&mut self, entity: u64, source_row: usize, kind: CaptureWarningKind, cx: &mut StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, RetirementDemand};
        if !self.advance_warning(entity, source_row, kind, cx)? { return Ok(()); }
        let size = std::mem::size_of::<String>();
        let grow = self.frame_notes.len() == self.frame_notes.capacity();
        let capacity = if grow { self.frame_notes.len().checked_add(1).and_then(|n| n.checked_mul(size)).ok_or_else(|| ValueError::invariant("frame warnings exceed addressable size"))? } else { 0 };
        let release = if grow { self.frame_notes.capacity().saturating_mul(size) } else { 0 };
        let copy = std::mem::size_of::<Option<String>>() + size + std::mem::size_of::<Option<(u64, usize, CaptureWarningKind)>>() + std::mem::size_of::<bool>() + if grow { self.frame_notes.len().saturating_mul(size) } else { 0 };
        let demand = RetirementDemand { copy_bytes: copy, capacity_bytes: capacity, release_bytes: release, depth: 1 };
        let work = 1 + if grow { self.frame_notes.len() as u64 } else { 0 };
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
        if let Some((result, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| {
            if self.pending_note != Some((entity, source_row, kind)) || self.warning_output.is_none() { return Err(ValueError::invariant("frame warning source changed")); }
            if capacity > 0 && effect.actual().is_some() { return Err(ValueError::invariant("frame warning allocation marker is occupied")); }
            if !effect.performed(work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            if capacity > 0 {
                *effect.actual() = Some(0);
                self.frame_notes.try_reserve_exact(1).map_err(|_| ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed, "frame warning directory allocation failed").with_retained_progress(progress))?;
                let actual = self.frame_notes.capacity().saturating_mul(size);
                *effect.actual() = Some(actual); progress.retained_capacity_bytes = actual; progress.released_bytes = release;
                if actual > capacity { return Err(ValueError::invariant("frame warning directory exceeded its quote").with_retained_progress(progress)); }
            }
            self.frame_notes.push(self.warning_output.take().expect("frame warning retained"));
            self.pending_note = None; self.warning_size_checked = false;
            Ok(RetainedCloneStep::Progress(progress))
        })? { semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; }
        Ok(())
    }

    fn advance_terminal_camera(&mut self, camera: TerminalCamera, cx: &mut StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::RetainedWorkOutcome;
        let pending = match &self.phase { RunPhase::Products(product) => product.pending_camera(), _ => None };
        if pending.is_none() {
            let demand = ProductPreparation::camera_begin_demand();
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < 1 { return Ok(()); }
            let (RunPhase::Products(product), Some(engine)) = (&mut self.phase, self.engine.as_ref()) else { return Err(ValueError::invariant("terminal camera product is absent").into()) };
            if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| product.begin_camera(engine, camera, effect))? {
                semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())), work: turn.work })?;
            }
            return Ok(());
        }
        if pending.is_none_or(|selected| selected.entity != camera.entity) { return Err(ValueError::invariant("terminal camera candidate changed").into()); }
        if !self.advance_capture(camera.entity, camera.source_row, cx)? { return Ok(()); }
        let total = self.engine.as_ref().ok_or_else(|| ValueError::invariant("terminal camera engine is absent"))?.reconstruction_extent().0;
        let RunPhase::Products(product) = &mut self.phase else { return Err(ValueError::invariant("terminal camera product is absent").into()) };
        let (demand, work) = product.camera_accept_demand(total)?;
        if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() < work { return Ok(()); }
        if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| product.accept_camera(camera.entity, &mut self.capture_output, total, effect))? {
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result.map(|(_, progress)| RetainedCloneStep::Progress(progress)), work: turn.work })?;
        }
        Ok(())
    }

    fn advance_products(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let (RunPhase::Products(preparation), Some(engine)) = (&mut self.phase, self.engine.as_mut()) else { return Err(ValueError::invariant("remodeling.reconstruction.products").into()) };
        if preparation.camera_count_pending(engine).is_some_and(|count| count > semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / CAMERA_POSE_WIRE_FLOOR) {
            self.fault(ReconstructionRunReason::OutputTooLarge, &[]);
            return Ok(true);
        }
        match preparation.advance(engine) {
            ProductYield::Camera(camera) => { self.advance_terminal_camera(camera, cx)?; Ok(false) }
            ProductYield::WarningScan => {
                let demand = ProductPreparation::warning_scan_demand();
                if cx.retained_work_can_enter(demand) && cx.fuel_remaining() >= 1 {
                    let (RunPhase::Products(product), Some(engine)) = (&mut self.phase, self.engine.as_ref()) else { return Err(ValueError::invariant("quality warning product is absent").into()) };
                    if let Some((turn, _)) = cx.with_original_effect(cx.retained_grant(), |_, effect| product.scan_warning(engine, effect))? { semio_framework_job::receive_original_retained_work(cx, turn)?; }
                }
                Ok(false)
            }
            ProductYield::Warning(entity, source_row) => { self.advance_unplaced_warning(entity, source_row, cx)?; Ok(false) }
            ProductYield::Working => Ok(false),
            ProductYield::Step(code, args) => {
                let reason = ReconstructionRunReason::from_code(code).ok_or_else(|| ValueError::invariant("product step reason is invalid"))?;
                self.step(reason, &args);
                Ok(false)
            }
            ProductYield::Op(op) => {
                if let RemodelingMutation::CommitReconstruction(commit) = &op {
                    self.placed = commit.trajectory.as_ref().map(|trajectory| trajectory.poses.len() as u64);
                    self.stand_upright().map_err(ValueError::invariant)?;
                }
                self.append(&op).map_err(ValueError::invariant)?;
                self.owed.push_back(Owed::Checkpoint);
                Ok(true)
            }
            ProductYield::Failed(code) => {
                let reason = ReconstructionRunReason::from_code(code).ok_or_else(|| ValueError::invariant("product failure reason is invalid"))?;
                self.fault(reason, &[]);
                Ok(true)
            }
            ProductYield::Done => {
                self.finish();
                Ok(true)
            }
        }
    }

    /// ⏲️ Whether a preview may cross now: the tick is full, or the interval has passed since the last one, or there is no clock.
    fn preview_due(&self, now: Option<u64>) -> bool {
        self.writer.pending_bytes() >= TICK_FLUSH_BYTES || now.zip(self.published_at).is_none_or(|(now, at)| now.saturating_sub(at) >= PREVIEW_INTERVAL_US)
    }

    /// 📣️ Publishes the first unit of every stage and counted dense or fusion progress. The turn
    /// ends there and the run stays cancellable.
    fn report_moved_progress(&mut self, now: Option<u64>) -> bool {
        let entered = self.published_stage != Some(self.stage);
        let engine = self.engine.as_ref().map(|engine| engine.stage());
        let completed = self.stage_progress().0;
        if !progress_report_due(self.stage, engine, entered, completed, self.dense_reported, self.preview_due(now)) {
            return false;
        }
        self.published_stage = Some(self.stage);
        self.dense_reported = completed;
        self.hold_percent();
        self.writer.progress(self.progress(ToolRunState::Running));
        true
    }

    fn hold_percent(&mut self) {
        let (completed, total) = self.stage_progress();
        self.percent = self.percent.max(overall_percent(self.stage.index(), completed, total));
    }

    fn begin_preview(&mut self, state: ToolRunState, now: Option<u64>) -> bool {
        if self.writer.is_empty() || !self.live() {
            return false;
        }
        self.hold_percent();
        self.writer.progress(self.progress(state));
        let Some(tick) = self.writer.finish() else { return false };
        let Ok(bytes) = tick.encode() else {
            self.owed.clear();
            self.fault(ReconstructionRunReason::PipelineFailed, &[u64::from(self.stage.index()) + 1]);
            return true;
        };
        self.outbox.begin(JobPublicationKind::Preview, bytes);
        self.published_at = now;
        self.published_stage = Some(self.stage);
        true
    }

    fn settle<'a>(&'a mut self, cx: &mut StepContext<'_>, owed: Owed) -> Result<Option<JobOutcomeBorrow<'a>>, ValueError> {
        match owed {
            Owed::Checkpoint => {
                self.owed.pop_front();
                self.outbox.begin(JobPublicationKind::Checkpoint { applied_progress: self.decisions }, self.checkpoint().encode().to_vec());
                cx.consume_fuel(1);
                Ok(None)
            }
            Owed::Complete => {
                let outcome = JobOutcomeBorrow::admit_complete(cx, None, None)?;
                if outcome.is_some() {
                    self.owed.pop_front();
                }
                Ok(outcome)
            }
            Owed::Fault => {
                self.owed.pop_front();
                self.outbox.begin(JobPublicationKind::Fault, Vec::new());
                cx.consume_fuel(1);
                Ok(None)
            }
        }
    }
}

fn progress_report_due(stage: ReconstructionRunStage, engine: Option<EngineStage>, entered: bool, completed: u64, previous: u64, due: bool) -> bool {
    entered || (matches!((stage, engine), (ReconstructionRunStage::Dense, Some(EngineStage::DenseStereo)) | (ReconstructionRunStage::Fusion, Some(EngineStage::FusingVolume))) && completed != previous && due)
}

impl ReconstructionRunJob {
    /// 🪜️ The step body; its value refusals are lifted into the original failure at the trait boundary. A unit takes up to
    /// milliseconds, so the step clock is read afresh after each one instead of answering from a stride of earlier reads.
    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
        }
        match self.outbox.phase(cx)? {
            OutboxPhase::Building => return self.outbox.advance(cx),
            OutboxPhase::Delivered | OutboxPhase::Retiring => {
                self.outbox.retire_step(cx)?;
                return Ok(None);
            }
            OutboxPhase::Idle => {}
        }
        let turned = cx.now_us();
        if let (Some(now), Some(before)) = (turned, self.turned_at) {
            self.elapsed_us += now.saturating_sub(before).min(RUN_TURN_GAP_MAX_US);
        }
        self.turned_at = turned.or(self.turned_at);
        let mut advanced = false;
        loop {
            if cx.is_cancelled() {
                return JobOutcomeBorrow::admit_cancelled(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            if cx.fuel_exhausted() {
                return Ok(None);
            }
            let terminal = self.owed.iter().any(|owed| matches!(owed, Owed::Complete | Owed::Fault));
            if !self.owed.is_empty() && (self.live() || terminal) {
                if cx.deadline_exceeded() {
                    return Ok(None);
                }
                let state = if self.owed.contains(&Owed::Complete) { ToolRunState::Complete } else { ToolRunState::Running };
                if self.begin_preview(state, cx.now_us()) {
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                let owed = *self.owed.front().expect("owed outcome");
                return self.settle(cx, owed).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            if !self.live() {
                self.owed.clear();
            }
            let now = cx.now_us();
            let carried_preview = !advanced && self.live() && !self.writer.is_empty() && (self.published_stage != Some(self.stage) || self.preview_due(now));
            let waiting = self.engine.as_ref().is_some_and(|engine| engine.waiting_for_helpers());
            let reached_limit = advanced && (waiting || cx.deadline_exceeded() || (self.live() && self.writer.pending_bytes() >= TICK_FLUSH_BYTES));
            let moved = advanced && self.live() && self.report_moved_progress(now);
            if carried_preview || reached_limit || moved {
                if (moved || carried_preview || self.preview_due(now)) && self.begin_preview(ToolRunState::Running, now) {
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                return JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            if let Some((entity, source_row, kind)) = self.pending_note { self.advance_ingest_warning(entity, source_row, kind, cx)?; return Ok(None); }
            if self.preview_requested { self.advance_preview(cx)?; return Ok(None); }
            let unvalidated = match &self.phase { RunPhase::Ingest { stream, .. } if self.validated_stream != Some(*stream) && self.scene.as_ref().is_some_and(|scene| *stream < scene.streams.len()) => Some(*stream), _ => None };
            if let Some(stream) = unvalidated {
                let before = cx.fuel_remaining();
                self.advance_stream_validation(stream, cx)?;
                if cx.fuel_remaining() == before { return Ok(None); }
                advanced = true;
                cx.observe_step_clock(None);
                continue;
            }
            advanced = true;
            cx.consume_fuel(1);
            let outcome = if matches!(self.phase, RunPhase::Products(_)) {
                match self.advance_products(cx)? { value => Ok(value) }
            } else { self.advance() };
            cx.observe_step_clock(None);
            match outcome {
                Ok(true) => self.decide(),
                Ok(false) => {}
                Err(_) => {
                    let stage = u64::from(self.stage.index()) + 1;
                    self.fault(ReconstructionRunReason::PipelineFailed, &[stage]);
                }
            }
        }
    }
}

impl InteractiveJob for ReconstructionRunJob {
    fn step<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>,_return_claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{match self.step_value(cx){Ok(outcome)=>semio_framework_job::InteractiveJobStep::Outcome(outcome),Err(failure)=>semio_framework_job::InteractiveJobStep::Continuation(failure)}}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        borrow_remodel_outcome(&self.outbox, descriptor)
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        self.closing = true;
        let copy_bytes = self.next_close_copy_byte_demand()?;
        let demand = semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes: self.next_close_capacity_byte_demand(copy_bytes)?, release_bytes: self.next_close_release_byte_demand()?, depth: self.next_close_depth_demand()? };
        let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 {
                return settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())), false);
            }
            match close_outbox_turn(&mut self.outbox, effect) {
                Ok(Some(step)) => return settled(effect, Ok(step), false),
                Err(error) => return settled(effect, Err(error), false),
                Ok(None) => {}
            }
            if self.auxiliary_retirement.is_some() { return semio_framework_value::close_factory_ticket(&mut self.auxiliary_retirement, 4096, effect); }
            if let Some(owner) = self.capture_copy.as_mut() {
                if !owner.close_started() {
                    if grant.maximum_copy_bytes < std::mem::size_of::<bool>() { return settled(effect, Ok(RetainedCloneStep::Progress(Default::default())), false); }
                    match effect.performed(1) { Ok(true) => {}, Ok(false) => return settled(effect, Ok(RetainedCloneStep::Progress(Default::default())), false), Err(error) => return settled(effect, Err(error), false) }
                    owner.begin_close();
                    return settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() })), false);
                }
                if !owner.terminal_is_empty() { return owner.close_step(4096, effect); }
                let bytes = std::mem::size_of::<Option<CaptureCopy>>();
                if grant.maximum_copy_bytes < bytes { return settled(effect, Ok(RetainedCloneStep::Progress(Default::default())), false); }
                match effect.performed(1) { Ok(true) => {}, Ok(false) => return settled(effect, Ok(RetainedCloneStep::Progress(Default::default())), false), Err(error) => return settled(effect, Err(error), false) }
                self.capture_copy = None;
                return settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), false);
            }
            if self.frame_validation.is_some() {
                let turn = semio_framework_value::retirement::admit_owned_retirement(&mut self.frame_validation, effect);
                let result = turn.result.map(|value| match value { Some((owner, progress)) => { self.auxiliary_retirement = Some(owner); RetainedCloneStep::Progress(progress) }, None => RetainedCloneStep::Progress(Default::default()) });
                return settled(effect, result, false);
            }
            if let Some(owner) = self.remnant.as_mut() {
                let poll = owner.step(grant.maximum_copy_bytes, effect);
                if owner.terminal_is_empty() {
                    self.remnant = None;
                }
                return poll;
            }
            if self.selected_owners_transferred && matches!(self.phase, RunPhase::Settled(None)) && self.engine.is_none() && self.scene.is_none() && self.observations.is_empty() && self.owed.is_empty() && self.reload.is_none() {
                return settled(effect, Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default())), true);
            }
            let copy = run_remnant_move_bytes();
            if grant.maximum_copy_bytes < copy.saturating_mul(2) {
                return settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())), false);
            }
            match effect.performed(1) {
                Ok(true) => {},
                Ok(false) => return settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())), false),
                Err(error) => return settled(effect, Err(error), false),
            }
            let remnant = RunRemnant { phase: std::mem::replace(&mut self.phase, RunPhase::Settled(None)), engine: self.engine.take(), scene: self.scene.take().map(semio_framework_value::retirement::arc_custody::ArcLease::new), observations: std::mem::take(&mut self.observations), owed: std::mem::take(&mut self.owed), reload: self.reload.take(), writer: std::mem::replace(&mut self.writer, ToolRunTickWriter::new(self.identity)), base_tracks: std::mem::take(&mut self.base_tracks), stream_ids: std::mem::take(&mut self.stream_ids), frame_notes: std::mem::take(&mut self.frame_notes), capture_lease: self.capture_lease.take(), capture_output: self.capture_output.take(), preview: self.preview.take(), preview_output: self.preview_output.take(), warning: self.warning.take(), warning_output: self.warning_output.take(), pending_note: self.pending_note.take(), frame_validation: self.frame_validation.take() };
            match semio_framework_value::retirement::controlled::ControlledRetirement::new(remnant) {
                Ok(owner) => {
                    self.remnant = Some(owner);
                    self.selected_owners_transferred = true;
                    settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })), false)
                }
                Err((error, remnant)) => {
                    self.phase = remnant.phase;
                    self.engine = remnant.engine;
                    self.scene = remnant.scene.and_then(|lease| lease.0);
                    self.observations = remnant.observations;
                    self.owed = remnant.owed;
                    self.reload = remnant.reload;
                    self.writer = remnant.writer;
                    self.base_tracks = remnant.base_tracks;
                    self.stream_ids = remnant.stream_ids;
                    self.frame_notes = remnant.frame_notes;
                    self.capture_lease = remnant.capture_lease;
                    self.capture_output = remnant.capture_output;
                    self.preview = remnant.preview;
                    self.preview_output = remnant.preview_output;
                    self.warning = remnant.warning;
                    self.warning_output = remnant.warning_output;
                    self.pending_note = remnant.pending_note;
                    self.frame_validation = remnant.frame_validation;
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy.saturating_mul(2), ..Default::default() };
                    settled(effect, Err(error.with_retained_progress(progress)), false)
                }
            }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        if self.outbox.terminal_is_empty() { if let Some(ticket) = self.auxiliary_retirement.as_ref() { return Ok(semio_framework_value::factory_ticket_demands(ticket, 4096)?.copy_bytes); } }
        if self.outbox.terminal_is_empty() { if let Some(owner) = self.capture_copy.as_ref() { return Ok(if !owner.close_started() { std::mem::size_of::<bool>() } else if owner.terminal_is_empty() { std::mem::size_of::<Option<CaptureCopy>>() } else { owner.next_close_demand(4096)?.copy_bytes }); } }
        if self.outbox.terminal_is_empty() && self.capture_copy.is_none() { if let Some(owner) = self.frame_validation.as_ref() { return Ok(semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(owner)?.copy_bytes); } }
        self.remnant.as_ref().map_or_else(|| {
            if self.outbox.terminal_is_empty() && !self.selected_owners_transferred {
                Ok(run_remnant_move_bytes().saturating_mul(2))
            } else {
                Ok(self.outbox.retirement_demands()?.copy_bytes)
            }
        }, |owner| owner.next_copy_byte_demand())
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        if self.outbox.terminal_is_empty() { if let Some(ticket) = self.auxiliary_retirement.as_ref() { return Ok(semio_framework_value::factory_ticket_demands(ticket, 4096)?.capacity_bytes); } }
        if self.outbox.terminal_is_empty() { if let Some(owner) = self.capture_copy.as_ref() { return Ok(if owner.close_started() && !owner.terminal_is_empty() { owner.next_close_demand(4096)?.capacity_bytes } else { 0 }); } }
        if self.outbox.terminal_is_empty() && self.capture_copy.is_none() { if let Some(owner) = self.frame_validation.as_ref() { return Ok(semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(owner)?.capacity_bytes); } }
        self.remnant.as_ref().map_or_else(|| Ok(self.outbox.retirement_demands()?.capacity_bytes), |owner| owner.next_capacity_byte_demand(maximum_copy_bytes))
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        if self.outbox.terminal_is_empty() { if let Some(ticket) = self.auxiliary_retirement.as_ref() { return Ok(semio_framework_value::factory_ticket_demands(ticket, 4096)?.release_bytes); } }
        if self.outbox.terminal_is_empty() { if let Some(owner) = self.capture_copy.as_ref() { return Ok(if owner.close_started() && !owner.terminal_is_empty() { owner.next_close_demand(4096)?.release_bytes } else { 0 }); } }
        if self.outbox.terminal_is_empty() && self.capture_copy.is_none() { if let Some(owner) = self.frame_validation.as_ref() { return Ok(semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(owner)?.release_bytes); } }
        self.remnant.as_ref().map_or_else(|| Ok(self.outbox.retirement_demands()?.release_bytes), |owner| owner.next_release_byte_demand())
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        if self.outbox.terminal_is_empty() { if let Some(ticket) = self.auxiliary_retirement.as_ref() { return Ok(semio_framework_value::factory_ticket_demands(ticket, 4096)?.depth); } }
        if self.outbox.terminal_is_empty() { if let Some(owner) = self.capture_copy.as_ref() { return Ok(if owner.close_started() && !owner.terminal_is_empty() { owner.next_close_demand(4096)?.depth } else { 1 }); } }
        if self.outbox.terminal_is_empty() && self.capture_copy.is_none() { if let Some(owner) = self.frame_validation.as_ref() { return Ok(semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(owner)?.depth); } }
        if let Some(owner) = self.remnant.as_ref() {
            return owner.next_depth_demand();
        }
        let publication = self.outbox.retirement_demands()?.depth;
        Ok(if publication == 0 { usize::from(!self.terminal_is_empty()) } else { publication })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.selected_owners_transferred && self.remnant.is_none() && self.capture_copy.is_none() && self.auxiliary_retirement.is_none() && self.capture_lease.is_none() && self.capture_output.is_none() && self.preview.is_none() && self.preview_output.is_none() && self.warning.is_none() && self.warning_output.is_none() && self.pending_note.is_none() && self.frame_validation.is_none() && matches!(self.phase, RunPhase::Settled(None)) && self.outbox.terminal_is_empty() && self.engine.is_none() && self.scene.is_none() && self.observations.is_empty() && self.owed.is_empty() && self.reload.is_none()
    }
}
//#endregion 🧵️RunJob

#[cfg(test)]
#[path = "🧪️wire-envelope/🦀️.rs"]
mod wire_envelope_tests;

#[cfg(test)]
mod settlement_retirement_tests {
    use super::*;


    #[test]
    fn settled_run_retains_selected_owners_until_funded_close() {
        use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
        use semio_framework_tool_run::ToolRunId;
        use semio_framework_value::RetainedCloneGrant;
        fn no_clock() -> Option<u64> { None }
        let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 128 };
        let turn = RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 24, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 128 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), stock, no_clock, u64::MAX, 1_000_000_000);
        let identity = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [7; 32]);
        let scene = Arc::new(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene());
        let mut job = ReconstructionRunJob::new(identity, scene, None, 0);
        job.phase = RunPhase::Settled(None);
        job.engine = None;
        job.scene = None;
        job.owed.clear();
        job.writer.append_op(vec![1; 19]).expect("writer payload");
        job.base_tracks.push(MotionTrackSummary { id: "track".into(), ..Default::default() });
        job.stream_ids.push("stream".into());
        job.frame_notes.push("note".into());
        let pointers = [job.writer.append_ops()[0].as_ptr(), job.base_tracks[0].id.as_ptr(), job.stream_ids[0].as_ptr(), job.frame_notes[0].as_ptr()];
        job.begin_close();
        assert!(!job.terminal_is_empty());
        let required = job.next_close_copy_byte_demand().expect("copy demand");
        let short = RetainedCloneGrant { maximum_copy_bytes: required - 1, ..turn };
        let denied = caller.refreshed_turn(short, |cx| job.close_step(cx)).expect("denied turn");
        assert_eq!(denied.progress(), RetainedCloneProgress::default());
        assert!(!job.selected_owners_transferred && job.remnant.is_none());
        assert_eq!(pointers, [job.writer.append_ops()[0].as_ptr(), job.base_tracks[0].id.as_ptr(), job.stream_ids[0].as_ptr(), job.frame_notes[0].as_ptr()]);
        let admitted = caller.refreshed_turn(turn, |cx| job.close_step(cx)).expect("admitted turn");
        assert_eq!(admitted.progress().copied_bytes, run_remnant_move_bytes());
        let held = job.remnant.as_ref().and_then(|owner| owner.original()).expect("owned remnant");
        assert_eq!(pointers, [held.writer.append_ops()[0].as_ptr(), held.base_tracks[0].id.as_ptr(), held.stream_ids[0].as_ptr(), held.frame_notes[0].as_ptr()]);
        for _ in 0..100_000 {
            if job.terminal_is_empty() { break; }
            caller.refreshed_turn(turn, |cx| job.close_step(cx)).expect("funded close");
        }
        assert!(job.terminal_is_empty());
        caller.retire(stock);
    }

    #[test]
    fn progress_reports_only_counted_changes_or_a_stage_entry() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("📈️progress.json")).expect("progress fixture");
        for row in rows.as_array().unwrap() {
            let stage = |value: &str| match value { "dense" => ReconstructionRunStage::Dense, "fusion" => ReconstructionRunStage::Fusion, "surface" => ReconstructionRunStage::Surface, _ => panic!("unknown fixture stage") };
            let engine = |value: &str| match value { "dense" => EngineStage::DenseStereo, "fusion" => EngineStage::FusingVolume, "surface" => EngineStage::ExtractingSurface, _ => panic!("unknown fixture engine") };
            let actual = progress_report_due(stage(row["shown"].as_str().unwrap()), Some(engine(row["engine"].as_str().unwrap())), row["entered"].as_bool().unwrap(), row["completed"].as_u64().unwrap(), row["previous"].as_u64().unwrap(), row["due"].as_bool().unwrap());
            assert_eq!(actual, row["publish"].as_bool().unwrap(), "{row}");
        }
    }

    #[test]
    fn settlement_keeps_the_exact_product_owner_for_close() {
        let products = Box::new(ProductPreparation::new(0, Vec::new(), Vec::new(), false, Vec::new()));
        let address = (&*products) as *const ProductPreparation;
        let mut phase = RunPhase::Products(products);
        phase.settle_products();
        assert!(matches!(&phase, RunPhase::Settled(Some(held)) if std::ptr::eq(&**held, address)));
        phase.settle_products();
        assert!(matches!(&phase, RunPhase::Settled(Some(held)) if std::ptr::eq(&**held, address)));
        let retained = std::mem::replace(&mut phase, RunPhase::Settled(None));
        assert!(matches!(retained, RunPhase::Settled(Some(_))));
    }
}
