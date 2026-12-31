//! 🪜️ The order in which cameras are placed: the seed search, the next best view, the adjustments of the growing model,
//! partial models and their union, and the repair after the bundle cleanups — one bounded unit per call. See [`super`].

use super::*;

/// 🔢️ Ranked pairs solved before the search settles for the best weak one.
const SEED_CANDIDATES: usize = 12;

/// 🎯️ What a seed must show: supported correspondences, their median ray angle and triangulated tracks to grow from.
const MIN_SEED_SUPPORT: usize = 12;
const MIN_SEED_ANGLE_RAD: f64 = 4.0 * std::f64::consts::PI / 180.0;
const MIN_SEED_POINTS: usize = 8;

/// ⏱️ Tracks indexed, walked by a seed or registration step, residual terms accumulated, cleanup items handled and
/// frames weighed per unit.
const INDEX_TRACKS_PER_STEP: usize = 512;
const TRACKS_PER_STEP: usize = 8;
const TERMS_PER_STEP: usize = 256;
const CLEANUP_PER_STEP: usize = 16;
const FRAMES_PER_STEP: usize = 8;

/// 🎯️ Newest cameras a registration's adjustment refines, and its iterations.
const LOCAL_WINDOW: usize = 5;
const LOCAL_ITERATIONS: usize = 5;

/// 🌐️ The model is adjusted as a whole first at this many cameras, then each time it grew by three tenths (at least two).
const FIRST_REFINEMENT: usize = 4;
const REFINEMENT_ITERATIONS: usize = 8;
/// 🔊️ Kernel width of an intermediate adjustment in standard deviations of the residuals.
const REFINEMENT_WIDENING: f64 = 4.0;
/// ✂️ Tolerance of the cleanup behind it: wide enough to leave every track whole, the final stage trims.
const REFINEMENT_TOLERANCE: f64 = 12.0;

/// 👁️ Triangulated points a picture must see to be tried, and how often one is tried.
const MIN_VISIBLE_POINTS: usize = 6;
const REGISTRATION_TRIES: u8 = 4;

/// 🧩️ Further models built beside the first, and the pictures with verified pairs among them that justify one.
const SECONDARY_MODELS: usize = 3;
const MIN_SECONDARY_FRAMES: usize = 3;

/// 🏚️ Observations a camera needs after the cleanups to stay.
const MIN_CAMERA_SUPPORT: usize = 12;

/// 📣️ What the solver decided, for its owner to report.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub enum SolveEvent {
    CameraRegistered { frame: usize, pose: CameraPose },
    CameraRejected { frame: usize },
    SeedFailed { detail: String },
}

/// 🩺️ What the solver knows about one picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameReport {
    pub partners: usize,
    pub visible: usize,
    pub inliers: usize,
    pub tries: u8,
    pub registered: bool,
    pub rejection: Option<RegistrationRejection>,
}

#[derive(Clone, Copy, Default, semio_framework_value::RetireOwned)]
struct FrameState {
    tries: u8,
    visible: usize,
    generation: u32,
    inliers: usize,
    rejection: Option<RegistrationRejection>,
    reported: bool,
}

#[derive(semio_framework_value::RetireOwned)]
enum SolvePhase {
    Index,
    Rank,
    TrySeed,
    Seed(Box<SeedPairPreparation>),
    Judge(Box<SeedPairPreparation>),
    Select { cursor: usize, best: Option<(u32, usize, usize)> },
    Register(Box<RegistrationPreparation>),
    Local(usize, Box<BundleAdjustment>),
    Refine(Box<BundleAdjustment>),
    Clean(BundlePreparation),
    Split,
    Merge(Box<SimilaritySearch>),
    Weigh,
    Resect,
    Trim(BundlePreparation),
    Retire,
    Done,
}

/// 🪜️ Places the cameras of an [`IncrementalSfm`] that holds its tracks and verified pairs.
#[derive(semio_framework_value::RetireOwned)]
pub struct CameraSolver {
    phase: SolvePhase,
    rotations: std::collections::BTreeMap<(usize, usize), So3>,
    still: std::collections::BTreeSet<(usize, usize)>,
    max_cameras: usize,
    cursor: usize,
    /// 👁️ Track and keypoint of every observation of each picture, as they were before any cleanup.
    observed: Vec<Vec<(usize, u32)>>,
    ranked: Vec<(f64, usize)>,
    candidate: usize,
    fallback: Option<(f64, usize)>,
    accept_any: bool,
    states: Vec<FrameState>,
    generation: u32,
    next_refinement: usize,
    primary: Option<Part>,
    held_events: Option<Vec<(usize, [f64; 3], bool)>>,
    secondaries: usize,
    closed: bool,
    parts: Vec<usize>,
    repairing: bool,
    queue: Vec<usize>,
    lifted: Option<(usize, CameraPose)>,
    changed: bool,
    events: Vec<SolveEvent>,
    settled: usize,
}

