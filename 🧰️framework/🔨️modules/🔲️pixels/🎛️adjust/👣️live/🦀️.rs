//! 👣️ A retouch stroke in flight over a whole layer, one point at a time, by the released kernels themselves: the samples
//! hold what releasing the stroke now would write, and a point costs its own stamps.
use crate::job::check_window;
use crate::retouch::{union, BrushJob, BrushWindow, DabTrail, SmudgeStroke};
use crate::schema::{AdjustError, Retouch, Stroke};
use semio_framework_pixels_tiles::Rect;

enum State {
    Brush(Box<BrushJob>),
    Smudge { stroke: Option<SmudgeStroke>, pixels: Vec<u8> },
}

/// 🖌️ The brush of a stroke in flight: size in sixteenths of a pixel, hardness and strength.
#[derive(Clone, Copy, Debug)]
pub struct LiveBrush {
    pub size: u32,
    pub hardness: u8,
    pub strength: u8,
}

pub struct LiveRetouch {
    brush: LiveBrush,
    width: u32,
    height: u32,
    selection: Option<Vec<u8>>,
    trail: DabTrail,
    state: State,
}

impl LiveRetouch {
    /// 🚦️ A stroke over the `width` by `height` layer whose samples are `original`, clipped to `selection`.
    pub fn new(retouch: Retouch, brush: LiveBrush, (width, height): (u32, u32), original: Vec<u8>, selection: Option<Vec<u8>>) -> Result<Self, AdjustError> {
        let full = Rect { x: 0, y: 0, width, height };
        check_window(full, &original, selection.as_deref())?;
        let state = if retouch == Retouch::Smudge {
            State::Smudge { stroke: None, pixels: original }
        } else {
            let source = match retouch {
                Retouch::Clone { offset } | Retouch::Heal { offset } => Some(moved(&original, (width, height), offset)),
                _ => None,
            };
            let stroke = Stroke { points: vec![[0, 0]], size: brush.size, hardness: brush.hardness, strength: brush.strength };
            State::Brush(Box::new(BrushJob::new(retouch, &stroke, (width, height), BrushWindow { rect: full, pixels: original, source, selection: selection.clone() })?))
        };
        Ok(Self { brush, width, height, selection, trail: DabTrail::new(brush.size), state })
    }

    /// 🪟️ The layer as the stroke so far leaves it.
    pub fn pixels(&self) -> &[u8] {
        match &self.state {
            State::Brush(job) => job.current(),
            State::Smudge { pixels, .. } => pixels,
        }
    }

    /// ✍️ Appends a point in sixteenths of a pixel; answers the rectangle whose samples may have changed.
    pub fn extend(&mut self, point: [i32; 2]) -> Result<Option<Rect>, AdjustError> {
        let mut dabs = Vec::new();
        self.trail.extend(point.map(i64::from), &mut dabs)?;
        let mut changed: Option<Rect> = None;
        for dab in dabs {
            let rect = match &mut self.state {
                State::Brush(job) => job.extend(dab),
                State::Smudge { stroke: None, .. } => {
                    let first = Stroke { points: vec![[dab[0] as i32, dab[1] as i32]], size: self.brush.size, hardness: self.brush.hardness, strength: self.brush.strength };
                    let started = SmudgeStroke::new(&first, (self.width, self.height))?;
                    if let State::Smudge { stroke, .. } = &mut self.state {
                        *stroke = Some(started);
                    }
                    None
                }
                State::Smudge { stroke: Some(stroke), pixels } => {
                    stroke.follow(dab);
                    let step = stroke.steps() - 1;
                    match stroke.window(step) {
                        Some(rect) => {
                            let mut window = cut(pixels, self.width, rect, 4);
                            let selection = self.selection.as_deref().map(|selection| cut(selection, self.width, rect, 1));
                            stroke.apply(step, &mut window, selection.as_deref())?;
                            paste(pixels, self.width, rect, &window);
                            Some(rect)
                        }
                        None => None,
                    }
                }
            };
            changed = match (changed, rect) {
                (Some(a), Some(b)) => Some(union(a, b)),
                (a, b) => a.or(b),
            };
        }
        Ok(changed)
    }
}

fn cut(samples: &[u8], width: u32, rect: Rect, channels: usize) -> Vec<u8> {
    (rect.y..rect.y + rect.height).flat_map(|row| {
        let from = (row as usize * width as usize + rect.x as usize) * channels;
        samples[from..from + rect.width as usize * channels].iter().copied()
    }).collect()
}

fn paste(samples: &mut [u8], width: u32, rect: Rect, window: &[u8]) {
    let length = rect.width as usize * 4;
    for (row, line) in window.chunks_exact(length).enumerate() {
        let to = ((rect.y as usize + row) * width as usize + rect.x as usize) * 4;
        samples[to..to + length].copy_from_slice(line);
    }
}

/// 📤️ [`clone_source`](crate::clone_source) of a whole image: the samples `offset` away from each pixel, zero outside.
fn moved(samples: &[u8], (width, height): (u32, u32), [dx, dy]: [i32; 2]) -> Vec<u8> {
    let mut out = vec![0; samples.len()];
    let (width, height, dx, dy) = (i64::from(width), i64::from(height), i64::from(dx), i64::from(dy));
    let (left, right) = ((-dx).max(0), width.min(width - dx));
    for y in (-dy).max(0)..height.min(height - dy) {
        if right <= left {
            break;
        }
        let (from, to) = ((((y + dy) * width + left + dx) * 4) as usize, ((y * width + left) * 4) as usize);
        let length = ((right - left) * 4) as usize;
        out[to..to + length].copy_from_slice(&samples[from..from + length]);
    }
    out
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
