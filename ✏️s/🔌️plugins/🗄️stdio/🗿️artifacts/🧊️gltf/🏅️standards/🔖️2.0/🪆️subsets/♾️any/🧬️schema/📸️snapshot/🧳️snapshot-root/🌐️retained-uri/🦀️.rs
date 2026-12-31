//! 🌐️ Paid original buffer lens for a retained glTF snapshot.

use super::GltfSnapshot;
use semio_framework_pack_json::{retained_alias, retained_alias_demand, retained_alias_work_demand};
use semio_framework_value::{
    OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand,
    ValueError, ValueRefusalKind,
    retained_clone::{retained_clone_grant_admits, RetainedCloneRef, RetainedOwnedProjection},
};
use std::mem::size_of;

#[path = "../../../../🚪️io/🧵️json-source/🌐️data-uri/🦀️.rs"]
mod input_uri;
pub use input_uri::UriStep;

/// 🌐️ A paid alias of one original resolved buffer and its bounded data-URI cursor.
pub struct BufferUriLens {
    bytes: RetainedOwnedProjection<[u8]>,
    position: usize,
    length: usize,
    byte_length: usize,
    closed: bool,
}

fn refusal(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

impl BufferUriLens {
    /// 📥️ Admits one existing buffer without cloning it; format policy chooses when it is embedded.
    pub fn admit(
        source: RetainedCloneRef<'_, GltfSnapshot>,
        index: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < size_of::<usize>() * 3 + size_of::<bool>()
            || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0
        {
            return Ok(None);
        }
        if !effect.performed(1)? { return Ok(None); }
        let bytes = source.try_project(index, |snapshot| -> Result<&[u8], ValueError> {
            snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?;
            let bytes = snapshot.buffers.get(index).ok_or_else(|| refusal("glTF resolved buffer is absent"))?;
            Ok(bytes.as_slice())
        })?;
        let byte_length = bytes.get().len();
        let length = input_uri::EmbeddedBufferUri::new(bytes.get())
            .ok_or_else(|| refusal("glTF buffer URI length overflow"))?.len();
        let alias = retained_alias_demand(bytes)?;
        let state = 3 * size_of::<usize>() + size_of::<bool>();
        let demand = RetirementDemand {
            copy_bytes: alias.copy_bytes.checked_add(state).ok_or_else(|| refusal("glTF URI lens demand overflow"))?,
            ..alias
        };
        let work = retained_alias_work_demand(bytes)?.checked_add(1).ok_or_else(|| refusal("glTF URI lens work overflow"))?;
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work {
            return Ok(None);
        }
        if !effect.performed(1)? { return Ok(None); }
        let Some((bytes, mut progress)) = retained_alias(bytes, effect)? else { return Ok(None) };
        progress.copied_bytes = progress.copied_bytes.checked_add(state).expect("preflighted URI lens state");
        Ok(Some((Self { bytes, position: 0, length, byte_length, closed: false }, progress)))
    }

    #[cfg(test)]
    fn source_ptr(&self) -> Result<*const u8, ValueError> { Ok(self.bytes.borrow()?.get().as_ptr()) }
    /// 🌳️ Reborrows the original octets for one canonical JSON text cursor.
    pub fn canonical_text(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, ValueError> {
        let source = self.bytes.borrow()?;
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonText::PrefixedOctets {
            prefix: input_uri::PREFIX_TEXT,
            source: semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(source.get()),
        })
    }

    pub fn source_len(&self) -> usize { self.byte_length }
    pub fn position(&self) -> usize { self.position }
    pub fn is_complete(&self) -> bool { !self.closed && self.position == self.length }
    pub fn terminal_is_empty(&self) -> bool { self.closed && self.alias_is_empty() }

    /// ⏱️ Emits a bounded URI portion while retaining the original buffer alias.
    pub fn advance(&mut self, output: &mut [u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<UriStep, ValueError> {
        let pending = || input_uri::UriStep { written: 0, progress: RetainedCloneProgress::default() };
        let grant = effect.grant();
        if self.closed || self.is_complete() || grant.maximum_items == 0 || grant.maximum_depth == 0
            || effect.remaining_work_units()? < 2
        {
            return Ok(pending());
        }
        let extra = size_of::<usize>();
        let limit = grant.maximum_copy_bytes.saturating_sub(2 * extra + 4).min(output.len());
        if limit == 0 || !effect.performed(1)? { return Ok(pending()); }
        let reference = self.bytes.borrow()?;
        let mut cursor = input_uri::EmbeddedBufferUri::resume(reference.get(), self.position)
            .ok_or_else(|| refusal("glTF URI lens position changed"))?;
        let mut step = cursor.advance(&mut output[..limit], effect)?;
        if step.written == 0 { return Ok(pending()); }
        self.position = cursor.position();
        step.progress.copied_bytes = step.progress.copied_bytes.checked_add(extra).expect("preflighted URI lens turn");
        Ok(step)
    }

    pub fn alias_is_empty(&self) -> bool { self.bytes.terminal_is_empty() }

    /// ♻️ Retires the original alias before releasing the lens state.
    pub fn close_alias(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        self.bytes.close_step(effect.grant().maximum_copy_bytes, effect)
    }

    /// 🏁️ Clears funded lens state after its alias has retired.
    pub fn finish_close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.alias_is_empty() { return Err(refusal("glTF URI lens alias is not retired")); }
        if self.closed { return Ok(Default::default()); }
        let demand = RetirementDemand { copy_bytes: 3 * size_of::<usize>() + size_of::<bool>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? {
            return Ok(Default::default());
        }
        self.position = 0;
        self.length = 0;
        self.byte_length = 0;
        self.closed = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 🌳️ A stable canonical child retaining one original resolved glTF buffer.
#[derive(semio_framework_value::RetireOwned)]
pub struct RetainedBufferUriNode {
    bytes: RetainedOwnedProjection<[u8]>,
}
impl RetainedBufferUriNode {
    /// 📥️ Selects and retains an original snapshot buffer under the caller's paid effect.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, index: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let bytes = source.try_project(index, |snapshot| -> Result<&[u8], ValueError> {
            snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?;
            Ok(snapshot.buffers.get(index).ok_or_else(|| refusal("glTF resolved buffer is absent"))?.as_slice())
        })?;
        input_uri::EmbeddedBufferUri::new(bytes.get()).ok_or_else(|| refusal("glTF buffer URI length overflow"))?;
        let demand = retained_alias_demand(bytes)?;
        let work = retained_alias_work_demand(bytes)?;
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work { return Ok(None); }
        let Some((bytes, progress)) = retained_alias(bytes, effect)? else { return Ok(None); };
        Ok(Some((Self { bytes }, progress)))
    }
}
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for RetainedBufferUriNode {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, ValueError> {
        let source = self.bytes.borrow()?;
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Text(semio_framework_pack_json::ArtifactCanonicalJsonText::PrefixedOctets {
            prefix: input_uri::PREFIX_TEXT,
            source: semio_framework_pack_json::ArtifactCanonicalOctetSource::Slice(source.get()),
        }))
    }
}

/// 📦️ A stable output buffer object tied to one immutable original snapshot.
#[derive(semio_framework_value::RetireOwned)]
pub struct RetainedBufferObject {
    uri: BufferObjectUri,
    byte_length: usize,
}

#[derive(semio_framework_value::RetireOwned)]
struct BufferObjectUri {
    source: RetainedOwnedProjection<GltfSnapshot>,
    index: usize,
    kind: u8,
}

impl RetainedBufferObject {
    /// 📥️ Binds a selected source index and its already-paid BIN or placeholder decision.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, index: usize, primary_bin: bool, placeholder: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || effect.remaining_work_units()? == 0 { return Ok(None); }
        if !effect.performed(1)? { return Ok(None); }
        let snapshot = source.get();
        let metadata = snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?;
        let bytes = snapshot.buffers.get(index).map(Vec::as_slice);
        let nonempty = bytes.is_some_and(|value| !value.is_empty());
        if primary_bin && (bytes.is_none() || (!nonempty && metadata.uri.is_some())) { return Err(refusal("glTF primary BIN selection is invalid")); }
        let byte_length = if nonempty || primary_bin { bytes.expect("resolved buffer").len() } else { metadata.byte_length };
        let kind = if !nonempty && metadata.uri.is_some() { 1 } else if bytes.is_some() && !primary_bin && !placeholder { 2 } else { 0 };
        if kind == 2 { input_uri::EmbeddedBufferUri::new(bytes.expect("embedded bytes")).ok_or_else(|| refusal("glTF buffer URI length overflow"))?; }
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<Self>() - size_of::<RetainedOwnedProjection<GltfSnapshot>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).ok_or_else(|| refusal("glTF buffer object demand overflow"))?;
        let work = retained_alias_work_demand(source)?;
        if !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work { return Ok(None); }
        let Some((source, mut progress)) = retained_alias(source, effect)? else { return Ok(None); };
        progress.copied_bytes = progress.copied_bytes.checked_add(state).expect("preflighted buffer object state");
        Ok(Some((Self { uri: BufferObjectUri { source, index, kind }, byte_length }, progress)))
    }
    fn fields(&self) -> Result<[Option<(&'static str, &dyn semio_framework_pack_json::ArtifactCanonicalJsonTree)>; 5], ValueError> {
        use semio_framework_pack_json::ArtifactCanonicalJsonTree as Tree;
        let snapshot = self.uri.source.borrow()?;
        let buffer = snapshot.get().document.buffers.get(self.uri.index).ok_or_else(|| refusal("glTF buffer metadata changed"))?;
        Ok([
            Some(("byteLength", &self.byte_length as &dyn Tree)),
            (self.uri.kind != 0).then_some(("uri", &self.uri as &dyn Tree)),
            buffer.name.as_ref().map(|_| ("name", &buffer.name as &dyn Tree)),
            buffer.extensions.as_ref().map(|_| ("extensions", &buffer.extensions as &dyn Tree)),
            buffer.extras.as_ref().map(|_| ("extras", &buffer.extras as &dyn Tree)),
        ])
    }
}

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for RetainedBufferObject {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(self.fields()?.iter().flatten().count()))
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, ValueError> {
        self.fields()?.into_iter().flatten().nth(ordinal).map(|(key, _)| key.into()).ok_or_else(|| refusal("glTF buffer key is absent"))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, ValueError> {
        self.fields()?.into_iter().flatten().nth(ordinal).map(|(_, value)| value).ok_or_else(|| refusal("glTF buffer child is absent"))
    }
}
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for BufferObjectUri {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, ValueError> {
        use semio_framework_pack_json::{ArtifactCanonicalJsonNode as Node, ArtifactCanonicalJsonText as Text, ArtifactCanonicalOctetSource};
        let snapshot = self.source.borrow()?;
        let snapshot = snapshot.get();
        match self.kind {
            1 => Ok(Node::Text(snapshot.document.buffers.get(self.index).and_then(|buffer| buffer.uri.as_deref()).ok_or_else(|| refusal("glTF original URI changed"))?.into())),
            2 => Ok(Node::Text(Text::PrefixedOctets { prefix: input_uri::PREFIX_TEXT, source: ArtifactCanonicalOctetSource::Slice(snapshot.buffers.get(self.index).ok_or_else(|| refusal("glTF embedded buffer changed"))?) })),
            _ => Err(refusal("glTF buffer URI is absent")),
        }
    }
}

