//! 🧰️ Source-funded preparation of a typed GLB scene.
use super::{GlbChunk, GlbTriangleScene, GltfDocument, MeshAccessorRange};
use crate::glb_ranges::{named_accessor_span, numeric_accessor_span, validate_span_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::GltfAssetVersionCheck;
use semio_framework_job::{close_original_effect_step, InteractiveJobCloseStep, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

/// 📏️ Largest single contiguous backing this preparation admits.
pub const MAXIMUM_SCENE_PLAN_BACKING_BYTES: usize = 65_536;
const META: usize = 16 * size_of::<usize>();

#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
struct Owners { document: Option<GltfDocument>, spans: Vec<MeshAccessorRange>, roots: Vec<usize>, marks: Vec<u8>, label: Option<String> }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Version, Count, ReserveSpans, Scan, Label, Append, ReserveRoots, ReserveMarks, InitMarks, Mark, Roots, Ready, Taken }

/// 🧮️ One Source-owned document and its incrementally prepared scene indexes.
pub struct GlbScenePreparation {
    owners: ControlledRetirement<Owners>, binding: OriginalSourceBinding, bin: GlbChunk,
    version: GltfAssetVersionCheck, phase: Phase, mesh: usize, primitive: usize, attribute: usize, position: Option<usize>,
    span_count: usize, tag: u8, node: usize, child: usize,
}

/// ⏭️ One preparation transition, or a finished owned scene ready for transfer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparationStep { Pending, Progress, Ready }

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(copy_bytes: usize, capacity_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() } }
fn bounded(bytes: usize) -> Result<usize, ValueError> {
    if bytes > MAXIMUM_SCENE_PLAN_BACKING_BYTES { return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "scene-plan-backing-budget-exceeded")); }
    Ok(bytes)
}

impl GlbScenePreparation {
    /// 📏️ Quotes the fixed Source owner and document slot transfer.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<Option<GltfDocument>>(), 0) }

    /// 🌱️ Moves a typed document only after validation and Source admission.
    pub fn begin_original(document: &mut Option<GltfDocument>, bin: GlbChunk, slot: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(owner) = slot.as_ref() {
            owner.validate(cx)?;
            if document.is_some() || owner.bin != bin { return Err(invalid("scene-preparation-birth-changed").into()); }
            return Ok(true);
        }
        let source = document.as_ref().ok_or_else(|| invalid("scene-document-missing"))?;
        validate_span_document(source, bin).map_err(invalid)?;
        let demand = Self::birth_demand();
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let binding = OriginalSourceBinding::borrow(cx);
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        *slot = Some(Self { owners: ControlledRetirement::retain(Owners { document: document.take(), spans: Vec::new(), roots: Vec::new(), marks: Vec::new(), label: None }), binding, bin, version: GltfAssetVersionCheck::default(), phase: Phase::Version, mesh: 0, primitive: 0, attribute: 0, position: None, span_count: 0, tag: 0, node: 0, child: 0 });
        Ok(true)
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), ValueError> { if self.binding.matches(cx) { Ok(()) } else { Err(invalid("scene-preparation-source-changed")) } }
    fn owners(&self) -> Result<&Owners, ValueError> { self.owners.original().ok_or_else(|| invalid("scene-preparation-closing")) }
    fn document(&self) -> Result<&GltfDocument, ValueError> { self.owners()?.document.as_ref().ok_or_else(|| invalid("scene-document-missing")) }
    fn selected_roots(&self) -> Result<Option<&[usize]>, ValueError> {
        let document = self.document()?;
        match document.scene.or_else(|| (!document.scenes.is_empty()).then_some(0)) {
            Some(index) => Ok(Some(&document.scenes.get(index).ok_or_else(|| invalid("invalid-triangle-scene"))?.nodes)),
            None => Ok(None),
        }
    }
    fn target_roots(&self) -> Result<usize, ValueError> { Ok(self.selected_roots()?.map_or(self.document()?.nodes.len(), <[usize]>::len)) }
    fn label_text(&self) -> &'static str { if self.tag == 0 { "POSITION" } else { "INDICES" } }

