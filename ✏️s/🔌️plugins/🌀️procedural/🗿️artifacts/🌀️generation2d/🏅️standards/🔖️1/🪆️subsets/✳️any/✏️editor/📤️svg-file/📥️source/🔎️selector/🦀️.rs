//! 🔎️ Bounded selection of a directly projected Generation2D drawing output.
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, Widget};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_flow::{decode_rectangle_projection, RectangleView, RECTANGLE_PROJECTION_MAX_BYTES};
use semio_os_flow::neural::{Dictionary, EvalChannels, OriginalDictionaryLookup, Value};
use semio_os_kernel::causal::transition::HistoryFoldIndexRead;
use std::{cmp::Ordering, mem::size_of};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Bind,
    Synapse,
    Target,
    Node,
    Port,
    Schema,
    Handle,
    Copy,
    Projection,
    Decode,
    Next,
    Unsupported,
    Done,
}
/// 📤️ The selector returns a single exact content key, or no projected drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PortableDrawing { pub handle: [u8; 64], pub rectangle: RectangleView }
#[derive(Debug, PartialEq)]
pub enum OutputSelection {
    Progress,
    Unsupported,
    Complete(Option<PortableDrawing>),
}
/// 🔎️ The caller retains the original snapshot and typed channels across every turn.
pub struct FlowOutputSelector {
    binding: Option<(usize, usize)>,
    phase: Phase,
    synapse: usize,
    widget: usize,
    byte: usize,
    has_key: bool,
    key: [u8; 64],
    view: Option<RectangleView>,
    index: HistoryFoldIndexRead,
    lookup: OriginalDictionaryLookup,
    field: OriginalDictionaryLookup,
}
impl Default for FlowOutputSelector {
    fn default() -> Self {
        Self { binding: None, phase: Phase::Bind, synapse: 0, widget: 0, byte: 0, has_key: false, key: [0; 64], view: None, index: HistoryFoldIndexRead::new(), lookup: OriginalDictionaryLookup::default(), field: OriginalDictionaryLookup::default() }
    }
}
fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvariantViolated, message)
}
fn unsupported(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::UnsupportedOwner, message)
}
fn comparison_demand(a: &str, b: &String, at: usize, _body: usize) -> Result<RetirementDemand, ValueError> {
    if at > a.len().min(b.len()) {
        return Err(invalid("output index comparison moved beyond its source"));
    }
    Ok(RetirementDemand { copy_bytes: usize::from(at < a.len().min(b.len())), depth: 1, ..Default::default() })
}
fn compare_one(a: &str, b: &String, at: usize, g: RetainedCloneGrant) -> Result<(Option<Ordering>, usize, RetainedCloneProgress), ValueError> {
    let end = a.len().min(b.len());
    if at > end {
        return Err(invalid("output index comparison moved beyond its source"));
    }
    if g.maximum_items == 0 || g.maximum_depth == 0 {
        return Ok((None, at, Default::default()));
    }
    if at == end {
        return Ok((Some(a.len().cmp(&b.len())), at, RetainedCloneProgress { copied_items: 1, ..Default::default() }));
    }
    if g.maximum_copy_bytes == 0 {
        return Ok((None, at, Default::default()));
    }
    let order = a.as_bytes()[at].cmp(&b.as_bytes()[at]);
    Ok((if order == Ordering::Equal { None } else { Some(order) }, at + 1, RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() }))
}
impl FlowOutputSelector {
    fn identity(snapshot: &FlowHostSnapshot, channels: &EvalChannels) -> (usize, usize) {
        (snapshot as *const _ as usize, channels as *const _ as usize)
    }
    fn validate(&self, snapshot: &FlowHostSnapshot, channels: &EvalChannels) -> Result<(), ValueError> {
        if self.binding.is_some_and(|held| held != Self::identity(snapshot, channels)) {
            Err(invalid("output selector source changed"))
        } else {
            Ok(())
        }
    }
    fn own_demand(&self) -> usize {
        match self.phase {
            Phase::Bind => size_of::<Option<(usize, usize)>>() + size_of::<Phase>(),
            Phase::Synapse | Phase::Target => 2 * size_of::<usize>() + size_of::<Phase>() + 1,
            Phase::Node => size_of::<Phase>() + 2 * size_of::<OriginalDictionaryLookup>(),
            Phase::Port | Phase::Schema | Phase::Handle | Phase::Projection => 2 * size_of::<OriginalDictionaryLookup>() + size_of::<Phase>() + 1,
            Phase::Copy => 2 * size_of::<usize>() + size_of::<Phase>() + 2,
            Phase::Decode => size_of::<Option<RectangleView>>() + size_of::<Phase>() + 1,
            Phase::Unsupported => size_of::<Phase>(),
            Phase::Next => size_of::<HistoryFoldIndexRead>() + 2 * size_of::<OriginalDictionaryLookup>() + 3 * size_of::<usize>() + size_of::<Phase>(),
            Phase::Done => size_of::<Option<PortableDrawing>>(),
        }
    }
    pub fn next_demand(&self, snapshot: &FlowHostSnapshot, channels: &EvalChannels, body: usize) -> Result<RetirementDemand, ValueError> {
        self.validate(snapshot, channels)?;
        let mut d = RetirementDemand { copy_bytes: self.own_demand(), depth: 1, ..Default::default() };
        if matches!(self.phase, Phase::Port | Phase::Schema | Phase::Handle | Phase::Projection) {
            d.copy_bytes = d.copy_bytes.checked_add(1).ok_or_else(|| invalid("output selector quote overflow"))?;
        }
        if self.phase == Phase::Node {
            let syn = snapshot.synapses.get(self.synapse).ok_or_else(|| invalid("output selector lost its synapse"))?;
            let child = self.index.next_demands(&channels.outputs, syn.from.as_str(), body, comparison_demand)?;
            d.copy_bytes = d.copy_bytes.checked_add(child.copy_bytes).ok_or_else(|| invalid("output selector quote overflow"))?;
            d.depth = d.depth.max(child.depth);
        }
        Ok(d)
    }
    fn node<'a>(&self, channels: &'a EvalChannels) -> Result<Option<&'a Dictionary>, ValueError> {
        match self.index.matched(&channels.outputs)? {
            Some(found) => found.value(&channels.outputs).map(Some),
            None => Ok(None),
        }
    }
    fn selected<'a>(&self, snapshot: &FlowHostSnapshot, channels: &'a EvalChannels) -> Result<Option<&'a Dictionary>, ValueError> {
        let syn = snapshot.synapses.get(self.synapse).ok_or_else(|| invalid("output selector lost its selected synapse"))?;
        let node = self.node(channels)?.ok_or_else(|| invalid("output selector lost its node"))?;
        if syn.from_port.is_empty() {
            return Ok(Some(node));
        }
        match self.lookup.result(node)? {
            None => Ok(None),
            Some(Value::Atom(_)) => Ok(None),
            Some(Value::Dictionary(value)) => Ok(Some(value)),
        }
    }
    /// ▶️ Executes one bounded turn after the caller validates the same committed source.
    pub fn step(&mut self, snapshot: &FlowHostSnapshot, channels: &EvalChannels, cx: &mut StepContext<'_>) -> Result<OutputSelection, OriginalTurnFailure> {
        self.validate(snapshot, channels)?;
        let grant = cx.retained_grant();
        let d = self.next_demand(snapshot, channels, grant.maximum_copy_bytes)?;
        if cx.is_cancelled() {
            return Err(ValueError::literal(ValueRefusalKind::Canceled, "output selector was cancelled").into());
        }
        if cx.should_yield() || !cx.retained_work_can_enter(d) {
            return Ok(OutputSelection::Progress);
        }
        let work = if self.phase == Phase::Decode {
            let dict=self.selected(snapshot,channels)?.ok_or_else(||invalid("output selector lost its projection dictionary"))?;
            let wire=self.field.result(dict)?.and_then(Value::as_atom).and_then(|atom|atom.as_str()).ok_or_else(||invalid("output selector lost its portable projection"))?;
            if wire.len()>RECTANGLE_PROJECTION_MAX_BYTES{return Err(invalid("portable projection exceeds its bound").into())}
            (wire.len() as u64)*2+32
        } else {1};
        if cx.fuel_remaining()<work{return Ok(OutputSelection::Progress)}
        cx.consume_fuel(work);
        let own = self.own_demand();
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: own, ..Default::default() };
        let result: Result<Option<OutputSelection>, ValueError> = (|| {
            match self.phase {
                Phase::Bind => {
                    self.binding = Some(Self::identity(snapshot, channels));
                    self.phase = Phase::Synapse;
                }
                Phase::Synapse => {
                    if self.synapse >= snapshot.synapses.len() {
                        self.phase = Phase::Done;
                    } else {
                        self.widget = 0;
                        self.byte = 0;
                        self.phase = Phase::Target;
                    }
                }
                Phase::Target => {
                    let syn = &snapshot.synapses[self.synapse];
                    let Some(widget) = snapshot.widgets.get(self.widget) else {
                        self.phase = Phase::Next;
                        return Ok(None);
                    };
                    let id = match widget {
                        Widget::OutputPreview { id, .. } | Widget::OutputExport { id, .. } => id.as_str(),
                        _ => {
                            self.widget += 1;
                            self.byte = 0;
                            return Ok(None);
                        }
                    };
                    let target = syn.to.as_bytes();
                    let candidate = id.as_bytes();
                    if target.len() != candidate.len() {
                        self.widget += 1;
                        self.byte = 0;
                    } else if self.byte == target.len() {
                        self.phase = Phase::Node;
                    } else if target[self.byte] == candidate[self.byte] {
                        self.byte += 1;
                    } else {
                        self.widget += 1;
                        self.byte = 0;
                    }
                }
                Phase::Node => {
                    let syn = &snapshot.synapses[self.synapse];
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.index.step(&channels.outputs, syn.from.as_str(), child, compare_one)?;
                    progress.copied_bytes = own.checked_add(p.copied_bytes).ok_or_else(|| invalid("output selector progress overflow"))?;
                    if let Some(found) = done {
                        if found.is_none() {
                            self.phase = Phase::Next;
                        } else {
                            self.lookup.reset();
                            self.field.reset();
                            self.phase = if syn.from_port.is_empty() { Phase::Schema } else { Phase::Port };
                        }
                    }
                }
                Phase::Port => {
                    let syn = &snapshot.synapses[self.synapse];
                    let node = self.node(channels)?.ok_or_else(|| invalid("output selector node disappeared"))?;
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.lookup.step(node, syn.from_port.as_str(), child)?;
                    progress.copied_bytes = own.checked_add(p.copied_bytes).ok_or_else(|| invalid("output selector progress overflow"))?;
                    if done {
                        let selected = self.lookup.result(node)?;
                        match selected {
                            None | Some(Value::Atom(_)) => self.phase = Phase::Next,
                            Some(Value::Dictionary(_)) => self.phase = Phase::Schema,
                        }
                    }
                }
                Phase::Schema => {
                    let Some(dict) = self.selected(snapshot, channels)? else {
                        self.phase = Phase::Next;
                        return Ok(None);
                    };
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.field.step(dict, "$schema", child)?;
                    progress.copied_bytes = own.checked_add(p.copied_bytes).ok_or_else(|| invalid("output selector progress overflow"))?;
                    if done {
                        let schema = self.field.result(dict)?.and_then(Value::as_atom).and_then(|a| a.as_str());
                        if schema != Some("draw.drawing") {
                            return Err(unsupported("nested or non-drawing output dictionaries require a retained recursive selector"));
                        }
                        self.field.reset();
                        self.phase = Phase::Handle;
                    }
                }
                Phase::Handle => {
                    let Some(dict) = self.selected(snapshot, channels)? else { return Err(invalid("output selector lost its drawing dictionary")) };
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.field.step(dict, "handle", child)?;
                    progress.copied_bytes = own.checked_add(p.copied_bytes).ok_or_else(|| invalid("output selector progress overflow"))?;
                    if done {
                        let handle = self.field.result(dict)?.and_then(Value::as_atom).and_then(|a| a.as_str());
                        match handle {
                            None => self.phase = Phase::Next,
                            Some(value) if value.len() != 64 => return Err(unsupported("drawing handle is not a canonical content key")),
                            Some(_) => {
                                self.byte = 0;
                                self.phase = Phase::Copy;
                            }
                        }
                    }
                }
                Phase::Copy => {
                    let Some(dict) = self.selected(snapshot, channels)? else { return Err(invalid("output selector lost its drawing dictionary")) };
                    let handle = self.field.result(dict)?.and_then(Value::as_atom).and_then(|a| a.as_str()).ok_or_else(|| invalid("output selector lost its handle"))?;
                    let byte = handle.as_bytes()[self.byte];
                    if !byte.is_ascii_digit() && !(b'a'..=b'f').contains(&byte) {
                        return Err(unsupported("drawing handle is not lowercase hexadecimal"));
                    }
                    if self.has_key && self.key[self.byte] != byte {
                        return Err(unsupported("multiple distinct drawing outputs require a retained collection"));
                    }
                    if !self.has_key {
                        self.key[self.byte] = byte;
                    }
                    self.byte += 1;
                    if self.byte == 64 {
                        self.field.reset();
                        self.phase = Phase::Projection;
                    }
                }
                Phase::Projection => {
                    let dict=self.selected(snapshot,channels)?.ok_or_else(||invalid("output selector lost its drawing dictionary"))?;
                    let child=RetainedCloneGrant {maximum_copy_bytes:grant.maximum_copy_bytes-own,..grant};
                    let (done,p)=self.field.step(dict,"projection",child)?;
                    progress.copied_bytes=own.checked_add(p.copied_bytes).ok_or_else(||invalid("output selector progress overflow"))?;
                    if done {
                        match self.field.result(dict)? {
                            None => self.phase=Phase::Unsupported,
                            Some(Value::Atom(atom)) => match atom.as_str() {
                                Some("unsupported")=>self.phase=Phase::Unsupported,
                                Some(_)=>self.phase=Phase::Decode,
                                None=>return Err(invalid("portable projection must be text")),
                            },
                            Some(Value::Dictionary(_))=>return Err(invalid("portable projection must be text")),
                        }
                    }
                }
                Phase::Decode => {
                    let dict=self.selected(snapshot,channels)?.ok_or_else(||invalid("output selector lost its drawing dictionary"))?;
                    let wire=self.field.result(dict)?.and_then(Value::as_atom).and_then(|atom|atom.as_str()).ok_or_else(||invalid("output selector lost its portable projection"))?;
                    let rectangle=decode_rectangle_projection(wire).map_err(|_|invalid("portable rectangle projection is malformed"))?;
                    if self.has_key && self.view != Some(rectangle){return Err(invalid("one drawing key carried inconsistent projections"))}
                    self.view=Some(rectangle);self.has_key=true;self.phase=Phase::Next;
                }
                Phase::Unsupported => return Ok(Some(OutputSelection::Unsupported)),
                Phase::Next => {
                    self.synapse += 1;
                    self.widget = 0;
                    self.byte = 0;
                    self.index = HistoryFoldIndexRead::new();
                    self.lookup.reset();
                    self.field.reset();
                    self.phase = Phase::Synapse;
                }
                Phase::Done => return Ok(Some(OutputSelection::Complete(self.view.map(|rectangle|PortableDrawing {handle:self.key,rectangle})))),
            }
            Ok(None)
        })();
        cx.consume_retained(progress)?;
        match result {
            Ok(Some(done)) => Ok(done),
            Ok(None) => Ok(OutputSelection::Progress),
            Err(error) => Err(OriginalTurnFailure::debit_original(error, cx)),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
