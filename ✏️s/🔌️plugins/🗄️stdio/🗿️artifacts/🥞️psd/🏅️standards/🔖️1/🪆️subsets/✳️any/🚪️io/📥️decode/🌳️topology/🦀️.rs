//! 🌳️ Strict incremental validation of the original decoded section stream.
use super::{PsdDecoder, PsdError, PsdLayer};

/// 🧩️ A provisional event in original bottom-to-top order.
pub enum PsdTopologyEvent<'a> {
    BeginGroup { depth: usize },
    Layer { depth: usize, layer: &'a PsdLayer },
    EndGroup { depth: usize, layer: &'a PsdLayer, open: bool },
}

/// 🧾️ Work consumed and a provisional event or terminal refusal.
pub struct PsdTopologyTurn<'a> {
    pub work: usize,
    pub done: bool,
    pub event: Option<PsdTopologyEvent<'a>>,
    pub result: Result<(), PsdError>,
}

/// 🧭️ A borrowed record walk; callers must discard provisional output unless complete.
pub struct PsdTopology<'a, 'source> {
    decoder: &'a PsdDecoder<'source>, next: usize, depth: usize, maximum_depth: usize,
    finished: bool, cancelled: bool, failure: Option<PsdError>,
}

impl<'source> PsdDecoder<'source> {
    /// 🌳️ Borrows the fully decoded original records without changing tolerant finish behavior.
    pub fn strict_topology(&self, maximum_depth: usize) -> Result<PsdTopology<'_, 'source>, PsdError> {
        if self.cancelled || self.next != self.jobs.len() { return Err(PsdError::Cancelled) }
        if self.limits.composite_only { return Err(PsdError::Malformed("a composite-only layer stream")) }
        Ok(PsdTopology { decoder: self, next: 0, depth: 0, maximum_depth: maximum_depth.min(self.limits.maximum_group_depth), finished: false, cancelled: false, failure: None })
    }
}

impl<'a, 'source> PsdTopology<'a, 'source> {
    /// 🛑️ Invalidates all provisional results, including a completed walk.
    pub fn cancel(&mut self) { self.cancelled = true }
    /// ✅️ True only after a balanced, uncancelled complete stream.
    pub fn complete(&self) -> bool { self.finished && !self.cancelled && self.failure.is_none() }
    fn refuse(&mut self, error: PsdError) -> PsdTopologyTurn<'a> {
        self.failure = Some(error.clone()); PsdTopologyTurn { work: 1, done: false, event: None, result: Err(error) }
    }
    /// ⏭️ Consumes at most one record, or one terminal validation unit, when budget is nonzero.
    pub fn step(&mut self, budget: usize) -> PsdTopologyTurn<'a> {
        if self.cancelled { return PsdTopologyTurn { work: 0, done: false, event: None, result: Err(PsdError::Cancelled) } }
        if let Some(error) = &self.failure { return PsdTopologyTurn { work: 0, done: false, event: None, result: Err(error.clone()) } }
        if self.finished { return PsdTopologyTurn { work: 0, done: true, event: None, result: Ok(()) } }
        if self.next == self.decoder.records.len() && self.depth == 0 { self.finished = true; return PsdTopologyTurn { work: 0, done: true, event: None, result: Ok(()) } }
        if budget == 0 { return PsdTopologyTurn { work: 0, done: false, event: None, result: Ok(()) } }
        let Some(record) = self.decoder.records.get(self.next) else { return self.refuse(PsdError::Malformed("an unbalanced layer group")) };
        if record.conflicting_dividers || record.layer.group.is_some() { return self.refuse(PsdError::Malformed("a conflicting layer record")) }
        let event = match record.section {
            0 => PsdTopologyEvent::Layer { depth: self.depth, layer: &record.layer },
            3 => { if self.depth >= self.maximum_depth { return self.refuse(PsdError::Limit { what: "group depth", requested: (self.depth + 1) as u64, limit: self.maximum_depth as u64 }) } let depth = self.depth; self.depth += 1; PsdTopologyEvent::BeginGroup { depth } },
            1 | 2 => { if self.depth == 0 { return self.refuse(PsdError::Malformed("an unbalanced layer group")) } self.depth -= 1; PsdTopologyEvent::EndGroup { depth: self.depth, layer: &record.layer, open: record.section == 1 } },
            _ => return self.refuse(PsdError::Malformed("a section divider")),
        };
        self.next += 1;
        self.finished = self.next == self.decoder.records.len() && self.depth == 0;
        PsdTopologyTurn { work: 1, done: self.finished, event: Some(event), result: Ok(()) }
    }
}
