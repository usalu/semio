//! 🔎 Bounded resumable candidate traversal for a revision-bound viewport preview.

/// 🔎 Progress over one immutable source and query, owned by the preview scheduler.
#[derive(Clone, Debug)]
pub struct PreviewScan<K> {
    key: K,
    len: usize,
    limit: usize,
    next: usize,
    emitted: usize,
}

/// ⏭️ The progress and work consumed by one scheduled turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScanTurn {
    pub examined: usize,
    pub emitted: usize,
    pub done: bool,
}

impl<K: Eq> PreviewScan<K> {
    /// 🆕 Starts a scan whose key identifies the source revision, crop, scale and other query inputs.
    pub fn new(key: K, len: usize, limit: usize) -> Self {
        Self { key, len, limit, next: 0, emitted: 0 }
    }

    /// 🔑 Reports whether retained output and this cursor still describe the requested query.
    pub fn matches(&self, key: &K, len: usize, limit: usize) -> bool {
        &self.key == key && self.len == len && self.limit == limit
    }

    /// ⏭️ Visits at most `budget` entries and emits at most the remaining total limit.
    pub fn step<T>(&mut self, key: &K, source: &[T], budget: usize, mut visible: impl FnMut(&T) -> bool, mut emit: impl FnMut(usize, &T)) -> Option<ScanTurn> {
        if !self.matches(key, source.len(), self.limit) {
            return None;
        }
        let start = self.next;
        let emitted = self.emitted;
        let end = self.next.saturating_add(budget).min(self.len);
        while self.next < end && self.emitted < self.limit {
            let index = self.next;
            self.next += 1;
            if visible(&source[index]) {
                emit(index, &source[index]);
                self.emitted += 1;
            }
        }
        Some(ScanTurn { examined: self.next - start, emitted: self.emitted - emitted, done: self.next == self.len || self.emitted == self.limit })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_turns_reach_visible_anchors_and_stop_at_limit() {
        let mut points = vec![false; 32];
        points.extend([true, true, true]);
        let mut scan = PreviewScan::new((1, 2), points.len(), 2);
        let mut found = Vec::new();
        for turn in 0..9 {
            let result = scan.step(&(1, 2), &points, 4, |point| *point, |index, _| found.push(index)).unwrap();
            assert!(result.examined <= 4);
            assert_eq!(result.done, turn == 8);
        }
        assert_eq!(found, [32, 33]);
        assert_eq!(scan.step(&(1, 2), &points, 4, |_| true, |_, _| panic!()).unwrap().examined, 0);
        assert!(scan.matches(&(1, 2), points.len(), 2));
        assert!(!scan.matches(&(2, 2), points.len(), 2));
        assert!(!scan.matches(&(1, 2), points.len(), 1));
        assert!(scan.step(&(2, 2), &points, 4, |_| true, |_, _| panic!()).is_none());
        assert!(scan.step(&(1, 2), &points[..2], 4, |_| true, |_, _| panic!()).is_none());
    }

    #[test]
    fn zero_budget_and_empty_or_zero_limit_are_safe() {
        let mut scan = PreviewScan::new(1, 1, 1);
        assert_eq!(scan.step(&1, &[true], 0, |_| true, |_, _| panic!()).unwrap(), ScanTurn { examined: 0, emitted: 0, done: false });
        let mut empty = PreviewScan::new(1, 0, 1);
        assert!(empty.step::<bool>(&1, &[], 1, |_| true, |_, _| panic!()).unwrap().done);
        let mut limited = PreviewScan::new(1, 1, 0);
        assert!(limited.step(&1, &[true], 1, |_| true, |_, _| panic!()).unwrap().done);
    }
}