/// 🔲️ Bit of the cell of a `grid` × `grid` raster over the picture of `intrinsics` that holds `pixel`.
pub(super) fn picture_cell(intrinsics: &Intrinsics, pixel: [f64; 2], grid: u32) -> u64 {
    let cell = |value: f64, centre: f64| ((value / (2.0 * centre).max(1.0) * f64::from(grid)).max(0.0) as u32).min(grid - 1);
    1u64 << (cell(pixel[1], intrinsics.cy) * grid + cell(pixel[0], intrinsics.cx))
}

fn selection() -> SolvePhase {
    SolvePhase::Select { cursor: 0, best: None }
}

impl CameraSolver {
    /// 🆕️ `rotations` are those of the verified pairs from the first to the second frame, `still` the pairs taken from
    /// one spot, which seed nothing; `max_cameras` of zero places all.
    pub fn new(frames: usize, rotations: std::collections::BTreeMap<(usize, usize), So3>, still: std::collections::BTreeSet<(usize, usize)>, max_cameras: usize) -> Self {
        Self {
            phase: SolvePhase::Index,
            rotations,
            still,
            max_cameras,
            cursor: 0,
            observed: vec![Vec::new(); frames],
            ranked: Vec::new(),
            candidate: 0,
            fallback: None,
            accept_any: false,
            states: vec![FrameState::default(); frames],
            generation: 0,
            next_refinement: FIRST_REFINEMENT,
            primary: None,
            held_events: None,
            secondaries: 0,
            closed: false,
            parts: Vec::new(),
            repairing: false,
            queue: Vec::new(),
            lifted: None,
            changed: false,
            events: Vec::new(),
            settled: 0,
        }
    }

    /// ⏱️ One bounded unit of placing cameras; `false` once done.
    pub fn advance(&mut self, sfm: &mut IncrementalSfm) -> bool {
        let phase = std::mem::replace(&mut self.phase, SolvePhase::Done);
        self.phase = match phase {
            SolvePhase::Index => self.index(sfm),
            SolvePhase::Rank => self.rank(sfm),
            SolvePhase::TrySeed => self.try_seed(sfm),
            SolvePhase::Seed(mut preparation) => match sfm.advance_seed_pair(&mut preparation, TRACKS_PER_STEP) {
                Ok(false) => SolvePhase::Seed(preparation),
                Ok(true) => SolvePhase::Judge(preparation),
                Err(_) => Self::discard_seed(sfm),
            },
            SolvePhase::Judge(preparation) => self.judge(sfm, &preparation),
            SolvePhase::Select { cursor, best } => self.select(sfm, cursor, best),
            SolvePhase::Register(preparation) => self.register(sfm, preparation),
            SolvePhase::Local(frame, mut adjustment) => {
                if sfm.advance_bundle_adjustment(&mut adjustment, TERMS_PER_STEP) {
                    self.commit(sfm, frame)
                } else {
                    SolvePhase::Local(frame, adjustment)
                }
            }
            SolvePhase::Refine(mut adjustment) => {
                if sfm.advance_bundle_adjustment(&mut adjustment, TERMS_PER_STEP) {
                    SolvePhase::Clean(sfm.begin_bundle_with_tolerance(REFINEMENT_TOLERANCE))
                } else {
                    SolvePhase::Refine(adjustment)
                }
            }
            SolvePhase::Clean(mut preparation) => {
                if sfm.advance_bundle(&mut preparation, CLEANUP_PER_STEP) {
                    self.generation += 1;
                    selection()
                } else {
                    SolvePhase::Clean(preparation)
                }
            }
            SolvePhase::Split => self.split(sfm),
            SolvePhase::Merge(mut search) => {
                if search.advance() {
                    self.merge(sfm, &search)
                } else {
                    SolvePhase::Merge(search)
                }
            }
            SolvePhase::Weigh => self.weigh(sfm),
            SolvePhase::Resect => self.resect(sfm),
            SolvePhase::Trim(mut preparation) => {
                if sfm.advance_bundle(&mut preparation, CLEANUP_PER_STEP) {
                    SolvePhase::Retire
                } else {
                    SolvePhase::Trim(preparation)
                }
            }
            SolvePhase::Retire => self.retire(sfm),
            SolvePhase::Done => SolvePhase::Done,
        };
        let placed = sfm.registered_count() + self.primary.as_ref().map_or(0, |part| part.cameras.len());
        self.settled = self.settled.max(placed).min(self.states.len());
        !matches!(self.phase, SolvePhase::Done)
    }

