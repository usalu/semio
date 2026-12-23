//! ⚙️ One effect over one window in bounded steps, and the tile-aligned windows of a region.
use crate::effect::Kernel;
use crate::schema::{AdjustError, Effect};
use semio_framework_pixels_tiles::{Progress, Rect, MAXIMUM_SIDE, TILE_SIDE};

pub(crate) fn check_window(rect: Rect, pixels: &[u8], coverage: Option<&[u8]>) -> Result<usize, AdjustError> {
    let fits = |start: u32, length: u32| length > 0 && start.checked_add(length).is_some_and(|end| end <= MAXIMUM_SIDE);
    if !fits(rect.x, rect.width) || !fits(rect.y, rect.height) {
        return Err(AdjustError::Region);
    }
    let count = rect.width as usize * rect.height as usize;
    if pixels.len() != count * 4 || coverage.is_some_and(|coverage| coverage.len() != count) {
        return Err(AdjustError::Samples);
    }
    Ok(count)
}

/// 🧵️ One effect over one window, a bounded number of pixels per step. Dropping the job cancels it.
pub struct EffectJob {
    kernel: Kernel,
    rect: Rect,
    pixels: Vec<u8>,
    coverage: Option<Vec<u8>>,
    at: usize,
    total: usize,
}

impl EffectJob {
    /// 🚦️ Takes the window's samples and, when a selection clips it, its coverage bytes.
    pub fn new(effect: &Effect, rect: Rect, pixels: Vec<u8>, coverage: Option<Vec<u8>>) -> Result<Self, AdjustError> {
        let total = check_window(rect, &pixels, coverage.as_deref())?;
        Ok(Self { kernel: Kernel::new(effect)?, rect, pixels, coverage, at: 0, total })
    }

    /// ⏱️ Changes at most `maximum_pixels` further pixels.
    pub fn advance(&mut self, maximum_pixels: usize) -> Progress {
        let end = self.total.min(self.at.saturating_add(maximum_pixels.max(1)));
        let width = self.rect.width as usize;
        for at in self.at..end {
            let coverage = self.coverage.as_ref().map_or(255, |coverage| coverage[at]);
            self.kernel.apply(&mut self.pixels[at * 4..at * 4 + 4], self.rect.x + (at % width) as u32, self.rect.y + (at / width) as u32, coverage);
        }
        self.at = end;
        Progress { completed: end, total: self.total, done: end == self.total }
    }

    /// 📤️ The changed samples of a finished job.
    pub fn into_result(self) -> Result<Vec<u8>, AdjustError> {
        if self.at == self.total {
            Ok(self.pixels)
        } else {
            Err(AdjustError::Unfinished)
        }
    }
}

/// ▶️ Runs an effect on a whole window at once.
pub fn apply_effect(effect: &Effect, rect: Rect, pixels: Vec<u8>, coverage: Option<Vec<u8>>) -> Result<Vec<u8>, AdjustError> {
    let mut job = EffectJob::new(effect, rect, pixels, coverage)?;
    while !job.advance((TILE_SIDE * TILE_SIDE) as usize).done {}
    job.into_result()
}

/// 🔲️ The tile-aligned windows that cover `region`, row major.
pub fn tile_windows(region: Rect) -> Vec<Rect> {
    let next = |at: u32| (at / TILE_SIDE + 1) * TILE_SIDE;
    let (right, bottom) = (region.x + region.width, region.y + region.height);
    let mut windows = Vec::new();
    let mut y = region.y;
    while y < bottom {
        let mut x = region.x;
        while x < right {
            windows.push(Rect { x, y, width: right.min(next(x)) - x, height: bottom.min(next(y)) - y });
            x = next(x);
        }
        y = next(y);
    }
    windows
}
