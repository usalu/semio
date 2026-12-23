//! 🧮️ The one bounded pixel job of the kernel mutations (filter effects, gradient fills and retouch strokes) over a whole
//! RGBA8 image, shared by the cold replay of each leaf and by the retained host. Dropping the job cancels it.

use semio_framework_pixels_adjust::{brush_reach, clone_source, stroke_region, AdjustError, BrushJob, BrushWindow, Effect, EffectJob, Kernel, Progress, Rect, Retouch, SmudgeStroke, Stroke};

/// 🎯️ What one kernel job does to its image.
#[derive(Clone, Debug, PartialEq)]
pub enum RasterKernelIntent {
    Effect(Effect),
    MaskGradient(Effect),
    Retouch(Retouch, Stroke),
}

enum State {
    Effect(Box<EffectJob>),
    Mask { pixels: Vec<u8>, coverage: Option<Vec<u8>>, kernel: Box<Kernel>, at: usize },
    Brush { pixels: Vec<u8>, job: Box<BrushJob>, rect: Rect },
    Smudge { pixels: Vec<u8>, selection: Option<Vec<u8>>, stroke: Box<SmudgeStroke>, step: usize },
    Done(Vec<u8>),
}

/// 🧵️ One kernel intent over one image in bounded steps.
pub struct RasterKernelJob {
    width: u32,
    state: Option<State>,
    total: usize,
}

fn cut(pixels: &[u8], width: u32, height: u32, channels: usize, x: i64, y: i64, rect_width: u32, rect_height: u32) -> Vec<u8> {
    let mut window = vec![0; rect_width as usize * rect_height as usize * channels];
    for row in 0..i64::from(rect_height) {
        let source_y = y + row;
        if source_y < 0 || source_y >= i64::from(height) {
            continue;
        }
        let from = x.max(0);
        let to = (x + i64::from(rect_width)).min(i64::from(width));
        if from >= to {
            continue;
        }
        let start = (source_y as usize * width as usize + from as usize) * channels;
        let target = (row as usize * rect_width as usize + (from - x) as usize) * channels;
        let length = (to - from) as usize * channels;
        window[target..target + length].copy_from_slice(&pixels[start..start + length]);
    }
    window
}

fn paste(pixels: &mut [u8], width: u32, rect: Rect, window: &[u8]) {
    let length = rect.width as usize * 4;
    for (row, samples) in window.chunks_exact(length).enumerate() {
        let start = ((rect.y as usize + row) * width as usize + rect.x as usize) * 4;
        pixels[start..start + length].copy_from_slice(samples);
    }
}

/// 🌗️ Blends the grey of a gradient's colour into a mask's coverage, weighted by the colour's alpha and the selection.
fn shade_mask(kernel: &Kernel, pixel: &mut [u8], x: u32, y: u32, coverage: u8) {
    let mut color = [0_u8; 4];
    kernel.apply(&mut color, x, y, 255);
    let grey = (2126 * u32::from(color[0]) + 7152 * u32::from(color[1]) + 722 * u32::from(color[2]) + 5000) / 10_000;
    let weight = (u32::from(color[3]) * u32::from(coverage) + 127) / 255;
    pixel[3] = ((u32::from(pixel[3]) * (255 - weight) + grey * weight + 127) / 255) as u8;
}

