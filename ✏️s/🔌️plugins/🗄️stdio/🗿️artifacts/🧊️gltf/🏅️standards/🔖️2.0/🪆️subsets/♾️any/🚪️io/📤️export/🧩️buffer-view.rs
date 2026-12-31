//! 🪟️ Paid source-backed projections of promoted buffer views and extension selectors.
use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalJsonTree as Tree, retained_alias, retained_alias_demand, retained_alias_work_demand};
use semio_framework_value::{PagedList, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedOwnedProjection}};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfBufferView, GltfJson};
use crate::standards::v2_0::subsets::any::io::export::buffer_references::{buffer_references, BufferReferences};
use std::mem::size_of;

fn refusal(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn swapped(index: usize, primary: usize) -> usize {
    if index == 0 { primary } else if index == primary { 0 } else { index }
}
fn swapped_number(index: f64, primary: usize) -> f64 {
    if index == 0.0 { primary as f64 } else if index == primary as f64 { 0.0 } else { index }
}

/// 🔎️ Searches one original meshopt object without cloning or replaying its prefix.
#[derive(semio_framework_value::RetireOwned)]
pub struct SelectorScan {
    source: (u64, usize, usize, usize),
    primary: usize,
    next: usize,
    answer: Option<(usize, f64)>,
}
impl SelectorScan {
    /// 📥️ Binds the scan to an exact original extension value.
    pub fn admit(source: RetainedCloneRef<'_, GltfJson>, primary: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        if !matches!(source.get(), GltfJson::Object(_)) { return Err(refusal("invalid meshopt buffer selector")); }
        Ok(Some((Self { source: source.reference_identity(), primary, next: 0, answer: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
    /// ⏭️ Examines exactly one field, preserving the reference writer's first-match rule.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, GltfJson>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.source != source.reference_identity() { return Err(refusal("meshopt selector source changed")); }
        if self.answer.is_some() { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(Default::default()); }
        let GltfJson::Object(fields) = source.get() else { return Err(refusal("meshopt selector changed")); };
        let Some((name, value)) = fields.get(self.next) else { return Err(refusal("invalid meshopt buffer selector")); };
        if name == "buffer" {
            let GltfJson::Number(number) = value else { return Err(refusal("invalid meshopt buffer selector")); };
            self.answer = Some((self.next, swapped_number(*number, self.primary)));
        } else {
            self.next = self.next.checked_add(1).ok_or_else(|| refusal("meshopt selector index overflow"))?;
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 🧩️ One original extension value with an optional stable replacement scalar.
#[derive(semio_framework_value::RetireOwned)]
pub struct ExtensionValue {
    source: RetainedOwnedProjection<GltfJson>,
    selected: Option<usize>,
    replacement: f64,
}
impl ExtensionValue {
    /// 📥️ Binds an untouched extension or a completed scan to its exact original value.
    pub fn admit(source: RetainedCloneRef<'_, GltfJson>, scan: Option<&SelectorScan>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let (selected, replacement) = match scan {
            Some(scan) if scan.source != source.reference_identity() => return Err(refusal("meshopt selector source changed")),
            Some(scan) => { let (field, value) = scan.answer.ok_or_else(|| refusal("meshopt selector scan incomplete"))?; (Some(field), value) },
            None => (None, 0.0),
        };
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<Self>() - size_of::<RetainedOwnedProjection<GltfJson>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).ok_or_else(|| refusal("extension value demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < retained_alias_work_demand(source)?.saturating_add(1) { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let Some((source, mut progress)) = retained_alias(source, effect)? else { return Ok(None); };
        progress.copied_bytes = progress.copied_bytes.checked_add(state).expect("preflighted extension state");
        Ok(Some((Self { source, selected, replacement }, progress)))
    }
}
impl Tree for ExtensionValue {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> {
        let value = self.source.borrow()?;
        value.get().canonical_tree_node()
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> {
        let value = self.source.borrow()?;
        value.get().canonical_tree_key(ordinal)
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> {
        if self.selected == Some(ordinal) { return Ok(&self.replacement); }
        let value = self.source.borrow()?;
        value.get().canonical_tree_child(ordinal)
    }
}

/// 🗂️ Ordered original extension keys paired with individually retained value owners.
#[derive(semio_framework_value::RetireOwned)]
pub struct ViewExtensions {
    original: RetainedOwnedProjection<GltfJson>,
    values: PagedList<ExtensionValue, {usize::MAX}>,
    primary: usize,
    total: usize,
}
impl Tree for ViewExtensions {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> {
        let original = self.original.borrow()?;
        let GltfJson::Object(fields) = original.get() else { return Err(refusal("buffer view extensions are not an object")); };
        if self.values.len() != self.total || self.total != fields.len() { return Err(refusal("buffer view extensions are incomplete")); }
        Ok(Node::Object(fields.len()))
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> {
        let original = self.original.borrow()?;
        original.get().canonical_tree_key(ordinal)
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> {
        self.values.get(ordinal).map(|value| value as &dyn Tree).ok_or_else(|| refusal("extension ordinal is absent"))
    }
}

/// 🏗️ Incrementally binds each ordered extension to its own original ordinal.
#[derive(semio_framework_value::RetireOwned)]
pub struct ViewExtensionsBuilder {
    owner: Option<ViewExtensions>,
    scan: Option<SelectorScan>,
    pending: Option<ExtensionValue>,
}
impl ViewExtensionsBuilder {
    /// 📥️ Binds the exact original object and selected primary permutation.
    pub fn admit(source: RetainedCloneRef<'_, GltfJson>, primary: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<Self>() - size_of::<RetainedOwnedProjection<GltfJson>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).ok_or_else(|| refusal("extension builder demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < retained_alias_work_demand(source)?.saturating_add(1) { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let GltfJson::Object(fields) = source.get() else { return Err(refusal("invalid promoted extension source")); };
        if primary == 0 { return Err(refusal("invalid promoted extension source")); }
        let total = fields.len();
        let Some((original, mut progress)) = retained_alias(source, effect)? else { return Ok(None); };
        progress.copied_bytes = progress.copied_bytes.checked_add(state).expect("preflighted builder state");
        Ok(Some((Self { owner: Some(ViewExtensions { original, values: PagedList::empty(), primary, total }), scan: None, pending: None }, progress)))
    }
    /// 📍️ Returns the next exact original extension ordinal, or none when complete.
    pub fn next_ordinal(&self) -> Result<Option<usize>, ValueError> {
        let Some(owner) = &self.owner else { return Ok(None); };
        let next = owner.values.len();
        if next > owner.total { return Err(refusal("extension list exceeds original")); }
        Ok((next < owner.total).then_some(next))
    }
    pub fn is_complete(&self) -> Result<bool, ValueError> {
        Ok(self.owner.is_some() && self.next_ordinal()?.is_none() && self.scan.is_none() && self.pending.is_none())
    }
    /// ⏭️ Performs one paid reservation, scan step, source alias, or reserved placement.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, GltfJson>, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome};
        let Some(owner) = self.owner.as_mut() else { return Err(refusal("extension builder has transferred")); };
        if !owner.original.matches_source(source) { return Err(refusal("extension builder source changed")); }
        let index = owner.values.len();
        if index >= owner.total { return Err(refusal("extension builder is complete")); }
        if index != ordinal { return Err(refusal("extension builder ordinal changed")); }
        if self.pending.is_none() && !owner.values.has_reserved_slot() {
            return match owner.values.reserve_one_funded(effect).result {
                Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, copied_bytes }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
        }
        let projection = RetainedCloneRef::<GltfJson>::projection_demand::<GltfJson>();
        let lookup = projection.copy_bytes;
        let projection_work = RetainedCloneRef::<GltfJson>::projection_work_demand(1)?;
        let lookup_work = projection_work.checked_add(1).ok_or_else(|| refusal("extension lookup work overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), projection) || effect.remaining_work_units()? < lookup_work || !effect.performed(lookup_work)? { return Ok(Default::default()); }
        let GltfJson::Object(fields) = source.get() else { return Err(refusal("buffer view extensions changed")); };
        if fields.len() != owner.total { return Err(refusal("buffer view extension count changed")); }
        let turn = source.project_paid(index, 1, projection_work, effect.grant(), |parent| {
            let result = match parent {
                GltfJson::Object(entries) => entries.get(index).map(|(_, value)| value).ok_or_else(|| refusal("extension ordinal is absent")),
                _ => Err(refusal("buffer view extensions changed")),
            };
            semio_framework_value::RetainedWorkOutcome { result, work: 1 }
        });
        if turn.work != u128::from(projection_work) { return Err(refusal("extension lookup work changed")); }
        let (child, projected) = turn.result?.ok_or_else(|| refusal("extension lookup lost its paid grant"))?;
        if projected.copied_bytes != lookup { return Err(refusal("extension lookup copy quote changed")); }
        let lookup_progress = RetainedCloneProgress { copied_bytes: lookup, ..Default::default() };
        if let Some(pending) = &self.pending {
            if !pending.source.matches_source(child) { return Err(refusal("pending extension source changed")); }
            let mut demand = owner.values.push_reserved_source_demand().map_err(ValueError::from)?;
            demand.copy_bytes = demand.copy_bytes.checked_add(lookup).ok_or_else(|| refusal("extension placement demand overflow"))?;
            let work = owner.values.push_reserved_source_work_demand().map_err(ValueError::from)?;
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(lookup_progress); }
            let mut progress = owner.values.push_reserved_effect(&mut self.pending, effect).result?.progress();
            progress.copied_bytes = progress.copied_bytes.checked_add(lookup).expect("preflighted extension lookup");
            return Ok(progress);
        }
        let selected = match buffer_references(&fields[index].0) {
            Some(BufferReferences::BufferViewField("buffer")) => true,
            Some(BufferReferences::BufferViewField(_)) => return Err(refusal("unsupported registered buffer selector field")),
            Some(BufferReferences::None) | None => false,
        };
        if selected && self.scan.is_none() {
            let demand = RetirementDemand { copy_bytes: lookup + size_of::<SelectorScan>() + size_of::<Option<SelectorScan>>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(lookup_progress); }
            let Some((scan, mut progress)) = SelectorScan::admit(child, owner.primary, effect)? else { return Ok(lookup_progress); };
            progress.copied_bytes = progress.copied_bytes.checked_add(lookup + size_of::<Option<SelectorScan>>()).expect("preflighted scan slot");
            self.scan = Some(scan);
            return Ok(progress);
        }
        if let Some(scan) = self.scan.as_mut() {
            if !selected || scan.source != child.reference_identity() || scan.primary != owner.primary { return Err(refusal("extension scan owner changed")); }
            if scan.answer.is_none() {
                let demand = RetirementDemand { copy_bytes: lookup + size_of::<SelectorScan>(), depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(lookup_progress); }
                let mut progress = scan.advance(child, effect)?;
                progress.copied_bytes = progress.copied_bytes.checked_add(lookup).expect("preflighted extension lookup");
                return Ok(progress);
            }
        }
        let scan_bytes = if self.scan.is_some() { size_of::<Option<SelectorScan>>() } else { 0 };
        let extra = size_of::<Option<ExtensionValue>>().checked_add(scan_bytes).ok_or_else(|| refusal("extension pending demand overflow"))?;
        let mut demand = retained_alias_demand(child)?;
        let state = size_of::<ExtensionValue>() - size_of::<RetainedOwnedProjection<GltfJson>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).and_then(|v| v.checked_add(extra)).and_then(|v| v.checked_add(lookup)).ok_or_else(|| refusal("extension pending demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < retained_alias_work_demand(child)?.saturating_add(1) { return Ok(lookup_progress); }
        let Some((value, mut progress)) = ExtensionValue::admit(child, self.scan.as_ref(), effect)? else { return Ok(lookup_progress); };
        progress.copied_bytes = progress.copied_bytes.checked_add(extra + lookup).expect("preflighted pending extension");
        self.scan = None;
        self.pending = Some(value);
        Ok(progress)
    }
    /// 🫴️ Transfers the complete owner only after its original slots and state are funded.
    pub fn take(&mut self, source: RetainedCloneRef<'_, GltfJson>, output: &mut Option<ViewExtensions>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(refusal("extension owner destination is occupied")); }
        let owner = self.owner.as_ref().ok_or_else(|| refusal("extension builder has transferred"))?;
        if !owner.original.matches_source(source) { return Err(refusal("extension builder source changed")); }
        if !self.is_complete()? { return Err(refusal("extension builder is incomplete")); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<ViewExtensions>>() * 2 + size_of::<ViewExtensions>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        *output = self.owner.take();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub fn terminal_is_empty(&self) -> bool { self.owner.is_none() && self.scan.is_none() && self.pending.is_none() }
}

/// 🪟️ Stable buffer-view wrapper retaining original metadata and a paid mapped index.
#[derive(semio_framework_value::RetireOwned)]
pub struct BufferViewNode {
    original: RetainedOwnedProjection<GltfBufferView>,
    buffer: usize,
    primary: usize,
    extensions: Option<ViewExtensions>,
}
impl BufferViewNode {
    /// 📥️ Admits a source-bound view and the already validated extension-object owner.
    pub fn admit(source: RetainedCloneRef<'_, GltfBufferView>, primary: usize, extensions: &mut Option<ViewExtensions>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<Self>() - size_of::<RetainedOwnedProjection<GltfBufferView>>();
        let transfer = size_of::<Option<ViewExtensions>>();
        let projection = RetainedCloneRef::<GltfBufferView>::projection_demand::<GltfJson>();
        let projection_work = RetainedCloneRef::<GltfBufferView>::projection_work_demand(1)?;
        let work = retained_alias_work_demand(source)?.checked_add(1).and_then(|v| v.checked_add(projection_work)).ok_or_else(|| refusal("buffer view work overflow"))?;
        demand.copy_bytes = demand.copy_bytes.checked_add(state).and_then(|v| v.checked_add(transfer)).and_then(|v| v.checked_add(projection.copy_bytes)).ok_or_else(|| refusal("buffer view demand overflow"))?;
        demand.depth = demand.depth.max(projection.depth);
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let view = source.get();
        if primary == 0 { return Err(refusal("buffer view remap requires a promoted primary")); }
        let mut projection_bytes = 0;
        match (&view.extensions, extensions.as_ref()) {
            (Some(GltfJson::Object(_)), Some(owner)) => {
                if !effect.performed(projection_work)? { return Err(refusal("buffer view projection exceeded its work quote")); }
                let turn = source.project_paid(0, 1, projection_work, effect.grant(), |view| {
                    let result = view.extensions.as_ref().ok_or_else(|| refusal("buffer view extensions are absent"));
                    semio_framework_value::RetainedWorkOutcome { result, work: 1 }
                });
                if turn.work != u128::from(projection_work) { return Err(refusal("buffer view projection work changed")); }
                let (expected, projected) = turn.result?.ok_or_else(|| refusal("buffer view projection lost its paid grant"))?;
                projection_bytes = projected.copied_bytes;
                if !owner.original.matches_source(expected) || owner.primary != primary { return Err(refusal("buffer view extension source or permutation changed")); }
                let GltfJson::Object(fields) = expected.get() else { return Err(refusal("buffer view extension object changed")); };
                if owner.values.len() != owner.total || owner.total != fields.len() { return Err(refusal("buffer view extension owner is incomplete")); }
            }
            (Some(GltfJson::Object(_)), None) => return Err(refusal("mapped extensions are incomplete")),
            (None | Some(_), None) => {}
            _ => return Err(refusal("buffer view extension owner mismatched")),
        }
        let buffer = swapped(view.buffer, primary);
        let Some((original, mut progress)) = retained_alias(source, effect)? else { return Ok(None); };
        progress.copied_bytes = progress.copied_bytes.checked_add(state + transfer + projection_bytes).expect("preflighted view state");
        Ok(Some((Self { original, buffer, primary, extensions: extensions.take() }, progress)))
    }
    /// 🪪️ Confirms the view belongs to the exact original ordinal and permutation.
    pub fn matches_selection(&self, source: RetainedCloneRef<'_, GltfBufferView>, primary: usize) -> bool {
        self.primary == primary && self.original.matches_source(source)
    }
    fn fields(&self) -> Result<[Option<(&'static str, &dyn Tree)>; 8], ValueError> {
        let original = self.original.borrow()?;
        let view = original.get();
        let extension: Option<&dyn Tree> = match (&view.extensions, &self.extensions) {
            (None, None) => None,
            (Some(GltfJson::Object(_)), Some(value)) => Some(value),
            (Some(GltfJson::Object(_)), None) => return Err(refusal("mapped extensions are incomplete")),
            (Some(_), None) => Some(&view.extensions),
            _ => return Err(refusal("buffer view extension owner mismatched")),
        };
        Ok([
            Some(("buffer", &self.buffer)),
            (view.byte_offset != 0).then_some(("byteOffset", &view.byte_offset as &dyn Tree)),
            Some(("byteLength", &view.byte_length)),
            view.byte_stride.as_ref().map(|_| ("byteStride", &view.byte_stride as &dyn Tree)),
            view.target.as_ref().map(|_| ("target", &view.target as &dyn Tree)),
            view.name.as_ref().map(|_| ("name", &view.name as &dyn Tree)),
            extension.map(|value| ("extensions", value)),
            view.extras.as_ref().map(|_| ("extras", &view.extras as &dyn Tree)),
        ])
    }
}
impl Tree for BufferViewNode {
    fn canonical_tree_node(&self) -> Result<Node<'_>, ValueError> { Ok(Node::Object(self.fields()?.iter().flatten().count())) }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<Text<'_>, ValueError> { self.fields()?.into_iter().flatten().nth(ordinal).map(|(key, _)| key.into()).ok_or_else(|| refusal("buffer view key is absent")) }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn Tree, ValueError> { self.fields()?.into_iter().flatten().nth(ordinal).map(|(_, value)| value).ok_or_else(|| refusal("buffer view child is absent")) }
}

#[cfg(test)]
#[path = "🧪️tests/buffer-view.rs"]
mod tests;