    /// 🩹️ One bounded unit of the repair after the bundle cleanups: weakly observed cameras are resected, pictures never
    /// placed are tried again and cameras that stay unsupported leave; `false` once done.
    pub fn advance_repair(&mut self, sfm: &mut IncrementalSfm) -> bool {
        if !self.repairing {
            self.repairing = true;
            self.phase = SolvePhase::Weigh;
        }
        self.advance(sfm)
    }

    /// 🔁️ Whether the repair placed, moved or removed a camera.
    pub fn changed(&self) -> bool {
        self.changed
    }

    /// 📣️ The decisions since the last call, oldest first.
    pub fn drain_events(&mut self) -> Vec<SolveEvent> {
        std::mem::take(&mut self.events)
    }

    /// 📶️ Pictures settled so far; it never falls and reaches the frame count when the growth ends.
    pub fn settled(&self) -> usize {
        self.settled
    }

    /// 🧩️ When the capture fell into parts that could not be joined: the pictures of the kept part, then of each other
    /// one; empty when it is whole.
    pub fn separate_parts(&self, sfm: &IncrementalSfm) -> Vec<usize> {
        if self.parts.is_empty() {
            return Vec::new();
        }
        std::iter::once(sfm.registered_count()).chain(self.parts.iter().copied()).collect()
    }

    /// 🩺️ Verified partners, visible points, PnP inliers and the last rejection of `frame`.
    pub fn frame_report(&self, sfm: &IncrementalSfm, frame: usize) -> FrameReport {
        let state = self.states[frame];
        let partners = sfm.pairwise_matches.iter().filter(|(a, b, matches)| (*a == frame || *b == frame) && matches.len() >= 8).count();
        let visible = sfm.tracks.tracks.iter().enumerate().filter(|(track, observations)| sfm.points.contains_key(track) && observations.iter().any(|entry| entry.0 == frame)).count();
        FrameReport { partners, visible, inliers: state.inliers, tries: state.tries, registered: sfm.pose_of(frame).is_some(), rejection: state.rejection }
    }

    fn index(&mut self, sfm: &IncrementalSfm) -> SolvePhase {
        let end = sfm.tracks.tracks.len().min(self.cursor + INDEX_TRACKS_PER_STEP);
        for track in self.cursor..end {
            for &(frame, keypoint) in &sfm.tracks.tracks[track] {
                if let Some(observed) = self.observed.get_mut(frame) {
                    observed.push((track, keypoint));
                }
            }
        }
        self.cursor = end;
        if end < sfm.tracks.tracks.len() {
            return SolvePhase::Index;
        }
        self.cursor = 0;
        SolvePhase::Rank
    }

    fn open(&self, frame: usize) -> bool {
        self.primary.as_ref().is_none_or(|part| part.cameras.iter().all(|camera| camera.0 != frame))
    }

    fn rank(&mut self, sfm: &mut IncrementalSfm) -> SolvePhase {
        if let Some((a, b, matches)) = sfm.pairwise_matches.get(self.cursor) {
            if matches.len() >= 8 && self.open(*a) && self.open(*b) && !self.still.contains(&(*a, *b)) {
                self.ranked.push((sfm.rank_seed_pair(*a, *b, matches, self.rotations.get(&(*a, *b)).copied()), self.cursor));
            }
            self.cursor += 1;
            return SolvePhase::Rank;
        }
        self.ranked.sort_by(|left, right| right.0.total_cmp(&left.0).then(left.1.cmp(&right.1)));
        self.ranked.truncate(SEED_CANDIDATES);
        if self.primary.is_none() {
            self.held_events = sfm.point_events.take();
        }
        SolvePhase::TrySeed
    }

