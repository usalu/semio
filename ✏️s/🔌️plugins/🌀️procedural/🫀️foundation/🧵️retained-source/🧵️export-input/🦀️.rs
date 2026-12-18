//! 🧾️ Committed-revision evidence for a mounted Generation 2D evaluation.

#[derive(Clone, Copy)]
pub struct ExportHopToken {
    pub store: u64,
    pub revision: [u8; 32],
    pub run: (u64, u32),
    pub hop: u64,
}

#[derive(Default)]
pub struct ExportEvaluationProof {
    pending: Option<(u64, [u8; 32], (u64, u32), u64)>,
    confirmed: bool,
    settled: Option<(u64, [u8; 32])>,
    failed: Option<(u64, [u8; 32])>,
    provisional: bool,
}

impl ExportEvaluationProof {
    pub fn begin(&mut self, store: u64, revision: [u8; 32], run: (u64, u32), hop: u64, provisional: bool) {
        self.pending = Some((store, revision, run, hop));
        self.confirmed = false;
        self.settled = None;
        self.failed = None;
        self.provisional = provisional;
    }

    pub fn confirm(&mut self, store: u64, revision: [u8; 32], run: (u64, u32), hop: u64) {
        if self.pending == Some((store, revision, run, hop)) && !self.provisional { self.confirmed = true; }
    }

    pub fn complete(&mut self, store: u64, revision: [u8; 32], run: (u64, u32), in_flight: u64, failed: bool) {
        if self.pending.is_some_and(|(held_store, held_revision, held_run, _)| held_store == store && held_revision == revision && held_run == run) {
            if self.confirmed && !self.provisional && in_flight == 0 {
                self.pending = None;
                if failed { self.failed = Some((store, revision)); } else { self.settled = Some((store, revision)); }
            } else {
                self.confirmed = false;
            }
        }
    }

    pub fn awaiting(&self, revision: [u8; 32], run: (u64, u32)) -> bool {
        self.pending.is_some_and(|(_, held_revision, held_run, _)| held_revision == revision && held_run == run)
            && !self.provisional && !self.confirmed
    }

    pub fn cancel(&mut self, store: u64, revision: [u8; 32], run: (u64, u32), hop: u64) {
        if self.pending == Some((store, revision, run, hop)) { self.invalidate(); }
    }

    pub fn complete_run(&mut self, revision: [u8; 32], run: (u64, u32), in_flight: u64, failed: bool) {
        if let Some((store, _, _, _)) = self.pending { self.complete(store, revision, run, in_flight, failed); }
    }

    pub fn authorizes(&self, store: u64, revision: [u8; 32]) -> bool {
        self.pending.is_none() && self.settled == Some((store, revision))
    }

    pub fn failed(&self, store: u64, revision: [u8; 32]) -> bool {
        self.pending.is_none() && self.failed == Some((store, revision))
    }

    pub fn invalidate(&mut self) {
        self.pending = None;
        self.confirmed = false;
        self.settled = None;
        self.failed = None;
        self.provisional = false;
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
