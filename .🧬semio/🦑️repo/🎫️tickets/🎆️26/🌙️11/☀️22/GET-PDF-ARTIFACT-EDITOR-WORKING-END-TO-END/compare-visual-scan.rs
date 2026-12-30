//! 🖼️ Resumable comparison of two opaque RGBA rasters in the same page coordinates.

use std::num::NonZeroUsize;

/// 📐️ The count and half-open pixel bounds of the visible difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisualDifference {
    pub bounds: [usize; 4],
    pub changed_pixels: usize,
}

/// ⏱️ The progress or final result of one scan turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanStep {
    Progress { scanned: usize, total: usize },
    Complete(Option<VisualDifference>),
}

/// 🔎️ Owns the exact two rasters until scanning completes or the caller cancels.
pub struct VisualScan {
    width: usize,
    earlier: Vec<u8>,
    current: Vec<u8>,
    scanned: usize,
    difference: Option<VisualDifference>,
}

impl VisualScan {
    /// 📏️ Accepts exact, already aligned and composited rasters with four bytes per pixel.
    pub fn new(width: usize, height: usize, earlier: Vec<u8>, current: Vec<u8>) -> Option<Self> {
        let bytes = NonZeroUsize::new(width.checked_mul(height)?.checked_mul(4)?)?.get();
        if earlier.len() != bytes || current.len() != bytes { return None; }
        Some(Self { width, earlier, current, scanned: 0, difference: None })
    }

    /// ▶️ Visits at most the allotted pixels and exposes a difference only after all pixels are visited.
    pub fn step(&mut self, budget: NonZeroUsize) -> ScanStep {
        let total = self.earlier.len() / 4;
        let end = self.scanned.saturating_add(budget.get()).min(total);
        let bytes = 4 * self.scanned..4 * end;
        let earlier = self.earlier[bytes.clone()].chunks_exact(4);
        let current = self.current[bytes].chunks_exact(4);
        for (index, (left, right)) in earlier.zip(current).enumerate() {
            if left == right { continue; }
            let at = self.scanned + index;
            let (x, y) = (at % self.width, at / self.width);
            let change = self.difference.get_or_insert(VisualDifference { bounds: [x, y, x + 1, y + 1], changed_pixels: 0 });
            let [left, top, right, bottom] = change.bounds;
            change.bounds = [left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1)];
            change.changed_pixels += 1;
        }
        self.scanned = end;
        if end == total { ScanStep::Complete(self.difference) } else { ScanStep::Progress { scanned: end, total } }
    }
}