    fn try_seed(&mut self, sfm: &mut IncrementalSfm) -> SolvePhase {
        let next = match (self.ranked.get(self.candidate), self.fallback) {
            (Some(&(_, pair)), _) => {
                self.candidate += 1;
                Some(pair)
            }
            (None, Some((_, pair))) if !self.accept_any => {
                self.accept_any = true;
                Some(pair)
            }
            _ => None,
        };
        if let Some(pair) = next {
            let (a, b, matches) = &sfm.pairwise_matches[pair];
            return SolvePhase::Seed(Box::new(SeedPairPreparation::new(*a, *b, matches)));
        }
        if let Some(part) = self.primary.take() {
            sfm.cameras = part.cameras;
            sfm.points = part.points;
            sfm.point_events = self.held_events.take();
            return self.finish(sfm);
        }
        sfm.point_events = self.held_events.take();
        let detail = if self.ranked.is_empty() { "no pair of frames shares verified matches" } else { "no pair of frames gives a first camera pose with enough depth" };
        self.events.push(SolveEvent::SeedFailed { detail: detail.to_string() });
        SolvePhase::Done
    }

    fn discard_seed(sfm: &mut IncrementalSfm) -> SolvePhase {
        sfm.cameras.clear();
        sfm.points.clear();
        SolvePhase::TrySeed
    }

    fn judge(&mut self, sfm: &mut IncrementalSfm, preparation: &SeedPairPreparation) -> SolvePhase {
        let (a, b) = (preparation.frame_a, preparation.frame_b);
        let (supported, angle) = sfm.judge_seed(a, b, &preparation.correspondences);
        let growable = sfm.points.len() >= MIN_SEED_POINTS || self.states.len() <= 2;
        let good = growable && supported >= MIN_SEED_SUPPORT && 2 * supported >= preparation.correspondences.len() && angle >= MIN_SEED_ANGLE_RAD;
        if !good && !self.accept_any {
            let quality = supported as f64 * angle.min(MIN_SEED_ANGLE_RAD);
            if growable && supported >= 8 && self.fallback.is_none_or(|best| quality > best.0) {
                self.fallback = Some((quality, self.ranked[self.candidate - 1].1));
            }
            return Self::discard_seed(sfm);
        }
        self.next_refinement = FIRST_REFINEMENT;
        if self.primary.is_none() {
            self.publish_points(sfm);
            for frame in [a, b] {
                self.report_registered(sfm, frame);
            }
        }
        selection()
    }

    /// 📤️ Resumes recording points and records every point of the model as it stands.
    fn publish_points(&mut self, sfm: &mut IncrementalSfm) {
        sfm.point_events = self.held_events.take();
        if let Some(events) = sfm.point_events.as_mut() {
            events.extend(sfm.points.iter().map(|(&track, &point)| (track, point, true)));
        }
    }

    fn report_registered(&mut self, sfm: &IncrementalSfm, frame: usize) {
        if let Some(pose) = sfm.pose_of(frame) {
            self.events.push(SolveEvent::CameraRegistered { frame, pose });
        }
    }

    fn report_rejected(&mut self, frame: usize) {
        self.states[frame].reported = true;
        self.events.push(SolveEvent::CameraRejected { frame });
    }

    /// 👁️ Triangulated points `frame` sees, and their spread: occupied cells of three rasters, the finer counting more.
    fn visibility(&self, sfm: &IncrementalSfm, frame: usize) -> (usize, u32) {
        const GRIDS: [u32; 3] = [2, 4, 8];
        let mut cells = [0u64; 3];
        let mut visible = 0;
        for &(track, keypoint) in &self.observed[frame] {
            if sfm.points.contains_key(&track) {
                visible += 1;
                let pixel = sfm.obs_px(frame, keypoint);
                for (occupied, grid) in cells.iter_mut().zip(GRIDS) {
                    *occupied |= picture_cell(&sfm.intrinsics[frame], pixel, grid);
                }
            }
        }
        (visible, cells.iter().zip(GRIDS).map(|(occupied, grid)| occupied.count_ones() * grid * grid).sum())
    }

    fn full(&self, sfm: &IncrementalSfm) -> bool {
        self.max_cameras > 0 && sfm.registered_count() + self.primary.as_ref().map_or(0, |part| part.cameras.len()) >= self.max_cameras
    }

