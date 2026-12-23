//! ⏳️ Bounded motion tracking: the resumable stage that tracks corners through every stream with pyramidal
//! KLT, then separates moving from static tracks by their reprojection error against the known camera
//! poses. One [`MotionPreparation::advance`] call does one small unit: a luma or pyramid row band, one
//! point tracked in one direction, one frame seeded, or one track classified. See [`super`].

use super::*;

/// 🧮️ Pixels one luma or pyramid unit produces.
const PIXELS_PER_UNIT: usize = 4_096;

const PYRAMID_LEVELS: usize = 3;

/// 🔁️ Gauss-Newton iterations per pyramid level.
const TRACK_ITERATIONS: usize = 10;

/// ↩️ Largest forward-backward round trip, in pixels, a track survives.
const FORWARD_BACKWARD_PX: f32 = 1.0;

/// 🪟️ Largest KLT window radius: a larger window no longer fits one tracking unit into a worker step.
const MAX_WINDOW_RADIUS: i32 = 15;

/// 🎛️ The document's motion parameters plus the reprojection tolerance a static point is held to.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct MotionConfig {
    /// 🔢️ Most tracks followed at once, and most tracks reported.
    pub max_tracks: usize,
    /// 🪟️ Side of the KLT window in pixels, clamped to `5..=31`.
    pub window_px: u32,
    /// 🏅️ Least corner quality a seed needs: its response rank within the frame, `1` the strongest.
    pub min_quality: f32,
    /// 📏️ Fewest frames a reported track spans, never fewer than two.
    pub min_length: usize,
    /// 🎯️ RMS reprojection error, in pixels, above which a track cannot be a static point.
    pub static_threshold_px: f64,
}

impl MotionConfig {
    fn radius(&self) -> i32 {
        i32::try_from(self.window_px / 2).unwrap_or(MAX_WINDOW_RADIUS).clamp(2, MAX_WINDOW_RADIUS)
    }
}

/// 🎞️ What the stage reads of one frame; `camera` is absent for an unregistered frame.
#[derive(Clone, Copy, Debug)]
pub struct MotionView<'a> {
    pub stream: u32,
    /// 🔢️ The frame's index within its stream.
    pub frame: u32,
    pub timestamp_ms: f64,
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
    pub seeds: &'a [remodeling_feature::Keypoint],
    pub camera: Option<(CameraPose, Intrinsics)>,
}

/// 📍️ Where a moving track is in one frame. `pixel` is in the tracked image's extent; `position` is the
/// triangulation over the neighbouring frames, which holds only as far as the point rests within that window.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct MotionSample {
    pub frame: u32,
    pub pixel: [f32; 2],
    pub position: Option<[f64; 3]>,
}

/// 🛤️ One classified track. `mean_speed` is path length over duration in reconstruction units per second
/// (metres only where the reconstruction is metric) and `0` for a static track, whose `samples` are empty.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct MotionTrack {
    pub id: u32,
    pub length: u32,
    pub moving: bool,
    pub mean_speed: f64,
    pub stream: u32,
    pub extent: [u32; 2],
    pub samples: Vec<MotionSample>,
}

/// 📡️ What one unit yielded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionProgress {
    Working,
    /// 🎞️ A frame is done: `tracks` points are alive in it.
    FrameTracked { frame: usize, tracks: usize },
    /// ✅️ [`MotionPreparation::tracks`] holds the result.
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase {
    Order,
    Luma,
    Reduce,
    Forward,
    Backward,
    Seed,
    Classify,
    Done,
}

/// ⏳️ The resumable state of the stage; it holds the pyramids of two frames at most.
#[derive(semio_framework_value::RetireOwned)]
pub struct MotionPreparation {
    config: MotionConfig,
    phase: Phase,
    order: Vec<usize>,
    position: usize,
    cursor: usize,
    building: Vec<ImageGray>,
    previous: Option<Pyramid>,
    current: Option<Pyramid>,
    tracks: Vec<Track2d>,
    live: Vec<usize>,
    next_live: Vec<usize>,
    forward: (f32, f32),
    moving: Vec<MotionTrack>,
}

impl MotionPreparation {
    /// 🌱️ A stage that has read no frame yet.
    pub fn new(config: MotionConfig) -> Self {
        Self { config, phase: Phase::Order, order: Vec::new(), position: 0, cursor: 0, building: Vec::new(), previous: None, current: None, tracks: Vec::new(), live: Vec::new(), next_live: Vec::new(), forward: (0.0, 0.0), moving: Vec::new() }
    }

    /// 📏️ `(completed, total)`: every frame tracked, then the one classification pass.
    pub fn progress(&self, views: usize) -> (u64, u64) {
        let completed = if self.phase == Phase::Done { views + 1 } else { self.position.min(views) };
        (completed as u64, views as u64 + 1)
    }

    /// 🛤️ The classified tracks, moving first and longest first, once [`MotionProgress::Complete`].
    pub fn tracks(&self) -> &[MotionTrack] {
        &self.moving
    }

