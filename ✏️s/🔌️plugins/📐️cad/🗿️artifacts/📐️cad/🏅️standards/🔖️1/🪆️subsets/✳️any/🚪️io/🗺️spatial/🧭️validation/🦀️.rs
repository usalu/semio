//! 🧭️ Validates the exact captured modelspace before any child or parent archive is published.
use super::{SpatialModelspaceWire, SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA, STDIO_SEMIOMODEL_DOCUMENT_SCHEMA};
use semio_framework_job::{close_original_retained_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::sort::{HeapSortCursor, HeapSortWork};
use semio_s_artifact_cad_cad_model::{geometry::CAD_PRIMITIVE_PSET, snapshot::cad_pane_from_model_definition_id};
use semio_s_artifact_stdio_semio_model::schema::snapshot::{GeometryRef, PsetValue};
use std::{cmp::Ordering, mem::{size_of, ManuallyDrop}};

const COMPARE_BYTES: usize = 64;
const ACTION_BYTES: usize = 64;

fn invalid(message: &'static str) -> OriginalTurnFailure {
    ValueError::literal(ValueRefusalKind::InvalidValue, message).into()
}

fn pay(cx: &mut StepContext<'_>, bytes: usize, capacity: usize) -> Result<bool, OriginalTurnFailure> {
    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, retained_capacity_bytes: capacity, ..Default::default() };
    let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: capacity, depth: 1, ..Default::default() };
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) || !progress.fits(cx.retained_grant()) {
        return Ok(false);
    }
    cx.consume_retained(progress)?;
    cx.consume_fuel(1);
    Ok(true)
}

#[derive(Clone, Copy)]
struct Key<'a>(&'a [u8], &'a [u8]);

impl<'a> Key<'a> {
    fn plain(text: &'a str) -> Self { Self(text.as_bytes(), &[]) }
    fn len(self) -> usize { self.0.len() + self.1.len() }
    fn byte(self, index: usize) -> u8 {
        if index < self.0.len() { self.0[index] } else { self.1[index - self.0.len()] }
    }
}

fn compare(left: Key<'_>, right: Key<'_>, offset: &mut usize) -> Option<Ordering> {
    let length = left.len().min(right.len());
    let end = offset.saturating_add(COMPARE_BYTES).min(length);
    while *offset < end {
        let ordering = left.byte(*offset).cmp(&right.byte(*offset));
        if ordering != Ordering::Equal {
            *offset = 0;
            return Some(ordering);
        }
        *offset += 1;
    }
    if end != length { return None; }
    *offset = 0;
    Some(left.len().cmp(&right.len()))
}

#[derive(Default)]
struct IdIndex {
    positions: ManuallyDrop<Option<Vec<usize>>>,
    sort: Option<HeapSortCursor>,
    compared: usize,
}

impl IdIndex {
    fn positions(&self) -> &[usize] { self.positions.as_deref().unwrap_or(&[]) }

    fn step<'a>(&mut self, length: usize, key: impl Fn(usize) -> &'a str, cx: &mut StepContext<'_>) -> Result<Option<bool>, OriginalTurnFailure> {
        if length == 0 { return Ok(Some(true)); }
        if self.positions.is_none() {
            let capacity = length.checked_mul(size_of::<usize>()).filter(|bytes| *bytes <= isize::MAX as usize).ok_or_else(|| invalid("spatial index capacity overflow"))?;
            if !pay(cx, ACTION_BYTES, capacity)? { return Ok(None); }
            *self.positions = Some(Vec::with_capacity(length));
            self.sort = Some(HeapSortCursor::new(length));
            return Ok(Some(false));
        }
        let positions = self.positions.as_mut().expect("spatial index capacity is admitted");
        let cursor = self.sort.as_mut().expect("spatial index owns its sort cursor");
        if positions.len() < length {
            if !pay(cx, ACTION_BYTES, 0)? { return Ok(None); }
            positions.push(positions.len());
            return Ok(Some(false));
        }
        let work = cursor.next();
        if work == HeapSortWork::Complete { return Ok(Some(true)); }
        let bytes = if matches!(work, HeapSortWork::Compare { .. }) { ACTION_BYTES + 2 * COMPARE_BYTES } else { ACTION_BYTES };
        if !pay(cx, bytes, 0)? { return Ok(None); }
        let observation = match work {
            HeapSortWork::Compare { left, right } => {
                let Some(order) = compare(Key::plain(key(positions[left])), Key::plain(key(positions[right])), &mut self.compared) else { return Ok(Some(false)); };
                Some(order)
            }
            HeapSortWork::Swap { left, right } => { positions.swap(left, right); None }
            HeapSortWork::Advance => None,
            HeapSortWork::Complete => unreachable!(),
        };
        cursor.advance(observation).map_err(|_| invalid("spatial index rejected its selected sort action"))?;
        Ok(Some(false))
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let Some(positions) = self.positions.as_ref() else { return Ok(true); };
        let demand = RetirementDemand { copy_bytes: ACTION_BYTES, release_bytes: positions.capacity() * size_of::<usize>(), depth: 1, ..Default::default() };
        close_original_retained_step(cx, demand, |_| {
            drop(self.positions.take());
            self.sort = None;
            self.compared = 0;
            RetainedWorkOutcome {
                result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })),
                work: 1,
            }
        })?;
        Ok(self.positions.is_none())
    }
}