    fn select(&mut self, sfm: &IncrementalSfm, mut cursor: usize, mut best: Option<(u32, usize, usize)>) -> SolvePhase {
        let end = self.states.len().min(cursor + FRAMES_PER_STEP);
        for frame in cursor..end {
            let state = self.states[frame];
            if sfm.pose_of(frame).is_some() || !self.open(frame) || state.tries >= REGISTRATION_TRIES {
                continue;
            }
            let (visible, spread) = self.visibility(sfm, frame);
            let grown = visible >= (state.visible * 5 / 4).max(state.visible + 8) || state.generation < self.generation;
            if visible >= MIN_VISIBLE_POINTS && (state.tries == 0 || grown) && best.is_none_or(|(other_spread, other_visible, _)| (spread, visible) > (other_spread, other_visible)) {
                best = Some((spread, visible, frame));
            }
        }
        cursor = end;
        if cursor < self.states.len() {
            return SolvePhase::Select { cursor, best };
        }
        match best {
            Some((_, _, frame)) if !self.full(sfm) => SolvePhase::Register(Box::new(RegistrationPreparation::new(frame))),
            _ => SolvePhase::Split,
        }
    }

    fn register(&mut self, sfm: &mut IncrementalSfm, mut preparation: Box<RegistrationPreparation>) -> SolvePhase {
        let frame = preparation.frame;
        let result = sfm.advance_registration(&mut preparation, TRACKS_PER_STEP);
        if result == Ok(false) {
            return SolvePhase::Register(preparation);
        }
        self.states[frame].inliers = preparation.inliers;
        self.states[frame].rejection = preparation.rejection;
        if result.is_err() {
            let visible = self.visibility(sfm, frame).0;
            let generation = self.generation;
            let state = &mut self.states[frame];
            state.tries = state.tries.saturating_add(1);
            state.visible = visible;
            state.generation = generation;
            if let Some(camera) = self.lifted.take() {
                sfm.cameras.push(camera);
            } else if self.primary.is_none() && !self.states[frame].reported {
                self.report_rejected(frame);
            }
            return if self.repairing { SolvePhase::Resect } else { selection() };
        }
        if self.repairing {
            self.lifted = None;
            self.changed = true;
            self.report_registered(sfm, frame);
            return SolvePhase::Resect;
        }
        let window = sfm.local_bundle_frames(LOCAL_WINDOW);
        match sfm.begin_bundle_adjustment(&window, &window[..window.len().min(2)], sfm.robust_loss(), LOCAL_ITERATIONS) {
            Some(adjustment) => SolvePhase::Local(frame, Box::new(adjustment)),
            None => self.commit(sfm, frame),
        }
    }

    fn commit(&mut self, sfm: &IncrementalSfm, frame: usize) -> SolvePhase {
        if self.primary.is_none() {
            self.report_registered(sfm, frame);
        }
        if sfm.registered_count() >= self.next_refinement {
            self.refine(sfm)
        } else {
            selection()
        }
    }

    /// 🌐️ Opens the adjustment of the whole growing model and schedules the next one.
    fn refine(&mut self, sfm: &IncrementalSfm) -> SolvePhase {
        let frames = sfm.registered_frames();
        self.next_refinement = frames.len() + (frames.len() * 3).div_ceil(10).max(2);
        match sfm.begin_bundle_adjustment(&frames, &frames[..frames.len().min(1)], sfm.noise_loss(REFINEMENT_WIDENING), REFINEMENT_ITERATIONS) {
            Some(adjustment) => SolvePhase::Refine(Box::new(adjustment)),
            None => selection(),
        }
    }

    fn split(&mut self, sfm: &mut IncrementalSfm) -> SolvePhase {
        if let Some(kept) = self.primary.as_ref() {
            return SolvePhase::Merge(Box::new(sfm.similarity_to(kept)));
        }
        let outside: std::collections::BTreeSet<usize> = sfm
            .pairwise_matches
            .iter()
            .filter(|(a, b, matches)| matches.len() >= 8 && !self.still.contains(&(*a, *b)) && sfm.pose_of(*a).is_none() && sfm.pose_of(*b).is_none())
            .flat_map(|&(a, b, _)| [a, b])
            .collect();
        if self.closed || self.full(sfm) || self.secondaries >= SECONDARY_MODELS || sfm.registered_count() < 2 || outside.len() < MIN_SECONDARY_FRAMES {
            return self.finish(sfm);
        }
        self.secondaries += 1;
        self.primary = Some(Part { cameras: std::mem::take(&mut sfm.cameras), points: std::mem::take(&mut sfm.points) });
        self.held_events = sfm.point_events.take();
        self.ranked.clear();
        self.candidate = 0;
        self.fallback = None;
        self.accept_any = false;
        self.cursor = 0;
        SolvePhase::Rank
    }

