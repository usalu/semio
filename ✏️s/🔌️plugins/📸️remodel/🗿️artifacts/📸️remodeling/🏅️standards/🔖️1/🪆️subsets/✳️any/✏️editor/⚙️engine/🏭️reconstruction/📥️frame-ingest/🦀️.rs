//! 📥️ Frame ingest of the reconstruction engine: the ingest parameters, the frame acceptance with its blur gate and the frame source. See [`super`].

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;

// #region 🔖️Input
/// 🖼️ Longest edge a frame keeps: a host reduces anything larger before pushing it, so one decoded
/// frame, its feature pyramid and its copies stay within a 32-bit worker.
pub const MAX_FRAME_LONG_EDGE_PX: u32 = 3_200;

/// 🧠️ Pixel bytes of accepted frames a reloading engine keeps resident; the others are decoded again
/// when a stage reads them. Holds the reference and the source views of one dense view at 1600×1200 and 1920×1080.
pub const FRAME_RESIDENT_BYTES: usize = 48 * 1024 * 1024;

/// 🧠️ Memory the keypoints, descriptors and colours of all frames of one capture may take.
pub const CAPTURE_FEATURE_BYTES: usize = 128 * 1024 * 1024;

/// 🧠️ Memory one of those features takes.
pub const BYTES_PER_FEATURE: usize = 96;

/// 🧍️ Median displacement, as a share of the frame width, below which two frames of a stream show no movement.
pub const STILL_DISPLACEMENT_SHARE: f64 = 0.005;

const THUMBNAIL_WIDTH: u32 = 320;
const STILL_PATCH: usize = 16;
const STILL_SEARCH: usize = 4;
const STILL_PATCH_COLUMNS: usize = 8;
const STILL_PATCH_ROWS: usize = 6;
const STILL_MIN_PATCHES: usize = 8;
const STILL_MIN_VARIANCE: f64 = 36.0;
const STILL_MAX_RESIDUAL: f64 = 0.5;

/// 🔎️ A small box-averaged grey copy of a frame, enough to tell whether the next one moved against it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct MotionThumbnail {
    width: u32,
    height: u32,
    luma: Vec<f32>,
}

impl MotionThumbnail {
    pub fn of(image: &remodeling_image::ImageRgba8) -> Self {
        let width = image.width.min(THUMBNAIL_WIDTH);
        let height = (u64::from(image.height) * u64::from(width) / u64::from(image.width.max(1))) as u32;
        let span = |cell: u32, cells: u32, pixels: u32| (u64::from(cell) * u64::from(pixels) / u64::from(cells)) as usize..(u64::from(cell + 1) * u64::from(pixels) / u64::from(cells)) as usize;
        let mut luma = Vec::with_capacity(width as usize * height as usize);
        for y in 0..height {
            for x in 0..width {
                let (columns, rows) = (span(x, width, image.width), span(y, height, image.height));
                let count = (columns.len() * rows.len()) as f32;
                let mut sum = 0.0f32;
                for row in rows {
                    let start = (row * image.width as usize + columns.start) * 4;
                    for pixel in image.data[start..start + columns.len() * 4].chunks_exact(4) {
                        sum += 0.299 * f32::from(pixel[0]) + 0.587 * f32::from(pixel[1]) + 0.114 * f32::from(pixel[2]);
                    }
                }
                luma.push(sum / count);
            }
        }
        Self { width, height, luma }
    }