    /// ⏱️ One bounded unit over `views`, which must be the same list on every call.
    pub fn advance(&mut self, views: &[MotionView<'_>]) -> MotionProgress {
        match self.phase {
            Phase::Order => {
                self.order = (0..views.len()).collect();
                self.order.sort_by_key(|&view| (views[view].stream, view));
                self.phase = if self.order.is_empty() { Phase::Classify } else { Phase::Luma };
            }
            Phase::Luma => self.advance_luma(views),
            Phase::Reduce => self.advance_reduce(),
            Phase::Forward => self.advance_forward(),
            Phase::Backward => self.advance_backward(views),
            Phase::Seed => return self.advance_seed(views),
            Phase::Classify => {
                if self.cursor < self.tracks.len() {
                    self.classify(views, self.cursor);
                    self.cursor += 1;
                } else {
                    self.moving.sort_by(|a, b| b.moving.cmp(&a.moving).then(b.length.cmp(&a.length)).then(a.id.cmp(&b.id)));
                    self.moving.truncate(self.config.max_tracks);
                    self.phase = Phase::Done;
                    return MotionProgress::Complete;
                }
            }
            Phase::Done => return MotionProgress::Complete,
        }
        MotionProgress::Working
    }

    fn advance_luma(&mut self, views: &[MotionView<'_>]) {
        let view = &views[self.order[self.position]];
        let pixels = view.width as usize * view.height as usize;
        if self.building.is_empty() {
            self.building.push(ImageGray { width: view.width, height: view.height, data: Vec::with_capacity(pixels) });
            self.cursor = 0;
        }
        let end = (self.cursor + PIXELS_PER_UNIT).min(pixels);
        let base = &mut self.building[0];
        for pixel in view.rgba[self.cursor * 4..end * 4].chunks_exact(4) {
            base.data.push((0.299 * f32::from(pixel[0]) + 0.587 * f32::from(pixel[1]) + 0.114 * f32::from(pixel[2])) / 255.0);
        }
        self.cursor = end;
        if end == pixels {
            self.cursor = 0;
            self.phase = Phase::Reduce;
        }
    }

    fn advance_reduce(&mut self) {
        let last = self.building.len() - 1;
        let complete = |level: &ImageGray, previous: &ImageGray| level.data.len() == level.width as usize * level.height as usize && level.width == previous.width.div_ceil(2);
        if last == 0 || complete(&self.building[last], &self.building[last - 1]) {
            let top = &self.building[last];
            if self.building.len() >= PYRAMID_LEVELS || (top.width <= 1 && top.height <= 1) {
                self.current = Some(Pyramid { levels: std::mem::take(&mut self.building), scale: 0.5 });
                self.cursor = 0;
                let continues = self.position > 0 && self.previous.is_some() && !self.live.is_empty();
                self.phase = if continues { Phase::Forward } else { Phase::Seed };
                return;
            }
            let (width, height) = (top.width.div_ceil(2), top.height.div_ceil(2));
            self.building.push(ImageGray { width, height, data: Vec::with_capacity(width as usize * height as usize) });
            return;
        }
        let (source, target) = self.building.split_at_mut(last);
        let (source, target) = (&source[last - 1], &mut target[0]);
        let width = source.width as usize;
        let row = target.data.len() / target.width as usize;
        let end = (row + (PIXELS_PER_UNIT / target.width as usize).max(1)).min(target.height as usize);
        let first = 2 * row;
        let after = (2 * end).min(source.height as usize);
        let band = ImageGray { width: source.width, height: (after - first) as u32, data: source.data[first * width..after * width].to_vec() };
        target.data.extend_from_slice(&remodeling_image::downsample_half(&band).data);
    }

    fn advance_forward(&mut self) {
        let index = self.live[self.cursor];
        let &(_, x, y) = self.tracks[index].samples.last().expect("a live track has a sample");
        let (previous, current) = (self.previous.as_ref().expect("the previous frame's pyramid"), self.current.as_ref().expect("this frame's pyramid"));
        let tracked = klt_track(previous, current, &[(x, y)], self.config.radius(), TRACK_ITERATIONS)[0];
        if tracked.valid {
            self.forward = (tracked.x, tracked.y);
            self.phase = Phase::Backward;
        } else {
            self.next_point();
        }
    }

    fn advance_backward(&mut self, views: &[MotionView<'_>]) {
        let index = self.live[self.cursor];
        let &(_, x, y) = self.tracks[index].samples.last().expect("a live track has a sample");
        let (previous, current) = (self.previous.as_ref().expect("the previous frame's pyramid"), self.current.as_ref().expect("this frame's pyramid"));
        let back = klt_track(current, previous, &[self.forward], self.config.radius(), TRACK_ITERATIONS)[0];
        let view = self.order[self.position];
        let inside = self.forward.0 < views[view].width as f32 && self.forward.1 < views[view].height as f32;
        if inside && back.valid && (back.x - x).hypot(back.y - y) <= FORWARD_BACKWARD_PX {
            self.tracks[index].samples.push((view as u32, self.forward.0, self.forward.1));
            self.next_live.push(index);
        }
        self.phase = Phase::Forward;
        self.next_point();
    }

    fn next_point(&mut self) {
        self.cursor += 1;
        if self.cursor >= self.live.len() {
            self.live = std::mem::take(&mut self.next_live);
            self.cursor = 0;
            self.phase = Phase::Seed;
        }
    }

    /// 🌱️ Fills the track budget from this frame's strongest corners: spread over the image first, then as close
    /// as one window radius.
    fn advance_seed(&mut self, views: &[MotionView<'_>]) -> MotionProgress {
        let index = self.order[self.position];
        let view = &views[index];
        let mut ranked: Vec<usize> = (0..view.seeds.len()).collect();
        ranked.sort_by(|&a, &b| view.seeds[b].response.total_cmp(&view.seeds[a].response).then(a.cmp(&b)));
        let admitted = (f64::from(1.0 - self.config.min_quality.clamp(0.0, 1.0)) * ranked.len() as f64).ceil() as usize;
        let spread = ((f64::from(view.width) * f64::from(view.height) / self.config.max_tracks.max(1) as f64).sqrt() * 0.5) as f32;
        let radius = self.config.radius() as f32;
        let mut occupied: Vec<(f32, f32)> = self.live.iter().map(|&track| self.tracks[track].samples.last().map_or((0.0, 0.0), |&(_, x, y)| (x, y))).collect();
        for spacing in [spread.max(radius), radius] {
            for &seed in ranked.iter().take(admitted) {
                if self.live.len() >= self.config.max_tracks {
                    break;
                }
                let point = &view.seeds[seed];
                if occupied.iter().any(|&(x, y)| (x - point.x).hypot(y - point.y) < spacing) {
                    continue;
                }
                occupied.push((point.x, point.y));
                self.live.push(self.tracks.len());
                self.tracks.push(Track2d { id: self.tracks.len() as u32, samples: vec![(index as u32, point.x, point.y)] });
            }
        }
        let tracked = self.live.len();
        self.previous = self.current.take();
        self.position += 1;
        self.cursor = 0;
        match self.order.get(self.position) {
            Some(&next) => {
                if views[next].stream != view.stream {
                    self.previous = None;
                    self.live.clear();
                }
                self.phase = Phase::Luma;
            }
            None => {
                self.previous = None;
                self.live.clear();
                self.phase = Phase::Classify;
            }
        }
        MotionProgress::FrameTracked { frame: index, tracks: tracked }
    }

    fn classify(&mut self, views: &[MotionView<'_>], index: usize) {
        let track = &self.tracks[index];
        if track.samples.len() < self.config.min_length.max(2) {
            return;
        }
        let cameras: Vec<(u32, CameraPose, Intrinsics)> = track.samples.iter().filter_map(|&(view, _, _)| views[view as usize].camera.map(|(pose, intrinsics)| (view, pose, intrinsics))).collect();
        if cameras.len() < 2 {
            return;
        }
        let poses: Vec<(CameraPose, Intrinsics)> = cameras.iter().map(|&(_, pose, intrinsics)| (pose, intrinsics)).collect();
        let observations: Vec<[f64; 2]> = track.samples.iter().filter(|&&(view, _, _)| views[view as usize].camera.is_some()).map(|&(_, x, y)| [f64::from(x), f64::from(y)]).collect();
        let Some(point) = semio_s_artifact_remodel_remodeling_sfm_geometry::editor::remodeling::engine::sfm::geometry::triangulate_dlt(&poses, &observations) else { return };
        let squared: f64 = poses.iter().zip(&observations).map(|((pose, intrinsics), &pixel)| remodeling_camera::reprojection_residual(intrinsics, pose, point, pixel).iter().map(|value| value * value).sum::<f64>()).sum();
        let moving = (squared / observations.len() as f64).sqrt() > self.config.static_threshold_px;
        let mut samples = Vec::new();
        let mean_speed = if moving {
            let timestamps: std::collections::HashMap<u32, f64> = track.samples.iter().map(|&(view, _, _)| (view, views[view as usize].timestamp_ms / 1000.0)).collect();
            let trajectory = triangulate_tracks(&cameras, std::slice::from_ref(track), &timestamps).remove(0);
            samples = track
                .samples
                .iter()
                .map(|&(view, x, y)| {
                    let at = timestamps.get(&view).and_then(|time| trajectory.samples.iter().find(|sample| sample.0 == *time));
                    MotionSample { frame: views[view as usize].frame, pixel: [x, y], position: at.map(|sample| sample.1) }
                })
                .collect();
            match (trajectory.samples.first(), trajectory.samples.last()) {
                (Some(first), Some(last)) if last.0 > first.0 => arc_length(&trajectory) / (last.0 - first.0),
                _ => 0.0,
            }
        } else {
            0.0
        };
        let first = &views[track.samples[0].0 as usize];
        self.moving.push(MotionTrack { id: track.id, length: track.samples.len() as u32, moving, mean_speed, stream: first.stream, extent: [first.width, first.height], samples });
    }
}
