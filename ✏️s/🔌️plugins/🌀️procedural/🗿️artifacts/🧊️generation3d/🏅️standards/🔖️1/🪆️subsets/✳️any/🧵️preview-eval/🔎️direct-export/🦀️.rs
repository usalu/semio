//! 🔎️ Bounded selection of a single direct BRep output; all other shapes keep their existing route.
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, Widget};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_os_flow::neural::{Dictionary, EvalChannels, OriginalDictionaryLookup, Value};
use std::{cmp::Ordering, mem::size_of};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Bind, Widgets, Synapses, SourceWidgets, TargetOutputs, SourceOutputs, Port, Schema, Handle, TargetInputs, InputPort, InputMatch, Selected, Fallback }
/// 🧭️ A supported direct handle or a normal fallback to the established exporter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectExportSelection { Progress, Selected, Fallback }
/// 🪪️ A caller-held snapshot and channel lease remain the source throughout selection.
pub struct DirectExportSelector {
    binding: Option<(usize, usize, Option<(usize, usize)>)>, phase: Phase, scan: usize, byte: usize,
    target: Option<usize>, synapse: Option<usize>, node: Option<usize>, input: Option<usize>,
    port: OriginalDictionaryLookup, field: OriginalDictionaryLookup, input_port: OriginalDictionaryLookup,
}
semio_framework_value::artifact_retire_leaf!(DirectExportSelector);
impl Default for DirectExportSelector {
    fn default() -> Self { Self { binding: None, phase: Phase::Bind, scan: 0, byte: 0, target: None, synapse: None, node: None, input: None, port: Default::default(), field: Default::default(), input_port: Default::default() } }
}
fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn identity(snapshot: &FlowHostSnapshot, channels: &EvalChannels, widget: Option<&str>) -> (usize, usize, Option<(usize, usize)>) {
    (snapshot as *const _ as usize, channels as *const _ as usize, widget.map(|value| (value.as_ptr() as usize, value.len())))
}
fn compare_one(a: &str, b: &str, byte: &mut usize) -> Option<Ordering> {
    let end = a.len().min(b.len());
    if *byte == end { return Some(a.len().cmp(&b.len())); }
    let order = a.as_bytes()[*byte].cmp(&b.as_bytes()[*byte]); *byte += 1;
    (order != Ordering::Equal).then_some(order)
}
impl DirectExportSelector {
    /// 📏️ One cursor transition and at most one compared key byte.
    pub fn demand(&self) -> RetirementDemand { RetirementDemand { copy_bytes: 2 * size_of::<Self>() + 1, depth: 1, ..Default::default() } }
    fn validate(&self, snapshot: &FlowHostSnapshot, channels: &EvalChannels, widget: Option<&str>) -> Result<(), ValueError> {
        if self.binding.is_some_and(|held| held != identity(snapshot, channels, widget)) { return Err(invalid("direct export selection source changed")); }
        Ok(())
    }
    fn target<'a>(&self, snapshot: &'a FlowHostSnapshot) -> Result<&'a str, ValueError> {
        let widget = snapshot.widgets.get(self.target.ok_or_else(|| invalid("direct export target disappeared"))?).ok_or_else(|| invalid("direct export target disappeared"))?;
        Ok(semio_s_artifact_procedural_3d_model::widget_id(widget))
    }
    fn node<'a>(&self, channels: &'a EvalChannels) -> Result<&'a Dictionary, ValueError> {
        channels.outputs.slot_entry(self.node.ok_or_else(|| invalid("direct export node disappeared"))?).map(|(_, value)| value).ok_or_else(|| invalid("direct export node disappeared"))
    }
    fn selected<'a>(&self, channels: &'a EvalChannels) -> Result<&'a Dictionary, ValueError> {
        match self.port.result(self.node(channels)?)? { Some(Value::Dictionary(value)) => Ok(value), _ => Err(invalid("direct export output disappeared")) }
    }
    /// 🫴️ Borrows the selected handle only while the same channels and document remain held.
    pub fn handle<'a>(&self, snapshot: &FlowHostSnapshot, channels: &'a EvalChannels, widget: Option<&str>) -> Result<Option<&'a str>, ValueError> {
        self.validate(snapshot, channels, widget)?;
        if self.phase != Phase::Selected { return Ok(None); }
        Ok(self.field.result(self.selected(channels)?)?.and_then(Value::as_atom).and_then(|atom| atom.as_str()))
    }
    /// ▶️ Executes one original turn; unsupported shapes never mutate output.
    pub fn step(&mut self, snapshot: &FlowHostSnapshot, channels: &EvalChannels, widget: Option<&str>, cx: &mut StepContext<'_>) -> Result<DirectExportSelection, OriginalTurnFailure> {
        self.validate(snapshot, channels, widget)?;
        if cx.is_cancelled() { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::Canceled, "direct export selection cancelled").into()); }
        let demand = self.demand(); let grant = cx.retained_grant();
        if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(DirectExportSelection::Progress); }
        if self.phase == Phase::Selected { return Ok(DirectExportSelection::Selected); }
        if self.phase == Phase::Fallback { return Ok(DirectExportSelection::Fallback); }
        cx.consume_fuel(1);
        let own = 2 * size_of::<Self>();
        let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: own, ..Default::default() };
        let result: Result<(), ValueError> = (|| {
            match self.phase {
                Phase::Bind => { self.binding = Some(identity(snapshot, channels, widget)); self.phase = Phase::Widgets; }
                Phase::Widgets => {
                    let Some(candidate) = snapshot.widgets.get(self.scan) else { self.scan = 0; self.byte = 0; self.phase = if self.target.is_some() { Phase::Synapses } else { Phase::Fallback }; return Ok(()); };
                    if let Some(wanted) = widget {
                        if let Widget::OutputExport { id, .. } = candidate {
                            if let Some(order) = compare_one(wanted, id, &mut self.byte) { self.byte = 0; if order == Ordering::Equal { self.target = Some(self.scan); self.scan = 0; self.phase = Phase::Synapses; } else { self.scan += 1; } }
                        } else { self.scan += 1; }
                    } else if semio_s_artifact_procedural_3d_model::widget_previews(candidate) {
                        if !matches!(candidate, Widget::OutputPreview { .. }) || self.target.is_some() { self.phase = Phase::Fallback; } else { self.target = Some(self.scan); self.scan += 1; }
                    } else { self.scan += 1; }
                    progress.copied_bytes += 1;
                }
                Phase::Synapses => {
                    let Some(wire) = snapshot.synapses.get(self.scan) else {
                        self.scan = 0; self.byte = 0;
                        self.phase = if self.synapse.and_then(|index| snapshot.synapses.get(index)).is_some_and(|wire| !wire.from_port.is_empty()) { Phase::SourceWidgets } else { Phase::Fallback };
                        return Ok(());
                    };
                    if let Some(order) = compare_one(&wire.to, self.target(snapshot)?, &mut self.byte) {
                        self.byte = 0; if order == Ordering::Equal { if self.synapse.is_some() { self.phase = Phase::Fallback; } else { self.synapse = Some(self.scan); } } self.scan += 1;
                    }
                    progress.copied_bytes += 1;
                }
                Phase::SourceWidgets => {
                    let Some(candidate) = snapshot.widgets.get(self.scan) else { self.phase = Phase::Fallback; return Ok(()); };
                    let wire = snapshot.synapses.get(self.synapse.ok_or_else(|| invalid("direct export wire disappeared"))?).ok_or_else(|| invalid("direct export wire disappeared"))?;
                    if let Some(order) = compare_one(&wire.from, semio_s_artifact_procedural_3d_model::widget_id(candidate), &mut self.byte) {
                        self.byte = 0; if order == Ordering::Equal { self.scan = 0; self.phase = if widget.is_none() { Phase::TargetOutputs } else { Phase::SourceOutputs }; } else { self.scan += 1; }
                    }
                    progress.copied_bytes += 1;
                }
                Phase::TargetOutputs | Phase::SourceOutputs => {
                    if self.scan >= channels.outputs.slot_count() { self.scan = 0; self.byte = 0; self.phase = if self.phase == Phase::TargetOutputs { Phase::SourceOutputs } else { Phase::Fallback }; return Ok(()); }
                    let Some((key, dictionary)) = channels.outputs.slot_entry(self.scan) else { self.scan += 1; return Ok(()); };
                    let wanted = if self.phase == Phase::TargetOutputs { self.target(snapshot)? } else { &snapshot.synapses[self.synapse.ok_or_else(|| invalid("direct export wire disappeared"))?].from };
                    if let Some(order) = compare_one(wanted, key, &mut self.byte) {
                        self.byte = 0; if order == Ordering::Equal {
                            if self.phase == Phase::TargetOutputs { self.phase = if dictionary.is_empty() { Phase::SourceOutputs } else { Phase::Fallback }; self.scan = 0; }
                            else { self.node = Some(self.scan); self.phase = Phase::Port; }
                        } else { self.scan += 1; }
                    }
                    progress.copied_bytes += 1;
                }
                Phase::Port => {
                    let node = self.node(channels)?;
                    let wire = snapshot.synapses.get(self.synapse.ok_or_else(|| invalid("direct export wire disappeared"))?).ok_or_else(|| invalid("direct export wire disappeared"))?;
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.port.step(node, &wire.from_port, child)?; progress.copied_bytes += p.copied_bytes;
                    if done { self.phase = if matches!(self.port.result(node)?, Some(Value::Dictionary(_))) { Phase::Schema } else { Phase::Fallback }; }
                }
                Phase::Schema | Phase::Handle => {
                    let dict = self.selected(channels)?;
                    let key = if self.phase == Phase::Schema { "$schema" } else { "handle" };
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.field.step(dict, key, child)?; progress.copied_bytes += p.copied_bytes;
                    if done {
                        let value = self.field.result(dict)?.and_then(Value::as_atom).and_then(|atom| atom.as_str());
                        if self.phase == Phase::Schema {
                            if matches!(value, Some("geometry" | "vertex" | "edge" | "face" | "shell")) { self.field.reset(); self.phase = Phase::Handle; } else { self.phase = Phase::Fallback; }
                        } else if value.is_some_and(crate::is_brep_geometry_handle) { self.phase = if widget.is_none() { self.scan = 0; Phase::TargetInputs } else { Phase::Selected }; } else { self.phase = Phase::Fallback; }
                    }
                }
                Phase::TargetInputs => {
                    if self.scan >= channels.inputs.slot_count() { self.phase = Phase::Fallback; return Ok(()); }
                    let Some((key, dictionary)) = channels.inputs.slot_entry(self.scan) else { self.scan += 1; return Ok(()); };
                    if let Some(order) = compare_one(self.target(snapshot)?, key, &mut self.byte) {
                        self.byte = 0;
                        if order == Ordering::Equal {
                            let wire = snapshot.synapses.get(self.synapse.ok_or_else(|| invalid("direct export wire disappeared"))?).ok_or_else(|| invalid("direct export wire disappeared"))?;
                            if dictionary.len() != 1 || wire.to_port.is_empty() { self.phase = Phase::Fallback; }
                            else { self.input = Some(self.scan); self.phase = Phase::InputPort; }
                        } else { self.scan += 1; }
                    }
                    progress.copied_bytes += 1;
                }
                Phase::InputPort => {
                    let input = channels.inputs.slot_entry(self.input.ok_or_else(|| invalid("direct export input disappeared"))?).map(|(_, input)| input).ok_or_else(|| invalid("direct export input disappeared"))?;
                    let wire = snapshot.synapses.get(self.synapse.ok_or_else(|| invalid("direct export wire disappeared"))?).ok_or_else(|| invalid("direct export wire disappeared"))?;
                    let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - own, ..grant };
                    let (done, p) = self.input_port.step(input, &wire.to_port, child)?; progress.copied_bytes += p.copied_bytes;
                    if done { self.phase = Phase::InputMatch; }
                }
                Phase::InputMatch => {
                    let input = channels.inputs.slot_entry(self.input.ok_or_else(|| invalid("direct export input disappeared"))?).map(|(_, input)| input).ok_or_else(|| invalid("direct export input disappeared"))?;
                    let incoming = match self.input_port.result(input)? { Some(Value::Dictionary(value)) => value.original_root_identity(), _ => None };
                    let selected = self.selected(channels)?.original_root_identity();
                    self.phase = if incoming.is_some() && incoming == selected { Phase::Selected } else { Phase::Fallback };
                }
                Phase::Selected | Phase::Fallback => unreachable!(),
            }
            Ok(())
        })();
        cx.consume_retained(progress)?;
        result.map_err(|error| OriginalTurnFailure::debit_original(error, cx))?;
        Ok(match self.phase { Phase::Selected => DirectExportSelection::Selected, Phase::Fallback => DirectExportSelection::Fallback, _ => DirectExportSelection::Progress })
    }
}