    /// 🧍️ Whether `other` shows no movement against this frame: the median displacement of textured patches, found by
    /// block matching, stays below [`STILL_DISPLACEMENT_SHARE`] of the width. Too little texture counts as movement.
    pub fn stays(&self, other: &Self) -> bool {
        let (width, height) = (self.width as usize, self.height as usize);
        let margin = STILL_PATCH + 2 * STILL_SEARCH;
        if (self.width, self.height) != (other.width, other.height) || width < margin || height < margin {
            return false;
        }
        let place = |step: usize, steps: usize, extent: usize| STILL_SEARCH + step * (extent - margin) / (steps - 1);
        let mut moved = Vec::with_capacity(STILL_PATCH_COLUMNS * STILL_PATCH_ROWS);
        for row in 0..STILL_PATCH_ROWS {
            for column in 0..STILL_PATCH_COLUMNS {
                moved.extend(self.displacement(other, place(column, STILL_PATCH_COLUMNS, width), place(row, STILL_PATCH_ROWS, height)));
            }
        }
        if moved.len() < STILL_MIN_PATCHES {
            return false;
        }
        moved.sort_by(f64::total_cmp);
        moved[moved.len() / 2] < STILL_DISPLACEMENT_SHARE * f64::from(self.width)
    }

    /// 📐️ Sub-pixel shift of one textured patch in `other`; `None` for a flat patch, the search rim for one not found.
    fn displacement(&self, other: &Self, left: usize, top: usize) -> Option<f64> {
        const SIDE: usize = 2 * STILL_SEARCH + 1;
        let patch = |image: &Self, x: usize, y: usize| {
            let mut values = [0.0f64; STILL_PATCH * STILL_PATCH];
            for (row, line) in values.chunks_exact_mut(STILL_PATCH).enumerate() {
                for (column, value) in line.iter_mut().enumerate() {
                    *value = f64::from(image.luma[(y + row) * image.width as usize + x + column]);
                }
            }
            let mean = values.iter().sum::<f64>() / values.len() as f64;
            values.iter_mut().for_each(|value| *value -= mean);
            values
        };
        let reference = patch(self, left, top);
        let energy = reference.iter().map(|value| value * value).sum::<f64>();
        if energy < STILL_MIN_VARIANCE * reference.len() as f64 {
            return None;
        }
        let mut costs = [0.0f64; SIDE * SIDE];
        for (index, cost) in costs.iter_mut().enumerate() {
            let candidate = patch(other, left + index % SIDE - STILL_SEARCH, top + index / SIDE - STILL_SEARCH);
            *cost = reference.iter().zip(&candidate).map(|(a, b)| (a - b) * (a - b)).sum();
        }
        let best = (0..costs.len()).min_by(|&a, &b| costs[a].total_cmp(&costs[b])).expect("search window");
        let (column, row) = (best % SIDE, best / SIDE);
        if costs[best] > STILL_MAX_RESIDUAL * energy || column == 0 || row == 0 || column == SIDE - 1 || row == SIDE - 1 {
            return Some(STILL_SEARCH as f64);
        }
        let refine = |before: f64, after: f64| {
            let curve = before - 2.0 * costs[best] + after;
            if curve > 0.0 { 0.5 * (before - after) / curve } else { 0.0 }
        };
        let x = column as f64 - STILL_SEARCH as f64 + refine(costs[best - 1], costs[best + 1]);
        let y = row as f64 - STILL_SEARCH as f64 + refine(costs[best - SIDE], costs[best + SIDE]);
        Some(x.hypot(y))
    }
}

/// 🎚️ Frame-ingestion policy shared by [`FrameSource::push_frame`] and [`FrameSource::push_video`]:
/// `stride` keeps every `stride`-th *offered* frame (applied only to the direct [`FrameSource::push_frame`]
/// entry point — [`FrameSource::push_video`] instead relies on the container-level stride already applied
/// by `crate::editor::remodeling::engine::video::extract_frames`, so it isn't double-applied), `max_frames` caps the total accepted
/// count (`0` = unbounded), and `min_sharpness`/`rolling_window` drive the relative blur gate: a frame is
/// rejected when its gradient-based sharpness score falls below `min_sharpness * median(last
/// rolling_window accepted scores)`, once at least 3 accepted frames exist to form a baseline. With `skip_still_frames` a
/// frame without movement against the last kept one of its stream is not kept; the sharper of the two stays.
#[derive(Clone, Debug, PartialEq, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct IngestParams {
    pub stride: u32,
    pub max_frames: u32,
    pub min_sharpness: f32,
    pub rolling_window: usize,
    pub skip_still_frames: bool,
}