    /// 📏️ Quotes the next bounded node, attribute, allocation, or output move.
    pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        let capacity = match self.phase {
            Phase::ReserveSpans => bounded(self.span_count.checked_mul(size_of::<MeshAccessorRange>()).ok_or_else(|| invalid("scene-span-count-overflow"))?)?,
            Phase::ReserveRoots => bounded(self.target_roots()?.checked_mul(size_of::<usize>()).ok_or_else(|| invalid("scene-root-count-overflow"))?)?,
            Phase::ReserveMarks => bounded(self.document()?.nodes.len())?,
            Phase::Label => self.label_text().len(),
            _ => 0,
        };
        let copy = META + if self.phase == Phase::InitMarks { 1 } else if self.phase == Phase::Label { self.label_text().len() } else { 0 };
        Ok(if self.phase == Phase::Ready { Self::take_demand() } else if self.phase == Phase::Taken { RetirementDemand::default() } else { fixed(copy, capacity) })
    }

    fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.next_demand()?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes { return Ok(Default::default()); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        let mut copied = META;
        let mut allocated = 0;
        match self.phase {
            Phase::Version => {
                let doc = self.owners.original().and_then(|owner| owner.document.as_ref()).ok_or_else(|| invalid("scene-document-missing"))?;
                if self.version.advance(&doc.asset).map_err(invalid)? { self.phase = Phase::Count; }
            }
            Phase::Count => {
                let doc = self.owners.original().and_then(|owner| owner.document.as_ref()).ok_or_else(|| invalid("scene-document-missing"))?;
                if self.mesh == doc.meshes.len() { self.phase = Phase::ReserveSpans; self.mesh = 0; self.primitive = 0; }
                else if self.primitive == doc.meshes[self.mesh].primitives.len() { self.mesh += 1; self.primitive = 0; }
                else {
                    let primitive = &doc.meshes[self.mesh].primitives[self.primitive];
                    let mode = primitive.mode.unwrap_or(4);
                    if mode == 2 || mode > 6 { return Err(invalid("unsupported-triangle-mode")); }
                    if matches!(mode, 4..=6) {
                        if primitive.extensions.is_some() || !primitive.targets.is_empty() { return Err(invalid("unsupported-glb-primitive")); }
                        self.span_count = self.span_count.checked_add(1 + usize::from(primitive.indices.is_some())).ok_or_else(|| invalid("scene-span-count-overflow"))?;
                    }
                    self.primitive += 1;
                }
            }
            Phase::ReserveSpans | Phase::ReserveRoots | Phase::ReserveMarks => {
                if demand.capacity_bytes != 0 && effect.actual().is_some() { return Err(invalid("scene-plan-allocation-marker-occupied")); }
                if demand.capacity_bytes != 0 { *effect.actual() = Some(0); }
                let roots = if self.phase == Phase::ReserveRoots { self.target_roots()? } else { 0 };
                let nodes = if self.phase == Phase::ReserveMarks { self.document()?.nodes.len() } else { 0 };
                let owner = self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?;
                allocated = match self.phase {
                    Phase::ReserveSpans => { owner.spans.try_reserve_exact(self.span_count).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-span-allocation"))?; owner.spans.capacity().checked_mul(size_of::<MeshAccessorRange>()).ok_or_else(|| invalid("scene-span-count-overflow"))? },
                    Phase::ReserveRoots => { owner.roots.try_reserve_exact(roots).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-root-allocation"))?; owner.roots.capacity().checked_mul(size_of::<usize>()).ok_or_else(|| invalid("scene-root-count-overflow"))? },
                    _ => { owner.marks.try_reserve_exact(nodes).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-mark-allocation"))?; owner.marks.capacity() },
                };
                if demand.capacity_bytes != 0 { *effect.actual() = Some(allocated); }
                self.phase = match self.phase { Phase::ReserveSpans => Phase::Scan, Phase::ReserveRoots => if self.selected_roots()?.is_some() { Phase::Roots } else { Phase::ReserveMarks }, _ => Phase::InitMarks };
            }
            Phase::Scan => {
                let doc = self.owners.original().and_then(|owner| owner.document.as_ref()).ok_or_else(|| invalid("scene-document-missing"))?;
                if self.mesh == doc.meshes.len() { self.mesh = 0; self.primitive = 0; self.phase = Phase::ReserveRoots; }
                else if self.primitive == doc.meshes[self.mesh].primitives.len() { self.mesh += 1; self.primitive = 0; self.attribute = 0; self.position = None; }
                else {
                    let primitive = &doc.meshes[self.mesh].primitives[self.primitive];
                    if !matches!(primitive.mode.unwrap_or(4), 4..=6) { self.primitive += 1; self.attribute = 0; self.position = None; }
                    else if let Some((semantic, index)) = primitive.attributes.get(self.attribute) {
                        if semantic == "POSITION" { if self.position.is_some() { return Err(invalid("duplicate-glb-position")); } self.position = Some(*index); }
                        self.attribute += 1;
                    } else {
                        let index = self.position.ok_or_else(|| invalid("glb-position-missing"))?;
                        let count = doc.accessors.get(index).ok_or_else(|| invalid("invalid-glb-accessor"))?.count;
                        numeric_accessor_span(doc, self.bin, "POSITION", index, count).map_err(invalid)?;
                        self.tag = 0; self.phase = Phase::Label;
                    }
                }
            }
            Phase::Label => {
                if effect.actual().is_some() { return Err(invalid("scene-plan-allocation-marker-occupied")); }
                *effect.actual() = Some(0);
                let label = self.label_text();
                let mut value = String::new();
                value.try_reserve_exact(label.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "scene-label-allocation"))?;
                allocated = value.capacity();
                *effect.actual() = Some(allocated);
                value.push_str(label);
                copied += label.len();
                self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?.label = Some(value);
                self.phase = Phase::Append;
            }
            Phase::Append => {
                let doc = self.owners.original().and_then(|owner| owner.document.as_ref()).ok_or_else(|| invalid("scene-document-missing"))?;
                let primitive = &doc.meshes[self.mesh].primitives[self.primitive];
                let pos = self.position.ok_or_else(|| invalid("glb-position-missing"))?;
                let index = if self.tag == 0 { pos } else { primitive.indices.ok_or_else(|| invalid("invalid-glb-indices"))? };
                let count = doc.accessors.get(pos).ok_or_else(|| invalid("invalid-glb-accessor"))?.count;
                let numeric = numeric_accessor_span(doc, self.bin, self.label_text(), index, count).map_err(invalid)?;
                let more = self.tag == 0 && primitive.indices.is_some();
                let owner = self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?;
                if owner.spans.len() >= self.span_count || owner.spans.len() == owner.spans.capacity() { return Err(invalid("scene-span-capacity-lost")); }
                let label = owner.label.take().ok_or_else(|| invalid("scene-label-missing"))?;
                owner.spans.push(named_accessor_span(numeric, self.mesh, self.primitive, label, index));
                if more { self.tag = 1; self.phase = Phase::Label; } else { self.primitive += 1; self.attribute = 0; self.position = None; self.phase = Phase::Scan; }
            }
            Phase::InitMarks => {
                let nodes = self.document()?.nodes.len();
                let owner = self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?;
                let count = (nodes - owner.marks.len()).min(256).min(grant.maximum_copy_bytes - META);
                owner.marks.resize(owner.marks.len() + count, 0); copied += count;
                if owner.marks.len() == nodes { self.phase = Phase::Mark; }
            }
            Phase::Mark => {
                let doc = self.owners.original().and_then(|owner| owner.document.as_ref()).ok_or_else(|| invalid("scene-document-missing"))?;
                if self.node == doc.nodes.len() { self.node = 0; self.phase = Phase::Roots; }
                else if self.child == doc.nodes[self.node].children.len() { self.node += 1; self.child = 0; }
                else {
                    let child = doc.nodes[self.node].children[self.child];
                    *self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?.marks.get_mut(child).ok_or_else(|| invalid("invalid-triangle-scene-child"))? = 1;
                    self.child += 1;
                }
            }
            Phase::Roots => {
                let selected = self.selected_roots()?;
                let implicit = selected.is_none();
                let nodes = self.document()?.nodes.len();
                let candidate = match selected { Some(roots) => roots.get(self.node).copied(), None => (self.node < nodes).then_some(self.node) };
                if let Some(index) = candidate {
                    if index >= nodes { return Err(invalid("invalid-triangle-scene-node")); }
                    let owner = self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?;
                    if !owner.marks.is_empty() && owner.marks[index] != 0 { self.node += 1; }
                    else { if owner.roots.len() == owner.roots.capacity() { return Err(invalid("scene-root-capacity-lost")); } owner.roots.push(index); self.node += 1; }
                } else {
                    let owner = self.owners.original().ok_or_else(|| invalid("scene-preparation-closing"))?;
                    if implicit && nodes != 0 && owner.roots.is_empty() { return Err(invalid("invalid-triangle-scene-roots")); }
                    if owner.spans.len() != self.span_count || owner.label.is_some() { return Err(invalid("scene-span-count-mismatch")); }
                    self.phase = Phase::Ready;
                }
            }
            Phase::Ready | Phase::Taken => return Ok(Default::default()),
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, retained_capacity_bytes: allocated, ..Default::default() };
        if allocated > grant.maximum_capacity_bytes || allocated > MAXIMUM_SCENE_PLAN_BACKING_BYTES { return Err(invalid("scene-plan-allocation-exceeded-grant").with_retained_progress(progress)); }
        Ok(progress)
    }

    /// ⏭️ Executes at most one paid preparation transition.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<PreparationStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if cx.is_cancelled() { return Err(invalid("scene-preparation-cancelled").into()); }
        if self.phase == Phase::Ready { return Ok(PreparationStep::Ready); }
        if self.phase == Phase::Taken { return Err(invalid("scene-preparation-already-taken").into()); }
        let demand = self.next_demand()?;
        if cx.should_yield() || !cx.retained_work_can_enter(demand) { return Ok(PreparationStep::Pending); }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| self.step(effect))? else { return Ok(PreparationStep::Pending); };
        cx.consume_work(work);
        match result { Ok(progress) => { cx.consume_retained(progress)?; Ok(if self.phase == Phase::Ready { PreparationStep::Ready } else if progress.copied_items == 0 { PreparationStep::Pending } else { PreparationStep::Progress }) }, Err(error) => { cx.consume_retained(error.retained_progress())?; Err(error.into()) } }
    }

    /// 📏️ Quotes transfer of the finished scene owner.
    pub fn take_demand() -> RetirementDemand { fixed(size_of::<GlbTriangleScene>() + size_of::<Option<GltfDocument>>() + 4 * size_of::<usize>(), 0) }

    /// 📦️ Transfers the prepared document and its indexes without cloning them.
    pub fn take_scene(&mut self, cx: &mut StepContext<'_>) -> Result<Option<GlbTriangleScene>, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.phase != Phase::Ready { return Err(invalid("scene-preparation-not-ready").into()); }
        let demand = Self::take_demand();
        if cx.should_yield() || cx.is_cancelled() || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(demand) { return Ok(None); }
        let owner = self.owners.original_mut().ok_or_else(|| invalid("scene-preparation-closing"))?;
        let document = owner.document.take().ok_or_else(|| invalid("scene-document-missing"))?;
        let scene = GlbTriangleScene { document, spans: std::mem::take(&mut owner.spans), roots: std::mem::take(&mut owner.roots), root_marks: std::mem::take(&mut owner.marks) };
        self.phase = Phase::Taken;
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(scene))
    }

    /// 📏️ Quotes the next retained-owner retirement transition.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { if self.owners.terminal_is_empty() { Ok(RetirementDemand::default()) } else { self.owners.next_demand(body) } }

    /// 🛑️ Retires all untransferred document and index ownership under the same Source.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.owners.terminal_is_empty() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        close_original_effect_step(cx, demand, |effect| self.owners.step(body, effect))
    }

    /// 🧹️ Whether all retained preparation ownership has retired.
    pub fn terminal_is_empty(&self) -> bool { self.owners.terminal_is_empty() }
}