impl Drop for IdIndex {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.positions.is_none(), "spatial identity index requires funded close"); }
}

struct Search { lower: usize, upper: usize, compared: usize }

impl Search {
    fn new(index: &IdIndex) -> Self { Self { lower: 0, upper: index.positions().len(), compared: 0 } }

    fn step<'a>(&mut self, index: &IdIndex, target: Key<'_>, key: impl Fn(usize) -> &'a str) -> Option<Option<usize>> {
        if self.lower == self.upper { return Some(None); }
        let middle = self.lower + (self.upper - self.lower) / 2;
        let ordinal = index.positions()[middle];
        match compare(target, Key::plain(key(ordinal)), &mut self.compared)? {
            Ordering::Less => self.upper = middle,
            Ordering::Greater => self.lower = middle + 1,
            Ordering::Equal => return Some(Some(ordinal)),
        }
        None
    }
}

fn primitive_count(topology: &SemioBrepSnapshot) -> Result<usize, OriginalTurnFailure> {
    [topology.vertices.len(), topology.edges.len(), topology.loops.len(), topology.faces.len(), topology.shells.len(), topology.solids.len()]
        .into_iter().try_fold(0usize, usize::checked_add).ok_or_else(|| invalid("spatial topology extent overflow"))
}

fn primitive_key(topology: &SemioBrepSnapshot, mut ordinal: usize) -> &str {
    macro_rules! field {
        ($name:ident) => {
            if let Some(row) = topology.$name.get(ordinal) { return row.id.as_str(); }
            ordinal -= topology.$name.len();
        };
    }
    field!(vertices);
    field!(edges);
    field!(loops);
    field!(faces);
    field!(shells);
    topology.solids[ordinal].id.as_str()
}

enum Phase {
    Header,
    Model,
    ModelId,
    Brep,
    SortBreps,
    UniqueBreps,
    Element,
    Property,
    FindBrep,
    FindPaneTopology,
    SortPrimitives,
    FindPrimitive,
    NextPane,
    Complete,
}

#[derive(Default)]
struct PrimitivePropertySet {
    fields: [Option<(usize, bool)>; 3],
}

impl PrimitivePropertySet {
    fn capture(&mut self, key: &str, ordinal: usize, is_text: bool) {
        let slot = match key { "slot" => 0, "primitiveId" => 1, "kind" => 2, _ => return };
        self.fields[slot].get_or_insert((ordinal, is_text));
    }

    fn primitive(&self) -> Option<usize> {
        if self.fields.iter().all(|field| field.is_some_and(|(_, text)| text)) { self.fields[1].map(|(ordinal, _)| ordinal) } else { None }
    }
}

/// 🔎️ Borrows the same typed wire and operation each turn, indexing only original ordinals.
pub struct SpatialModelspaceValidation {
    binding: OriginalSourceBinding,
    wire: [usize; 5],
    phase: Phase,
    pane_ids: u8,
    model: usize,
    prior_model: usize,
    brep: usize,
    compared: usize,
    element: usize,
    set: usize,
    property: usize,
    primitive: usize,
    fields: PrimitivePropertySet,
    topology: Option<usize>,
    search: Option<Search>,
    breps: IdIndex,
    primitives: IdIndex,
}

fn wire_identity(wire: &SpatialModelspaceWire) -> [usize; 5] {
    [std::ptr::from_ref(wire) as usize, wire.models.as_ptr() as usize, wire.models.len(), wire.breps.as_ptr() as usize, wire.breps.len()]
}

impl SpatialModelspaceValidation {
    pub fn new(wire: &SpatialModelspaceWire, cx: &StepContext<'_>) -> Self {
        Self {
            binding: OriginalSourceBinding::borrow(cx), wire: wire_identity(wire), phase: Phase::Header,
            pane_ids: 0, model: 0, prior_model: 0, brep: 0, compared: 0, element: 0, set: 0,
            property: 0, primitive: 0, fields: PrimitivePropertySet::default(), topology: None,
            search: None, breps: IdIndex::default(), primitives: IdIndex::default(),
        }
    }