    fn merge(&mut self, sfm: &mut IncrementalSfm, search: &SimilaritySearch) -> SolvePhase {
        let Some(kept) = self.primary.take() else { return self.finish(sfm) };
        let added: Vec<usize> = sfm.registered_frames();
        if let Some((similarity, _)) = search.finish() {
            let announced: std::collections::BTreeSet<usize> = kept.points.keys().copied().collect();
            sfm.join(kept, &similarity);
            sfm.point_events = self.held_events.take();
            if let Some(events) = sfm.point_events.as_mut() {
                events.extend(sfm.points.iter().filter(|(track, _)| !announced.contains(track)).map(|(&track, &point)| (track, point, true)));
            }
            for frame in added {
                self.report_registered(sfm, frame);
            }
            self.generation += 1;
            return self.refine(sfm);
        }
        self.closed = true;
        if sfm.registered_count() > kept.cameras.len() {
            self.parts.push(kept.cameras.len());
            if let Some(events) = self.held_events.as_mut() {
                events.extend(kept.points.iter().map(|(&track, &point)| (track, point, false)));
            }
            self.publish_points(sfm);
            for &(frame, _) in &kept.cameras {
                self.report_rejected(frame);
            }
            for frame in added {
                self.report_registered(sfm, frame);
            }
        } else {
            self.parts.push(added.len());
            sfm.cameras = kept.cameras;
            sfm.points = kept.points;
            sfm.point_events = self.held_events.take();
        }
        self.finish(sfm)
    }

    /// 🏁️ Reports every picture left out and ends the growth.
    fn finish(&mut self, sfm: &IncrementalSfm) -> SolvePhase {
        for frame in 0..self.states.len() {
            if sfm.pose_of(frame).is_none() && !self.states[frame].reported {
                self.report_rejected(frame);
            }
        }
        self.settled = self.states.len();
        SolvePhase::Done
    }

    fn weigh(&mut self, sfm: &IncrementalSfm) -> SolvePhase {
        let weak = sfm.camera_support().into_iter().filter(|&(_, support)| support < MIN_CAMERA_SUPPORT).map(|(frame, _)| frame);
        let unplaced = (0..self.states.len()).filter(|&frame| sfm.pose_of(frame).is_none());
        self.queue = weak.chain(unplaced).collect();
        self.queue.reverse();
        if self.queue.is_empty() {
            SolvePhase::Retire
        } else {
            SolvePhase::Resect
        }
    }

    /// 📍️ Resects the next weak or missing picture against the final points; a camera whose observations the cleanups
    /// took gets them back first, and the cleanup that follows judges them again.
    fn resect(&mut self, sfm: &mut IncrementalSfm) -> SolvePhase {
        let Some(frame) = self.queue.pop() else { return SolvePhase::Trim(sfm.begin_bundle()) };
        let held = sfm.cameras.iter().position(|camera| camera.0 == frame);
        if self.visibility(sfm, frame).0 < MIN_VISIBLE_POINTS || (held.is_some() && sfm.registered_count() <= 2) || (held.is_none() && self.full(sfm)) {
            return SolvePhase::Resect;
        }
        if let Some(index) = held {
            for &(track, keypoint) in &self.observed[frame] {
                if sfm.tracks.tracks[track].iter().all(|entry| entry.0 != frame) {
                    sfm.tracks.tracks[track].push((frame, keypoint));
                }
            }
            self.lifted = Some(sfm.cameras.remove(index));
        }
        SolvePhase::Register(Box::new(RegistrationPreparation::new(frame)))
    }

    fn retire(&mut self, sfm: &mut IncrementalSfm) -> SolvePhase {
        let required = MIN_CAMERA_SUPPORT.min(sfm.point_count());
        let mut weak: Vec<(usize, usize)> = sfm.camera_support().into_iter().filter(|&(_, support)| support < required).map(|(frame, support)| (support, frame)).collect();
        weak.sort_unstable();
        for (_, frame) in weak {
            if sfm.registered_count() <= 2 {
                break;
            }
            sfm.remove_camera(frame);
            self.changed = true;
            self.report_rejected(frame);
        }
        self.observed = Vec::new();
        self.observed.resize(self.states.len(), Vec::new());
        self.finish(sfm)
    }
}