impl Default for IngestParams {
    fn default() -> Self {
        Self { stride: 1, max_frames: 0, min_sharpness: 0.3, rolling_window: BLUR_GATE_ROLLING_WINDOW, skip_still_frames: true }
    }
}

/// 🚦️ What [`FrameSource::push_frame`]/[`FrameSource::push_video`] did with one offered frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameAcceptance {
    Accepted,
    RejectedStride,
    RejectedMaxFrames,
    RejectedBlur,
    RejectedStill,
    /// 🔁️ Kept in place of the less sharp frame `replaced` in `slot`, against which it shows no movement.
    ReplacedStill { slot: usize, replaced: u32 },
}

/// 📷️ The originating stream and optional calibration on the accepted image's pixel grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, semio_framework_value::RetireOwned)]
pub struct FrameCapture {
    pub stream: u32,
    /// 📍️ Exact row in the frozen original stream, absent for source-less engine inputs.
    pub source_row: Option<usize>,
    pub intrinsics: Option<remodeling_camera::Intrinsics>,
    /// 🔒️ Whether the user holds the calibration fixed.
    pub locked: bool,
}

impl FrameCapture {
    /// 🔭️ The stream whose lens the adjustment may refine: every one without a calibration the user locked.
    pub fn refinable_stream(&self) -> Option<u32> {
        (self.intrinsics.is_none() || !self.locked).then_some(self.stream)
    }

    /// 🆔 Combines the stream ordinal with the frame's index within that stream.
    pub fn entity(stream: u32, index: u32) -> u64 {
        (u64::from(stream) << 32) | u64::from(index)
    }
}

/// 🖼️ One accepted input frame with its capture, timestamp and measured sharpness.
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned)]
pub struct AcceptedFrame {
    pub index: u32,
    pub image: remodeling_image::ImageRgba8,
    pub timestamp_ms: f64,
    pub capture: FrameCapture,
    pub sharpness: f32,
}