/// 📚️ A paid ordered buffer list bound to one original snapshot and fixed permutation.
#[derive(semio_framework_value::RetireOwned)]
pub struct RetainedBufferList {
    source: (u64, usize, usize, usize),
    primary: Option<usize>,
    glb: bool,
    total: usize,
    items: semio_framework_value::PagedList<RetainedBufferObject, { usize::MAX }>,
    pending: Option<RetainedBufferObject>,
}
impl RetainedBufferList {
    /// 📥️ Binds the paid selector's primary permutation to one original snapshot.
    pub fn admit(source: RetainedCloneRef<'_, GltfSnapshot>, glb: bool, primary: Option<usize>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(None); }
        let snapshot = source.get();
        let total = snapshot.document.buffers.len();
        if let Some(index) = primary {
            if !glb || index == 0 || index >= total || snapshot.buffers.get(index).is_none_or(Vec::is_empty) { return Err(refusal("invalid glTF primary permutation")); }
        }
        Ok(Some((Self { source: source.reference_identity(), primary, glb, total, items: semio_framework_value::PagedList::empty(), pending: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
    /// 📍️ Identifies the original buffer selected for the next output row.
    pub fn next_source_index(&self) -> Option<usize> {
        let next = self.items.len();
        if next >= self.total { return None; }
        Some(match self.primary { Some(primary) if next == 0 => primary, Some(primary) if next == primary => 0, _ => next })
    }
    pub fn is_complete(&self) -> bool { self.items.len() == self.total && self.pending.is_none() }
    /// 🪪️ Confirms the completed list belongs to the exact snapshot and chosen output policy.
    pub fn matches_selection(&self, source: RetainedCloneRef<'_, GltfSnapshot>, glb: bool, primary: Option<usize>) -> bool {
        self.source == source.reference_identity() && self.glb == glb && self.primary == primary && self.is_complete()
    }
    /// ⏭️ Reserves one page, binds one original child, or places one child per paid turn.
    pub fn advance(&mut self, source: RetainedCloneRef<'_, GltfSnapshot>, selected_index: usize, placeholder: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        use semio_framework_value::{PagedListReservationFailure, PagedListReservationOutcome};
        if source.reference_identity() != self.source { return Err(refusal("glTF buffer list source changed")); }
        let Some(index) = self.next_source_index() else { return Ok(Default::default()); };
        if selected_index != index { return Err(refusal("glTF buffer list selection changed")); }
        if self.pending.is_some() {
            return Ok(self.items.push_reserved_effect(&mut self.pending, effect).result?.progress());
        }
        if !self.items.has_reserved_slot() {
            return match self.items.reserve_one_funded(effect).result {
                Ok(PagedListReservationOutcome::Denied) => Ok(Default::default()),
                Ok(PagedListReservationOutcome::Ready(progress)) => Ok(progress),
                Err(PagedListReservationFailure::Work(error)) => Err(error),
                Err(PagedListReservationFailure::Allocation { error, .. }) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
        }
        let extra = size_of::<Option<RetainedBufferObject>>();
        let mut demand = retained_alias_demand(source)?;
        let state = size_of::<RetainedBufferObject>() - size_of::<RetainedOwnedProjection<GltfSnapshot>>();
        demand.copy_bytes = demand.copy_bytes.checked_add(state).and_then(|v| v.checked_add(extra)).ok_or_else(|| refusal("glTF buffer list demand overflow"))?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < retained_alias_work_demand(source)?.saturating_add(2) { return Ok(Default::default()); }
        if !effect.performed(1)? { return Ok(Default::default()); }
        let snapshot = source.get();
        let metadata = snapshot.document.buffers.get(index).ok_or_else(|| refusal("glTF buffer metadata is absent"))?;
        let bytes = snapshot.buffers.get(index);
        let bin = self.glb && self.items.is_empty() && bytes.is_some() && (bytes.is_some_and(|value| !value.is_empty()) || metadata.uri.is_none());
        let Some((object, mut progress)) = RetainedBufferObject::admit(source, index, bin, placeholder, effect)? else { return Ok(Default::default()); };
        progress.copied_bytes = progress.copied_bytes.checked_add(extra).expect("preflighted pending buffer object");
        self.pending = Some(object);
        Ok(progress)
    }
}
impl semio_framework_pack_json::ArtifactCanonicalJsonTree for RetainedBufferList {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, ValueError> {
        if !self.is_complete() { return Err(refusal("glTF buffer list is incomplete")); }
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Array(self.total))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, ValueError> {
        if !self.is_complete() { return Err(refusal("glTF buffer list is incomplete")); }
        self.items.get(ordinal).map(|item| item as &dyn semio_framework_pack_json::ArtifactCanonicalJsonTree).ok_or_else(|| refusal("glTF buffer ordinal is absent"))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