#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{OriginalJobFixtureCaller, OperationId, Generation};
    use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};

    fn now() -> Option<u64> { Some(1000) }
    fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 } }

    fn source() -> (GltfDocument, GlbChunk) {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/glb-accessors.json")).unwrap();
        let hex = fixture["glbHex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let mut scan = super::super::GlbSceneScan::new(bytes.len()).unwrap();
        let layout = loop {
            if let Some(layout) = scan.take_layout() { break layout; }
            let range = scan.next_range().unwrap();
            scan.accept(range.start, &bytes[range.clone()]).unwrap();
        };
        let json = &bytes[layout.metadata.offset..layout.metadata.offset + layout.metadata.length];
        (super::super::read_bounded_metadata(json).unwrap(), layout.bin)
    }

    fn run(implicit_roots: bool) {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/scene-preparation.json")).unwrap();
        assert_eq!(fixture["maxBackingBytes"].as_u64().unwrap() as usize, MAXIMUM_SCENE_PLAN_BACKING_BYTES);
        let (mut value, bin) = source();
        if implicit_roots { value.scene = None; value.scenes.clear(); }
        let mut document = Some(value);
        let mut prep = None;
        let mut parent = OriginalJobFixtureCaller::admit(OperationId(850), Generation(1), stock(), now, 1500, 100000);
        let mut cx = parent.lend_context();
        let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..cx.retained_grant() };
        assert!(!cx.with_retained_loan(denied, |cx| GlbScenePreparation::begin_original(&mut document, bin, &mut prep, cx)).unwrap());
        assert!(document.is_some() && prep.is_none());
        assert!(GlbScenePreparation::begin_original(&mut document, bin, &mut prep, &mut cx).unwrap());
        assert!(document.is_none());
        let prep = prep.as_mut().unwrap();
        let mut ready = false;
        for _ in 0..65536 { if prep.advance(&mut cx).unwrap() == PreparationStep::Ready { ready = true; break; } }
        assert!(ready);
        let scene = prep.take_scene(&mut cx).unwrap().unwrap();
        assert_eq!(scene.spans.len(), fixture["expected"]["spans"].as_u64().unwrap() as usize);
        assert_eq!(scene.roots, vec![fixture["expected"]["roots"][0].as_u64().unwrap() as usize]);
        let summary = scene.summary().unwrap();
        assert_eq!(summary.faces, fixture["expected"]["faces"].as_u64().unwrap() as usize);
        for _ in 0..65536 { if prep.terminal_is_empty() { break; } prep.close_step(&mut cx).unwrap(); }
        assert!(prep.terminal_is_empty());
        let mut scene = ControlledRetirement::new(scene).unwrap_or_else(|_| panic!("scene retirement unsupported"));
        for _ in 0..65536 {
            if scene.terminal_is_empty() { break; }
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = scene.next_demand(body).unwrap();
            close_original_effect_step(&mut cx, demand, |effect| scene.step(body, effect)).unwrap();
        }
        assert!(scene.terminal_is_empty());
        drop(cx);
        parent.retire(stock());
    }

    #[test]
    fn source_preparation_preserves_document_through_explicit_and_inferred_roots() { run(false); run(true); }

    #[test]
    fn cancellation_retires_partial_preparation() {
        let (document, bin) = source();
        let mut document = Some(document);
        let mut prep = None;
        let mut parent = OriginalJobFixtureCaller::admit(OperationId(852), Generation(1), stock(), now, 1500, 100000);
        let mut cx = parent.lend_context();
        assert!(GlbScenePreparation::begin_original(&mut document, bin, &mut prep, &mut cx).unwrap());
        let prep = prep.as_mut().unwrap();
        for _ in 0..10 { prep.advance(&mut cx).unwrap(); }
        drop(cx);
        parent.cancel().cancel_now();
        parent.fund_fuel(100000);
        let mut cx = parent.lend_context();
        for _ in 0..65536 { if prep.terminal_is_empty() { break; } prep.close_step(&mut cx).unwrap(); }
        assert!(prep.terminal_is_empty());
        drop(cx);
        parent.retire(stock());
    }

    #[test]
    fn invalid_bin_refuses_without_consuming_document() {
        let (document, mut bin) = source();
        bin.length = 0;
        let mut document = Some(document);
        let mut prep = None;
        let mut parent = OriginalJobFixtureCaller::admit(OperationId(851), Generation(1), stock(), now, 1500, 100000);
        let mut cx = parent.lend_context();
        assert!(GlbScenePreparation::begin_original(&mut document, bin, &mut prep, &mut cx).is_err());
        assert!(document.is_some() && prep.is_none());
        let mut document = ControlledRetirement::new(document.take().unwrap()).unwrap_or_else(|_| panic!("document retirement unsupported"));
        for _ in 0..65536 {
            if document.terminal_is_empty() { break; }
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = document.next_demand(body).unwrap();
            close_original_effect_step(&mut cx, demand, |effect| document.step(body, effect)).unwrap();
        }
        assert!(document.terminal_is_empty());
        drop(cx);
        parent.retire(stock());
    }
}