/// ⚠️ Errors from this crate's own fallible entry points — currently just video ingestion, re-exporting
/// `crate::editor::remodeling::engine::video::VideoError` so callers get the precise failure (truncated container, unsupported
/// codec, malformed box, …) rather than a lossy wrapper.
#[derive(Clone, Debug, PartialEq)]
pub enum EngineError {
    Video(semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoError),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Video(e) => write!(f, "video ingest error: {e}"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoError> for EngineError {
    fn from(e: semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoError) -> Self {
        Self::Video(e)
    }
}

/// 📊️ Outcome of [`FrameSource::push_video`]: how many samples the container yielded, how many the
/// ingestion policy accepted vs. rejected (split by reason), and provenance from the probe.
#[derive(Clone, Debug, PartialEq)]
pub struct PushVideoReport {
    pub frames_extracted: u32,
    pub frames_accepted: u32,
    pub frames_rejected_blur: u32,
    pub frames_rejected_sampling: u32,
    pub frames_rejected_still: u32,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub duration_ms: f64,
}

/// 📏️ How many recent accepted sharpness scores the relative blur gate compares a frame against by default.
pub const BLUR_GATE_ROLLING_WINDOW: usize = 15;

const BLUR_GATE_MIN_SAMPLES: usize = 3;

/// 🌓️ Mean squared gradient relative to the squared mean brightness: halving the exposure halves every gradient too, so
/// without the division a dark photo counts as a blurred one. `0` for an empty or black frame.
pub fn relative_sharpness(gradient_energy: f64, luma: f64, pixels: usize) -> f32 {
    if pixels == 0 || luma <= 0.0 { 0.0 } else { (gradient_energy * pixels as f64 / (luma * luma)) as f32 }
}

/// 🧭️ Sharpness of a photo ([`relative_sharpness`] of its Scharr gradients): high for crisp edges, collapsing toward zero
/// for a flat or blurred frame, the same at every exposure. The relative blur gate thresholds against it.
pub fn sharpness_score(image: &remodeling_image::ImageRgba8) -> f32 {
    let gray = remodeling_image::ImageGray::from_rgba8_luma(image);
    let grad = remodeling_image::scharr_gradients(&gray);
    let energy = grad.gx.iter().zip(&grad.gy).map(|(&gx, &gy)| f64::from(gx * gx + gy * gy)).sum();
    relative_sharpness(energy, gray.data.iter().map(|&value| f64::from(value)).sum(), gray.data.len())
}

/// 🚦️ The ONE relative blur gate every ingestion runs (the engine's [`FrameSource`], a streamed import's ticks, the
/// in-process video sampler): once `rolling` holds [`BLUR_GATE_MIN_SAMPLES`] accepted scores, a frame whose `score`
/// falls below `min_sharpness` × their median (the middle element of the sorted copy) is refused; an admitted score
/// joins `rolling`, the oldest leaving past `window`. O(window) per frame, never a re-decode of an earlier frame.
pub fn blur_gate_admits(rolling: &mut Vec<f32>, window: usize, score: f32, min_sharpness: f32) -> bool {
    if rolling.len() >= BLUR_GATE_MIN_SAMPLES {
        let mut sorted = rolling.clone();
        sorted.sort_by(f32::total_cmp);
        if score < min_sharpness * sorted[sorted.len() / 2] {
            return false;
        }
    }
    if rolling.len() >= window.max(1) {
        rolling.remove(0);
    }
    rolling.push(score);
    true
}

/// 🏷️ Codec, dimensions and duration from the owned provider record.
#[cfg(any(test, feature = "testkit"))]
fn describe_probe(probe: &semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoProbe) -> (String, u32, u32, f64) {
    (format!("{:?}", probe.codec), probe.width, probe.height, probe.duration_ms)
}

/// 📥️ Accumulates accepted input frames for one reconstruction: the real ingestion point where
/// stride/max-frame sampling and the gradient-score blur-rejection gate actually run, for both
/// direct-frame ([`push_frame`](Self::push_frame)) and video ([`push_video`](Self::push_video)) input.
#[derive(semio_framework_value::RetireOwned)]
pub struct FrameSource {
    ingest: IngestParams,
    offered: u32,
    pub frames: Vec<AcceptedFrame>,
    rolling_scores: Vec<f32>,
    /// 🔎️ Per stream, the slot of its last kept frame and the picture movement is measured against.
    references: Vec<(u32, usize, MotionThumbnail)>,
}

impl FrameSource {
    /// 🆕️ An empty frame source under the given ingestion policy.
    pub fn new(ingest: IngestParams) -> Self {
        Self { ingest, offered: 0, frames: Vec::new(), rolling_scores: Vec::new(), references: Vec::new() }
    }

    /// 🔍️ Every frame accepted so far, in ingestion order.
    pub fn frames(&self) -> &[AcceptedFrame] {
        &self.frames
    }

    /// 🔢️ How many frames have been accepted so far.
    pub fn accepted_count(&self) -> usize {
        self.frames.len()
    }

    /// 📥️ Offers one directly-provided frame (e.g. an imported image sequence): applies this source's
    /// `stride`/`max_frames` sampling, then the relative blur gate.
    #[cfg(any(test, feature = "testkit"))]
    pub fn push_frame(&mut self, index: u32, image: remodeling_image::ImageRgba8, timestamp_ms: f64) -> FrameAcceptance {
        self.accept(index, image, timestamp_ms, true)
    }

    /// 🎞️ Probes `bytes` as a video container, lazily decodes sampled frames via
    /// `crate::editor::remodeling::engine::video::extract_frames` (container-level stride/max-frames/downscale already applied per
    /// `opts`), and offers each decoded frame through the same blur gate as [`push_frame`](Self::push_frame)
    /// (without re-applying this source's own stride counter, since the container already sampled).
    #[cfg(any(test, feature = "testkit"))]
    pub fn push_video(&mut self, bytes: &[u8], opts: &semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoIngestOptions) -> Result<PushVideoReport, EngineError> {
        let probe = semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::probe(bytes)?;
        let (codec, width, height, duration_ms) = describe_probe(&probe);
        let iter = semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::extract_frames(bytes, opts)?;
        let mut report = PushVideoReport { frames_extracted: 0, frames_accepted: 0, frames_rejected_blur: 0, frames_rejected_sampling: 0, frames_rejected_still: 0, codec, width, height, duration_ms };
        for extracted in iter {
            let extracted = extracted?;
            report.frames_extracted += 1;
            match self.accept(extracted.index, extracted.image, extracted.timestamp_ms, false) {
                FrameAcceptance::Accepted => report.frames_accepted += 1,
                FrameAcceptance::RejectedBlur => report.frames_rejected_blur += 1,
                FrameAcceptance::RejectedStride | FrameAcceptance::RejectedMaxFrames => report.frames_rejected_sampling += 1,
                FrameAcceptance::RejectedStill | FrameAcceptance::ReplacedStill { .. } => report.frames_rejected_still += 1,
            }
        }
        Ok(report)
    }

    /// 🚦️ Shared gate: optional stride counting, then `max_frames`, then the relative blur threshold
    /// against the rolling median of recently accepted scores.
    #[cfg(any(test, feature = "testkit"))]
    fn accept(&mut self, index: u32, image: remodeling_image::ImageRgba8, timestamp_ms: f64, apply_stride: bool) -> FrameAcceptance {
        let score = sharpness_score(&image);
        self.accept_with_sharpness(index, image, timestamp_ms, FrameCapture::default(), apply_stride, score)
    }

    /// 🚦️ The gate with a sharpness the caller measured: stride, stillness against the stream's last kept frame, cap, blur.
    pub fn accept_with_sharpness(&mut self, index: u32, image: remodeling_image::ImageRgba8, timestamp_ms: f64, capture: FrameCapture, apply_stride: bool, score: f32) -> FrameAcceptance {
        let offered = self.offered;
        self.offered += 1;
        if apply_stride {
            let stride = self.ingest.stride.max(1);
            if !offered.is_multiple_of(stride) {
                return FrameAcceptance::RejectedStride;
            }
        }
        let thumbnail = self.ingest.skip_still_frames.then(|| MotionThumbnail::of(&image));
        if let Some(thumbnail) = &thumbnail {
            if let Some(&(_, slot, _)) = self.references.iter().find(|(stream, _, reference)| *stream == capture.stream && reference.stays(thumbnail)) {
                if score <= self.frames[slot].sharpness {
                    return FrameAcceptance::RejectedStill;
                }
                let replaced = std::mem::replace(&mut self.frames[slot], AcceptedFrame { index, image, timestamp_ms, capture, sharpness: score }).index;
                return FrameAcceptance::ReplacedStill { slot, replaced };
            }
        }
        if self.ingest.max_frames != 0 && self.frames.len() as u32 >= self.ingest.max_frames {
            return FrameAcceptance::RejectedMaxFrames;
        }
        if !blur_gate_admits(&mut self.rolling_scores, self.ingest.rolling_window, score, self.ingest.min_sharpness) {
            return FrameAcceptance::RejectedBlur;
        }
        if let Some(thumbnail) = thumbnail {
            self.references.retain(|(stream, _, _)| *stream != capture.stream);
            self.references.push((capture.stream, self.frames.len(), thumbnail));
        }
        self.frames.push(AcceptedFrame { index, image, timestamp_ms, capture, sharpness: score });
        FrameAcceptance::Accepted
    }
}
// #endregion 🔖️Input
