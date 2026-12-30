//! 🌳️ Allocation-free, provisional walk of PSD's original flat section records.
use semio_s_artifact_stdio_psd::{PsdError, PsdLayer};

const MAXIMUM_GROUP_DEPTH: usize = 32;

/// 🧳️ An immutable original record owner; both operations must be bounded and constant time.
pub trait PsdSectionSource {
    fn len(&self) -> usize;
    fn record(&self, index: usize) -> Option<(&PsdLayer, u32)>;
}

/// 🧩️ One provisional bottom-to-top builder event; group metadata arrives at its closing divider.
pub enum TopologyEvent<'a> {
    BeginGroup { depth: usize },
    Layer { depth: usize, layer: &'a PsdLayer },
    EndGroup { depth: usize, layer: &'a PsdLayer, open: bool },
}

/// 🧾️ Reports the actual admitted work even when a section is refused.
pub struct TopologyTurn<'a> { pub work: usize, pub done: bool, pub event: Option<TopologyEvent<'a>>, pub result: Result<(), PsdError> }

/// 🧭️ Borrows the exact pre-finish record owner and retains only scalar progress.
pub struct PsdTopology<'a, S: PsdSectionSource + ?Sized> {
    source: &'a S, next: usize, depth: usize, maximum_depth: usize,
    finished: bool, cancelled: bool, failure: Option<PsdError>,
}
impl<'a, S: PsdSectionSource + ?Sized> PsdTopology<'a, S> {
    /// 🎟️ Checks the source's record bound without walking or allocating its records.
    pub fn new(source: &'a S, maximum_layers: usize, maximum_depth: usize) -> Result<Self, PsdError> {
        if source.len() > maximum_layers { return Err(PsdError::Limit { what: "layers", requested: source.len() as u64, limit: maximum_layers as u64 }) }
        Ok(Self { source, next: 0, depth: 0, maximum_depth: maximum_depth.min(MAXIMUM_GROUP_DEPTH), finished: false, cancelled: false, failure: None })
    }
    /// 🛑️ Invalidates all provisional output; its separate builder must retire its own partial state.
    pub fn cancel(&mut self) { self.cancelled = true }
    /// ✅️ Only a fully balanced, uncancelled stream can authorize publication of the separate builder.
    pub fn complete(&self) -> bool { self.finished && !self.cancelled && self.failure.is_none() }
    fn refused(&mut self, work: usize, error: PsdError) -> TopologyTurn<'a> {
        self.failure = Some(error.clone()); TopologyTurn { work, done: false, event: None, result: Err(error) }
    }
    /// ⏭️ Consumes at most one record per turn, with no work when budget is zero.
    pub fn step(&mut self, budget: usize) -> TopologyTurn<'a> {
        if self.cancelled { return TopologyTurn { work: 0, done: false, event: None, result: Err(PsdError::Cancelled) } }
        if let Some(error) = &self.failure { return TopologyTurn { work: 0, done: false, event: None, result: Err(error.clone()) } }
        if self.finished { return TopologyTurn { work: 0, done: true, event: None, result: Ok(()) } }
        if self.next == self.source.len() && self.depth == 0 { self.finished = true; return TopologyTurn { work: 0, done: true, event: None, result: Ok(()) } }
        if budget == 0 { return TopologyTurn { work: 0, done: false, event: None, result: Ok(()) } }
        if self.next == self.source.len() { return self.refused(1, PsdError::Malformed("an unbalanced layer group")) }
        let Some((layer, section)) = self.source.record(self.next) else { return self.refused(1, PsdError::Malformed("a layer record")) };
        if layer.group.is_some() { return self.refused(1, PsdError::Malformed("a pre-nested layer record")) }
        let event = match section {
            0 => TopologyEvent::Layer { depth: self.depth, layer },
            3 => {
                if self.depth >= self.maximum_depth { return self.refused(1, PsdError::Limit { what: "group depth", requested: (self.depth + 1) as u64, limit: self.maximum_depth as u64 }) }
                let depth = self.depth; self.depth += 1; TopologyEvent::BeginGroup { depth }
            },
            1 | 2 => {
                if self.depth == 0 { return self.refused(1, PsdError::Malformed("an unbalanced layer group")) }
                self.depth -= 1; TopologyEvent::EndGroup { depth: self.depth, layer, open: section == 1 }
            },
            _ => return self.refused(1, PsdError::Malformed("a section divider")),
        };
        self.next += 1;
        self.finished = self.next == self.source.len() && self.depth == 0;
        TopologyTurn { work: 1, done: self.finished, event: Some(event), result: Ok(()) }
    }
}