    fn next_set(&mut self) {
        self.set += 1;
        self.property = 0;
        self.fields = PrimitivePropertySet::default();
        self.phase = Phase::Property;
    }

    fn next_element(&mut self) {
        self.element += 1;
        self.set = 0;
        self.property = 0;
        self.fields = PrimitivePropertySet::default();
        self.phase = Phase::Element;
    }

    pub fn matches_completed(&self, wire: &SpatialModelspaceWire, cx: &StepContext<'_>) -> bool {
        matches!(self.phase, Phase::Complete) && self.binding.matches(cx) && self.wire == wire_identity(wire)
    }

    pub fn advance(&mut self, wire: &SpatialModelspaceWire, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.wire != wire_identity(wire) {
            return Err(invalid("spatial validation changed its captured wire or original turn"));
        }
        cx.set_stage("cad-spatial-validate");
        for _ in 0..256 {
            if matches!(self.phase, Phase::Complete) { return Ok(true); }
            if !self.step(wire, cx)? { break; }
        }
        Ok(false)
    }

    fn step(&mut self, wire: &SpatialModelspaceWire, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let brep_key = |ordinal: usize| wire.breps[ordinal].child_id.as_str();
        match self.phase {
            Phase::SortBreps => {
                let Some(complete) = self.breps.step(wire.breps.len(), brep_key, cx)? else { return Ok(false); };
                if complete && pay(cx, ACTION_BYTES, 0)? { self.brep = 1; self.phase = Phase::UniqueBreps; }
                return Ok(!complete || matches!(self.phase, Phase::UniqueBreps));
            }
            Phase::SortPrimitives => {
                let topology = &wire.breps[self.topology.expect("pane topology was found")].snapshot;
                let Some(complete) = self.primitives.step(primitive_count(topology)?, |ordinal| primitive_key(topology, ordinal), cx)? else { return Ok(false); };
                if complete && pay(cx, ACTION_BYTES, 0)? {
                    self.search = Some(Search::new(&self.primitives));
                    self.phase = Phase::FindPrimitive;
                }
                return Ok(!complete || matches!(self.phase, Phase::FindPrimitive));
            }
            Phase::NextPane if self.primitives.positions.is_some() => {
                self.primitives.close_step(cx)?;
                return Ok(false);
            }
            Phase::Complete => return Ok(false),
            _ => {}
        }
        let reads = match self.phase {
            Phase::ModelId | Phase::UniqueBreps | Phase::FindBrep | Phase::FindPaneTopology | Phase::FindPrimitive => 2 * COMPARE_BYTES,
            _ => 0,
        };
        if !pay(cx, ACTION_BYTES + reads, 0)? { return Ok(false); }
        match self.phase {
            Phase::Header => {
                if wire.schema != "spatial.modelspace" || wire.revision != 1 { return Err(invalid("spatial modelspace schema or revision differs")); }
                if wire.models.len() > 4 { return Err(invalid("spatial modelspace has too many panes")); }
                self.phase = Phase::Model;
            }
            Phase::Model => {
                if let Some(member) = wire.models.get(self.model) {
                    let pane = cad_pane_from_model_definition_id(&member.id).ok_or_else(|| invalid("spatial pane identity is unknown"))?;
                    let bit = 1u8 << (pane as u8);
                    if member.child_id.is_empty() || self.pane_ids & bit != 0 || member.semio_model.schema != STDIO_SEMIOMODEL_DOCUMENT_SCHEMA {
                        return Err(invalid("spatial model identity or schema is invalid"));
                    }
                    self.pane_ids |= bit;
                    self.prior_model = 0;
                    self.phase = Phase::ModelId;
                } else { self.phase = Phase::Brep; }
            }
            Phase::ModelId => {
                if self.prior_model == self.model {
                    self.model += 1;
                    self.phase = Phase::Model;
                } else if let Some(order) = compare(Key::plain(&wire.models[self.prior_model].child_id), Key::plain(&wire.models[self.model].child_id), &mut self.compared) {
                    if order == Ordering::Equal { return Err(invalid("spatial model child identity is duplicated")); }
                    self.prior_model += 1;
                }
            }
            Phase::Brep => {
                if let Some(member) = wire.breps.get(self.brep) {
                    if member.child_id.is_empty() || member.snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA { return Err(invalid("spatial topology identity or schema is invalid")); }
                    self.brep += 1;
                } else { self.phase = Phase::SortBreps; }
            }
            Phase::UniqueBreps => {
                let positions = self.breps.positions();
                if self.brep >= positions.len() {
                    self.model = 0;
                    self.phase = Phase::Element;
                } else if let Some(order) = compare(Key::plain(brep_key(positions[self.brep - 1])), Key::plain(brep_key(positions[self.brep])), &mut self.compared) {
                    if order == Ordering::Equal { return Err(invalid("spatial topology child identity is duplicated")); }
                    self.brep += 1;
                }
            }
            Phase::Element => {
                let Some(model) = wire.models.get(self.model) else { self.phase = Phase::Complete; return Ok(true); };
                let Some(element) = model.semio_model.elements.get(self.element) else { self.phase = Phase::NextPane; return Ok(true); };
                match &element.geometry {
                    GeometryRef::None => self.phase = Phase::Property,
                    GeometryRef::Brep { .. } => { self.search = Some(Search::new(&self.breps)); self.phase = Phase::FindBrep; }
                    _ => return Err(invalid("spatial model references unavailable topology")),
                }
            }
            Phase::Property => {
                let element = &wire.models[self.model].semio_model.elements[self.element];
                let Some(set) = element.psets.get(self.set) else { self.next_element(); return Ok(true); };
                if set.name != CAD_PRIMITIVE_PSET { self.next_set(); }
                else if let Some(property) = set.properties.get(self.property) {
                    self.fields.capture(&property.key, self.property, matches!(&property.value, PsetValue::Text { .. }));
                    self.property += 1;
                } else if let Some(primitive) = self.fields.primitive() {
                    self.primitive = primitive;
                    if self.topology.is_some() {
                        self.search = Some(Search::new(&self.primitives));
                        self.phase = Phase::FindPrimitive;
                    } else {
                        self.search = Some(Search::new(&self.breps));
                        self.phase = Phase::FindPaneTopology;
                    }
                } else { self.next_set(); }
            }
            Phase::FindBrep => {
                let GeometryRef::Brep { brep_id } = &wire.models[self.model].semio_model.elements[self.element].geometry else { unreachable!() };
                if let Some(result) = self.search.as_mut().expect("selected brep search").step(&self.breps, Key::plain(brep_id), brep_key) {
                    result.ok_or_else(|| invalid("spatial model references unavailable topology"))?;
                    self.search = None;
                    self.next_element();
                }
            }
            Phase::FindPaneTopology => {
                let model = &wire.models[self.model].child_id;
                let key = Key(model.strip_suffix("-model").unwrap_or(model).as_bytes(), b"-topology");
                if let Some(result) = self.search.as_mut().expect("selected pane-topology search").step(&self.breps, key, brep_key) {
                    self.topology = Some(result.ok_or_else(|| invalid("spatial pane primitive topology is absent"))?);
                    self.search = None;
                    self.phase = Phase::SortPrimitives;
                }
            }
            Phase::FindPrimitive => {
                let topology = &wire.breps[self.topology.expect("pane topology was found")].snapshot;
                let element = &wire.models[self.model].semio_model.elements[self.element];
                let PsetValue::Text { value } = &element.psets[self.set].properties[self.primitive].value else { unreachable!() };
                if let Some(result) = self.search.as_mut().expect("selected primitive search").step(&self.primitives, Key::plain(value), |ordinal| primitive_key(topology, ordinal)) {
                    result.ok_or_else(|| invalid("spatial pane primitive is absent from its topology"))?;
                    self.search = None;
                    self.next_set();
                }
            }
            Phase::NextPane => {
                self.model += 1;
                self.element = 0;
                self.topology = None;
                self.phase = Phase::Element;
            }
            Phase::SortBreps | Phase::SortPrimitives | Phase::Complete => unreachable!(),
        }
        Ok(true)
    }

    /// 🪫️ Reports whether both retained identity indexes have returned.
    pub fn terminal_is_empty(&self) -> bool { self.primitives.positions.is_none() && self.breps.positions.is_none() }

    /// 📏️ Quotes the next selected retained index release.
    pub fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        let positions = self.primitives.positions.as_ref().or_else(|| self.breps.positions.as_ref());
        Ok(positions.map(|positions| RetirementDemand { copy_bytes: ACTION_BYTES, release_bytes: positions.capacity() * size_of::<usize>(), depth: 1, ..Default::default() }).unwrap_or_default())
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(invalid("spatial validation close changed its original turn")); }
        if self.primitives.positions.is_some() {
            self.primitives.close_step(cx)?;
            return Ok(false);
        }
        self.breps.close_step(cx)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
