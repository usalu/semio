//! 🌳️ Standalone resumable visible-row interval; the caller owns snapshot and commit authority.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version { pub revision: u64, pub expansion: u64 }

#[derive(Clone, Copy, Debug)]
pub struct Row<'a> { pub parent: Option<usize>, pub ordinal: usize, pub open: bool, pub target: Option<&'a str> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal { InvalidTree, MissingEndpoint, DepthLimit, SelectionLimit, Allocation }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Pending, Ready, Stale, Cancelled, Refused(Refusal) }

struct Frame { index: Option<usize>, visible: bool, open: bool, last: Option<usize> }

pub struct VisibleRange<'a> {
    rows: &'a [Row<'a>], version: Version, anchor: usize, target: usize,
    at: usize, root_last: Option<usize>, frames: Vec<Frame>, selected: Vec<&'a str>,
    endpoints: u8, collecting: bool, status: Status, max_depth: usize, max_selected: usize,
}

impl<'a> VisibleRange<'a> {
    /// 🎟️ Endpoints are row indices resolved against the same immutable revision by the caller.
    pub fn new(rows: &'a [Row<'a>], version: Version, anchor: usize, target: usize, max_depth: usize, max_selected: usize) -> Self {
        Self { rows, version, anchor, target, at: 0, root_last: None, frames: Vec::new(), selected: Vec::new(), endpoints: 0, collecting: false, status: Status::Pending, max_depth, max_selected }
    }

    /// ⏭️ Spend at most `work` row visits and ancestor pops and retain at most `selection_grant` targets.
    pub fn advance(&mut self, work: usize, selection_grant: usize, current: Version, cancelled: bool) -> Status {
        if cancelled { self.status = Status::Cancelled; self.selected.clear(); return self.status; }
        if current != self.version { self.status = Status::Stale; self.selected.clear(); return self.status; }
        if self.status != Status::Pending { return self.status; }
        let mut spent = 0;
        while self.at < self.rows.len() && spent < work {
            let row = self.rows[self.at];
            while self.frames.last().is_some_and(|frame| frame.index != row.parent) {
                self.frames.pop(); spent += 1;
                if spent == work { return Status::Pending; }
            }
            if row.parent.is_some() && self.frames.last().map(|frame| frame.index) != Some(row.parent) { self.status = Status::Refused(Refusal::InvalidTree); return self.status; }
            let (parent_visible, parent_open, last) = self.frames.last().map_or((true, true, self.root_last), |frame| (frame.visible, frame.open, frame.last));
            if last.is_some_and(|value| row.ordinal <= value) { self.status = Status::Refused(Refusal::InvalidTree); return self.status; }
            let visible = parent_visible && parent_open;
            let endpoint = self.at == self.anchor || self.at == self.target;
            let collecting = self.collecting || (visible && row.target.is_some() && endpoint && self.endpoints == 0);
            let adds = collecting && visible && row.target.is_some();
            if adds && self.selected.len() >= self.max_selected { self.status = Status::Refused(Refusal::SelectionLimit); return self.status; }
            if adds && self.selected.len() >= selection_grant { return Status::Pending; }
            if self.frames.len() >= self.max_depth { self.status = Status::Refused(Refusal::DepthLimit); return self.status; }
            if self.frames.try_reserve(1).is_err() || (adds && self.selected.try_reserve(1).is_err()) { self.status = Status::Refused(Refusal::Allocation); return self.status; }
            if let Some(parent) = self.frames.last_mut() { parent.last = Some(row.ordinal); } else { self.root_last = Some(row.ordinal); }
            self.collecting = collecting;
            if adds { self.selected.push(row.target.unwrap()); }
            if visible && row.target.is_some() && endpoint {
                self.endpoints += if self.anchor == self.target { 2 } else { 1 };
                if self.endpoints == 2 { self.collecting = false; }
            }
            self.frames.push(Frame { index: Some(self.at), visible, open: row.open, last: None });
            self.at += 1; spent += 1;
            if self.endpoints == 2 { self.status = Status::Ready; return self.status; }
        }
        if self.at == self.rows.len() { self.status = Status::Refused(Refusal::MissingEndpoint); }
        self.status
    }

    /// 🏁️ Revalidate the caller-owned version before extracting the one final result.
    pub fn finish(self, current: Version, cancelled: bool) -> Result<Vec<&'a str>, Status> {
        if cancelled { return Err(Status::Cancelled); }
        if current != self.version { return Err(Status::Stale); }
        if self.status != Status::Ready { return Err(self.status); }
        Ok(self.selected)
    }
}
