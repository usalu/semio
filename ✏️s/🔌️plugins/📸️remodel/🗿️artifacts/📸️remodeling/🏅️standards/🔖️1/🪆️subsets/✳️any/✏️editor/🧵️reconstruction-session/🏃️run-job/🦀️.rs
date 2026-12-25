//! 🏃️ Run job of the reconstruction session: the run phases and remnant and the interactive reconstruction run job that advances the engine under the budget. See [`super`].

use super::*;

//#region 🧵️RunJob
/// 🧵️ Most match verdicts a run keeps as trace records; a large set has millions of candidates.
const MATCH_TRACE_MAX: u64 = 262_144;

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
    Settled,
}

/// 🧺️ Every heap owner of a finished or cancelled run, retired in bounded turns through one controlled owner.
#[derive(semio_framework_value::RetireOwned)]
struct RunRemnant {
    pub(super) phase: RunPhase,
    pub(super) engine: Option<Box<ReconstructionEngine>>,
    pub(super) scene: Option<semio_framework_value::retirement::arc_custody::ArcLease<RemodelingSnapshot>>,
    pub(super) observations: Vec<EngineObservation>,
    pub(super) owed: VecDeque<Owed>,
    pub(super) reload: Option<(usize, FrameIngestion)>,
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
    checkpoint_at: u64,
    pub(super) stage: ReconstructionRunStage,
    published_stage: Option<ReconstructionRunStage>,
    pub(super) owed: VecDeque<Owed>,
    pub(super) outbox: Outbox,
    remnant: Option<semio_framework_value::retirement::controlled::ControlledRetirement<RunRemnant>>,
    pub(super) closing: bool,
    /// 📨️ The released frame being decoded again for the engine.
    reload: Option<(usize, FrameIngestion)>,
    matches_traced: u64,
    still_frames: u64,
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
        let frames_total = scene.streams.iter().map(|stream| stream.frames.len() as u64).sum();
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
            frames_decided: 0,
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
            closing: false,
            reload: None,
            matches_traced: 0,
            still_frames: 0,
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
            RunPhase::Products(_) | RunPhase::Settled => (u64::from(self.ops_emitted), None),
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
            counters: ReconstructionRunCounter::ALL.iter().zip(self.counters).map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }).collect(),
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
    pub(super) fn observe(&mut self) -> bool {
        let mut observations = std::mem::take(&mut self.observations);
        if let Some(engine) = self.engine.as_mut() {
            engine.drain_observations(&mut observations);
        }
        let evidence = !observations.is_empty();
        let (mut triangulated, mut pruned) = (0u64, 0u64);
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
                    self.show_camera(frame, &pose);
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
        evidence
    }

    /// 📥️ One bounded ingestion slice; `Some(reason)` once a frame verdict was taken.
    pub(super) fn ingest(&mut self) -> Result<Option<(u64, u64, ReconstructionRunReason)>, ()> {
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
            let index = u64::from(frame_ref.index);
            let entity = FrameCapture::entity(stream_ordinal, frame_ref.index);
            *frame += 1;
            return Ok(match frame_ingestion(scene, frame_ref) {
                Some(next) => {
                    *ingestion = Some(next);
                    None
                }
                None => Some((entity, index, ReconstructionRunReason::FrameUnreadable)),
            });
        };
        let index = u64::from(current.frame.index);
        let entity = FrameCapture::entity(stream_ordinal, current.frame.index);
        match advance_decode(current, working_long_edge(scene.params.ingest.downscale_long_edge_px)) {
            DecodeSlice::Working => return Ok(None),
            DecodeSlice::Ready => {}
            DecodeSlice::Unreadable => {
                *ingestion = None;
                return Ok(Some((entity, index, ReconstructionRunReason::FrameUnreadable)));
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
        let capture = FrameCapture { stream: stream_ordinal, intrinsics, locked };
        let setting = scene.params.ingest.downscale_long_edge_px;
        let [source_width, source_height] = done.source_extent;
        let reduced = (source_width.max(source_height) > MAX_FRAME_LONG_EDGE_PX && (setting == 0 || setting > MAX_FRAME_LONG_EDGE_PX)).then_some([u64::from(done.frame.index), u64::from(image.width), u64::from(image.height)]);
        let reason = match engine.push_frame_with_sharpness(done.frame.index, image, done.frame.timestamp_ms + stream_ref.sync_offset_ms, sharpness, capture) {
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
        Ok(Some((entity, index, reason)))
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
            let frame = stream.frames.iter().find(|frame| frame.index == accepted.index).ok_or(FAILURE)?;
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

    /// 🏁️ Settles a run whose products are published: complete with a mesh, faulted with the reason without one.
    pub(super) fn finish(&mut self) {
        let ops = [u64::from(self.ops_emitted)];
        if self.mesh_empty {
            self.fault(ReconstructionRunReason::ResultWithoutMesh, &ops);
            return;
        }
        self.step(ReconstructionRunReason::ResultReady, &ops);
        self.phase = RunPhase::Settled;
        self.owed.push_back(Owed::Checkpoint);
        self.owed.push_back(Owed::Complete);
    }

    fn fault(&mut self, reason: ReconstructionRunReason, args: &[u64]) {
        self.replay_to = self.replay_to.min(self.decisions);
        self.step(reason, args);
        self.phase = RunPhase::Settled;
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
            RunPhase::Products(_) => self.advance_products(),
            RunPhase::Settled => Ok(false),
        }
    }

    /// 🛑️ The linear memory in use once it has reached the refusal share of the grant, past which a guest does no
    /// further unbounded work: the run ends with its reason while the worker can still say it.
    fn past_memory_ceiling(&self) -> Option<usize> {
        if matches!(self.phase, RunPhase::Settled) {
            return None;
        }
        (self.memory)().filter(|bytes| *bytes >= semio_framework_trace::guest_linear_memory_refusal_ceiling_bytes())
    }

    fn advance_ingest(&mut self) -> Result<bool, &'static str> {
        match self.ingest() {
            Ok(Some((entity, frame, reason))) => {
                self.frames_decided += 1;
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
        let status = engine.advance(1);
        if ran != EngineStage::Failed {
            self.stage = self.stage.max(ReconstructionRunStage::of(ran));
        }
        let shown = self.depth_maps_seen;
        let evidence = self.observe();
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
            for op in self.view.mutations() {
                self.append(&op)?;
            }
            self.owed.push_back(Owed::Checkpoint);
        }
        match status {
            EngineStatus::Working { .. } => Ok(evidence),
            EngineStatus::Done => {
                self.stage = self.stage.max(ReconstructionRunStage::Fusion);
                self.phase = RunPhase::DenseTrace { cursor: 0 };
                Ok(evidence)
            }
            EngineStatus::Failed(_) => {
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
                } else if unplaced {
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

    fn show_camera(&mut self, frame: usize, pose: &remodeling_camera::CameraPose) {
        let preview = camera_pose_preview(frame as u64, pose);
        if let Some(source) = self.engine.as_ref().and_then(|engine| engine.frames.get(frame)) {
            self.view.cameras.insert(frame, camera_pose_preview(FrameCapture::entity(source.capture.stream, source.index), pose));
        }
        let [w, x, y, z] = preview.rotation_wxyz;
        self.upsert(camera_trace_key(frame), ReconstructionRunReason::CameraRegistered, ToolRunTraceSubject::Instance3d { mesh: RECONSTRUCTION_TRACE_CAMERA_MESH, position: preview.translation, rotation: [x, y, z, w], scale: RECONSTRUCTION_TRACE_CAMERA_SCALE });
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
        for (frame, pose) in shown {
            self.show_camera(frame, &pose);
        }
        for (track, point) in placed {
            self.view.points.insert(track, point);
            self.upsert(point_trace_key(track), ReconstructionRunReason::PointsTriangulated, point_subject(point));
        }
        self.reframing = (end < cameras + points).then_some(end);
        if self.reframing.is_none() {
            for op in self.view.mutations() {
                self.append(&op)?;
            }
            self.owed.push_back(Owed::Checkpoint);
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
            self.phase = RunPhase::Products(Box::new(ProductPreparation::new(self.gcp_count, std::mem::take(&mut self.base_tracks), std::mem::take(&mut self.stream_ids), self.base_lenses)));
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

    fn advance_products(&mut self) -> Result<bool, &'static str> {
        let (RunPhase::Products(preparation), Some(engine)) = (&mut self.phase, self.engine.as_mut()) else { return Err("remodeling.reconstruction.products") };
        match preparation.advance(engine) {
            ProductYield::Working => Ok(false),
            ProductYield::Step(reason, args) => {
                self.step(reason, &args);
                Ok(false)
            }
            ProductYield::Op(op) => {
                self.append(&op)?;
                self.owed.push_back(Owed::Checkpoint);
                Ok(true)
            }
            ProductYield::Failed(reason) => {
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

    /// 📣️ Publishes progress where no other evidence would: the first unit of every stage, so a stage is seen
    /// however short it was, and each percent of a dense view, which decides nothing for minutes. The turn
    /// ends there and the run stays cancellable.
    fn report_moved_progress(&mut self, now: Option<u64>) -> bool {
        let entered = self.published_stage != Some(self.stage);
        let dense = self.engine.as_ref().is_some_and(|engine| engine.stage() == EngineStage::DenseStereo) && self.stage == ReconstructionRunStage::of(EngineStage::DenseStereo);
        let completed = if dense { self.stage_progress().0 } else { self.dense_reported };
        if !entered && (completed == self.dense_reported || !self.preview_due(now)) {
            return false;
        }
        self.published_stage = Some(self.stage);
        self.dense_reported = completed;
        self.writer.progress(self.progress(ToolRunState::Running));
        true
    }

    fn begin_preview(&mut self, state: ToolRunState, now: Option<u64>) -> bool {
        if self.writer.is_empty() || !self.live() {
            return false;
        }
        self.writer.progress(self.progress(state));
        let Some(bytes) = self.writer.finish().and_then(|tick| tick.encode().ok()) else { return false };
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
            let reached_limit = advanced && (cx.deadline_exceeded() || (self.live() && self.writer.pending_bytes() >= TICK_FLUSH_BYTES));
            let moved = advanced && self.live() && self.report_moved_progress(now);
            if carried_preview || reached_limit || moved {
                if (moved || carried_preview || self.preview_due(now)) && self.begin_preview(ToolRunState::Running, now) {
                    cx.consume_fuel(1);
                    return Ok(None);
                }
                return JobOutcomeBorrow::admit_yield(cx).map_err(semio_framework_job::OriginalTurnFailure::from);
            }
            advanced = true;
            cx.consume_fuel(1);
            let outcome = self.advance();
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
            if let Some(owner) = self.remnant.as_mut() {
                let poll = owner.step(grant.maximum_copy_bytes, effect);
                if owner.terminal_is_empty() {
                    self.remnant = None;
                }
                return poll;
            }
            if matches!(self.phase, RunPhase::Settled) && self.engine.is_none() && self.scene.is_none() && self.observations.is_empty() && self.owed.is_empty() && self.reload.is_none() {
                return settled(effect, Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default())), true);
            }
            let remnant = RunRemnant { phase: std::mem::replace(&mut self.phase, RunPhase::Settled), engine: self.engine.take(), scene: self.scene.take().map(semio_framework_value::retirement::arc_custody::ArcLease::new), observations: std::mem::take(&mut self.observations), owed: std::mem::take(&mut self.owed), reload: self.reload.take() };
            match semio_framework_value::retirement::controlled::ControlledRetirement::new(remnant) {
                Ok(owner) => {
                    self.remnant = Some(owner);
                    settled(effect, Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })), true)
                }
                Err((error, remnant)) => {
                    self.phase = remnant.phase;
                    self.engine = remnant.engine;
                    self.scene = remnant.scene.and_then(|lease| lease.0);
                    self.observations = remnant.observations;
                    self.owed = remnant.owed;
                    self.reload = remnant.reload;
                    settled(effect, Err(error), false)
                }
            }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        self.remnant.as_ref().map_or_else(|| Ok(self.outbox.retirement_demands()?.copy_bytes), |owner| owner.next_copy_byte_demand())
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        self.remnant.as_ref().map_or_else(|| Ok(self.outbox.retirement_demands()?.capacity_bytes), |owner| owner.next_capacity_byte_demand(maximum_copy_bytes))
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        self.remnant.as_ref().map_or_else(|| Ok(self.outbox.retirement_demands()?.release_bytes), |owner| owner.next_release_byte_demand())
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        if let Some(owner) = self.remnant.as_ref() {
            return owner.next_depth_demand();
        }
        let publication = self.outbox.retirement_demands()?.depth;
        Ok(if publication == 0 { usize::from(!self.terminal_is_empty()) } else { publication })
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.remnant.is_none() && matches!(self.phase, RunPhase::Settled) && self.outbox.terminal_is_empty() && self.engine.is_none() && self.scene.is_none() && self.observations.is_empty() && self.owed.is_empty() && self.reload.is_none()
    }
}
//#endregion 🧵️RunJob