impl RasterKernelJob {
    /// 🚦️ A job over the `width × height` straight RGBA8 `pixels`, clipped to one coverage byte per pixel.
    pub fn new(intent: &RasterKernelIntent, width: u32, height: u32, pixels: Vec<u8>, selection: Option<Vec<u8>>) -> Result<Self, AdjustError> {
        let count = width as usize * height as usize;
        if pixels.len() != count * 4 || selection.as_ref().is_some_and(|selection| selection.len() != count) {
            return Err(AdjustError::Samples);
        }
        let whole = Rect { x: 0, y: 0, width, height };
        let (state, total) = match intent {
            RasterKernelIntent::Effect(effect) => (State::Effect(Box::new(EffectJob::new(effect, whole, pixels, selection)?)), count),
            RasterKernelIntent::MaskGradient(effect) => (State::Mask { pixels, coverage: selection, kernel: Box::new(Kernel::new(effect)?), at: 0 }, count),
            RasterKernelIntent::Retouch(Retouch::Smudge, stroke) => {
                let smudge = SmudgeStroke::new(stroke, (width, height))?;
                let steps = smudge.steps();
                (State::Smudge { pixels, selection, stroke: Box::new(smudge), step: 0 }, steps)
            }
            RasterKernelIntent::Retouch(retouch, stroke) => match stroke_region(stroke, width, height)? {
                None => (State::Done(pixels), 0),
                Some(rect) => {
                    let reach = brush_reach(*retouch, stroke.size, (width, height), rect);
                    let window = cut(&pixels, width, height, 4, reach.x.into(), reach.y.into(), reach.width, reach.height);
                    let source = match retouch {
                        Retouch::Clone { offset } => {
                            let [x, y, moved_width, moved_height] = clone_source(rect, *offset);
                            Some(cut(&pixels, width, height, 4, x, y, moved_width as u32, moved_height as u32))
                        }
                        Retouch::Heal { offset } => Some(cut(&pixels, width, height, 4, i64::from(reach.x) + i64::from(offset[0]), i64::from(reach.y) + i64::from(offset[1]), reach.width, reach.height)),
                        _ => None,
                    };
                    let selected = selection.as_ref().map(|selection| cut(selection, width, height, 1, rect.x.into(), rect.y.into(), rect.width, rect.height));
                    let job = BrushJob::new(*retouch, stroke, (width, height), BrushWindow { rect, pixels: window, source, selection: selected })?;
                    (State::Brush { pixels, job: Box::new(job), rect }, rect.width as usize * rect.height as usize)
                }
            },
        };
        Ok(Self { width, state: Some(state), total })
    }

    /// ⏱️ Changes about `maximum_pixels` further pixels; a smudge takes one stamp per call.
    pub fn advance(&mut self, maximum_pixels: usize) -> Result<Progress, AdjustError> {
        let maximum = maximum_pixels.max(1);
        let total = self.total;
        let (completed, next) = match self.state.take().ok_or(AdjustError::Unfinished)? {
            State::Effect(mut job) => {
                let progress = job.advance(maximum);
                (progress.completed, if progress.done { State::Done(job.into_result()?) } else { State::Effect(job) })
            }
            State::Mask { mut pixels, coverage, kernel, at } => {
                let end = total.min(at.saturating_add(maximum));
                let width = self.width as usize;
                for index in at..end {
                    let selected = coverage.as_ref().map_or(255, |coverage| coverage[index]);
                    shade_mask(&kernel, &mut pixels[index * 4..index * 4 + 4], (index % width) as u32, (index / width) as u32, selected);
                }
                (end, if end == total { State::Done(pixels) } else { State::Mask { pixels, coverage, kernel, at: end } })
            }
            State::Brush { mut pixels, mut job, rect } => {
                let progress = job.advance(maximum);
                let completed = if progress.total == 0 { total } else { (progress.completed as u128 * total as u128 / progress.total as u128) as usize };
                if progress.done {
                    paste(&mut pixels, self.width, rect, &job.into_result()?);
                    (total, State::Done(pixels))
                } else {
                    (completed, State::Brush { pixels, job, rect })
                }
            }
            State::Smudge { mut pixels, selection, stroke, step } => {
                if let Some(rect) = stroke.window(step) {
                    let height = (pixels.len() / 4 / self.width as usize) as u32;
                    let mut window = cut(&pixels, self.width, height, 4, rect.x.into(), rect.y.into(), rect.width, rect.height);
                    let selected = selection.as_ref().map(|selection| cut(selection, self.width, height, 1, rect.x.into(), rect.y.into(), rect.width, rect.height));
                    stroke.apply(step, &mut window, selected.as_deref())?;
                    paste(&mut pixels, self.width, rect, &window);
                }
                let step = step + 1;
                (step.min(total), if step >= total { State::Done(pixels) } else { State::Smudge { pixels, selection, stroke, step } })
            }
            State::Done(pixels) => (total, State::Done(pixels)),
        };
        let done = matches!(next, State::Done(_));
        self.state = Some(next);
        Ok(Progress { completed, total, done })
    }

    /// 📤️ The changed image of a finished job.
    pub fn into_pixels(self) -> Result<Vec<u8>, AdjustError> {
        match self.state {
            Some(State::Done(pixels)) => Ok(pixels),
            _ => Err(AdjustError::Unfinished),
        }
    }

    /// ▶️ Runs a whole job at once, for cold replay.
    pub fn run(intent: &RasterKernelIntent, width: u32, height: u32, pixels: Vec<u8>, selection: Option<Vec<u8>>) -> Result<Vec<u8>, AdjustError> {
        let mut job = Self::new(intent, width, height, pixels, selection)?;
        while !job.advance(65_536)?.done {}
        job.into_pixels()
    }
}
