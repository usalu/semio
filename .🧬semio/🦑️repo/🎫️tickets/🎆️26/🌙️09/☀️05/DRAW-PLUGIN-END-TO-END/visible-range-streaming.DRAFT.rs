//! 🌳️ One-row streaming visible range with borrowed, potentially paged targets.

/// 🔒️ Opaque source and disclosure versions supplied by their real owner.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Version { pub source: u64, pub expansion: u64 }

/// 📃️ One selectable, already-visible row; endpoint matches are resolved against its complete path.
pub struct Row<'a, T: ?Sized> { pub target: &'a T, pub anchor: bool, pub endpoint: bool }

/// 🚦️ `Consumed` and `Ready` consume the offered row; `Blocked` leaves it with the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Offer { Consumed, Blocked, Ready, AlreadyReady, Stale, Cancelled, MissingEndpoint, DuplicateEndpoint, SelectionLimit, Allocation }

/// 📦️ Private result custody until the caller validates and commits the exact source.
pub struct StreamRange<'a, T: ?Sized> {
    version: Version,
    selected: Vec<&'a T>,
    seen_anchor: bool,
    seen_endpoint: bool,
    collecting: bool,
    terminal: Option<Offer>,
    max_selected: usize,
}

impl<'a, T: ?Sized> StreamRange<'a, T> {
    /// 🎟️ Creates an empty range under the caller’s already-captured authority.
    pub fn new(version: Version, max_selected: usize) -> Self {
        Self { version, selected: Vec::new(), seen_anchor: false, seen_endpoint: false, collecting: false, terminal: None, max_selected }
    }

    /// ⏭️ Accepts at most one row; a zero work or insufficient selection grant consumes nothing.
    pub fn offer(&mut self, row: Row<'a, T>, work: usize, selection_grant: usize, current: Version, cancelled: bool) -> Offer {
        if cancelled { self.terminal = Some(Offer::Cancelled); return Offer::Cancelled; }
        if current != self.version { self.terminal = Some(Offer::Stale); return Offer::Stale; }
        if let Some(terminal) = self.terminal { return if terminal == Offer::Ready { Offer::AlreadyReady } else { terminal }; }
        if work == 0 { return Offer::Blocked; }
        if (row.anchor && self.seen_anchor) || (row.endpoint && self.seen_endpoint) {
            self.terminal = Some(Offer::DuplicateEndpoint);
            return Offer::DuplicateEndpoint;
        }
        let collecting = self.collecting || row.anchor || row.endpoint;
        if collecting && self.selected.len() >= self.max_selected {
            self.terminal = Some(Offer::SelectionLimit);
            return Offer::SelectionLimit;
        }
        if collecting && self.selected.len() >= selection_grant { return Offer::Blocked; }
        if collecting && self.selected.try_reserve(1).is_err() {
            self.terminal = Some(Offer::Allocation);
            return Offer::Allocation;
        }
        if collecting { self.selected.push(row.target); }
        self.seen_anchor |= row.anchor;
        self.seen_endpoint |= row.endpoint;
        self.collecting = collecting;
        if self.seen_anchor && self.seen_endpoint {
            self.collecting = false;
            self.terminal = Some(Offer::Ready);
            Offer::Ready
        } else { Offer::Consumed }
    }

    /// 🛑️ Ends an exhausted source without accepting a partial interval.
    pub fn end(&mut self, current: Version, cancelled: bool) -> Offer {
        if cancelled { self.terminal = Some(Offer::Cancelled); }
        else if current != self.version { self.terminal = Some(Offer::Stale); }
        else if self.terminal.is_none() { self.terminal = Some(Offer::MissingEndpoint); }
        self.terminal.unwrap()
    }

    /// 🏁️ Rechecks the original version before handing off the whole borrowed batch.
    pub fn finish(self, current: Version, cancelled: bool) -> Result<Vec<&'a T>, Offer> {
        if cancelled { return Err(Offer::Cancelled); }
        if current != self.version { return Err(Offer::Stale); }
        if self.terminal != Some(Offer::Ready) { return Err(self.terminal.unwrap_or(Offer::MissingEndpoint)); }
        Ok(self.selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const V: Version = Version { source: 4, expansion: 8 };
    struct Chunked<'a> { chunks: &'a [&'a str] }
    fn row<'a>(target: &'a Chunked<'a>, anchor: bool, endpoint: bool) -> Row<'a, Chunked<'a>> { Row { target, anchor, endpoint } }

    #[test]
    fn reverse_range_borrows_chunked_targets_and_retries_blocked_row() {
        let ids = [Chunked { chunks: &["a", "α"] }, Chunked { chunks: &["b"] }, Chunked { chunks: &["c", "γ"] }];
        let mut job = StreamRange::new(V, 3);
        assert_eq!(job.offer(row(&ids[0], false, true), 0, 3, V, false), Offer::Blocked);
        assert_eq!(job.offer(row(&ids[0], false, true), 1, 0, V, false), Offer::Blocked);
        assert_eq!(job.offer(row(&ids[0], false, true), 1, 1, V, false), Offer::Consumed);
        assert_eq!(job.offer(row(&ids[1], false, false), 1, 1, V, false), Offer::Blocked);
        assert_eq!(job.offer(row(&ids[1], false, false), 1, 2, V, false), Offer::Consumed);
        assert_eq!(job.offer(row(&ids[2], true, false), 1, 3, V, false), Offer::Ready);
        assert_eq!(job.offer(row(&ids[2], true, false), 1, 3, V, false), Offer::AlreadyReady);
        let result = job.finish(V, false).unwrap();
        assert_eq!(result.len(), 3); for i in 0..3 { assert!(std::ptr::eq(result[i], &ids[i])); }
        assert_eq!(result[0].chunks, &["a", "α"]);
    }

    #[test]
    fn terminal_refusals_never_produce_a_partial_batch() {
        let id = Chunked { chunks: &["id"] };
        let mut stale = StreamRange::new(V, 2);
        assert_eq!(stale.offer(row(&id, true, false), 1, 2, V, false), Offer::Consumed);
        assert_eq!(stale.offer(row(&id, false, true), 1, 2, Version { source: 4, expansion: 9 }, false), Offer::Stale);
        assert!(matches!(stale.finish(V, false), Err(Offer::Stale)));
        let mut cancelled = StreamRange::new(V, 2);
        assert_eq!(cancelled.offer(row(&id, true, false), 1, 2, V, false), Offer::Consumed);
        assert_eq!(cancelled.end(V, true), Offer::Cancelled);
        assert!(matches!(cancelled.finish(V, false), Err(Offer::Cancelled)));
        let mut missing = StreamRange::new(V, 2);
        assert_eq!(missing.offer(row(&id, true, false), 1, 2, V, false), Offer::Consumed);
        assert_eq!(missing.end(V, false), Offer::MissingEndpoint);
        let mut limited = StreamRange::new(V, 1);
        assert_eq!(limited.offer(row(&id, true, false), 1, 1, V, false), Offer::Consumed);
        assert_eq!(limited.offer(row(&id, false, true), 1, 2, V, false), Offer::SelectionLimit);
        let mut same = StreamRange::new(V, 1);
        assert_eq!(same.offer(row(&id, true, true), 1, 1, V, false), Offer::Ready);
        assert_eq!(same.finish(V, false).unwrap().len(), 1);
    }
}
