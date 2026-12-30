//! 🧵️ Binds a typed external resource URI to the selected archive directory and original index.
use super::{Files, SourcePackage, StableSource, invalid, perform, resource_index::probe, buffer_transfer::BufferTransfer, image_transfer::ImageTransfer};
use super::super::super::super::uri_key::{PackageUriKey, UriKeyResult};
use crate::standards::v2_0::subsets::any::{io::{data_uri, import::BufferSource}, schema::snapshot::GltfDocument};
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use std::mem::size_of;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum ResourceSlot { Buffer(usize), Image(usize) }

#[derive(Clone, Copy, PartialEq, Eq)]
struct ResourceBinding { document: usize, slot: ResourceSlot, uri: usize, length: usize, mime: Option<(usize, usize)> }

#[derive(Default)]
pub(super) struct ResourceLookup {
    key: Option<PackageUriKey>,
    binding: Option<ResourceBinding>,
    result: Option<Option<usize>>,
    pub(super) transfer: BufferTransfer,
    pub(super) image: ImageTransfer,
}

impl ResourceLookup {
    pub(super) fn empty(&self) -> bool { self.key.is_none() }

    pub(super) fn confirmed(&self, document: &GltfDocument, slot: ResourceSlot) -> Result<Option<usize>, ValueError> {
        let (binding, _) = resource_binding(document, slot)?;
        if self.binding != Some(binding) { return Err(invalid("package typed resource owner changed")); }
        self.result.ok_or_else(|| invalid("package resource lookup is not settled"))
    }
    fn begin(
        &mut self, binding: ResourceBinding, base: &[u8], uri: &str, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let copy_bytes = size_of::<Option<ResourceBinding>>();
        let (base_demand, work) = PackageUriKey::birth_demand();
        let demand = RetirementDemand { copy_bytes: base_demand.copy_bytes + copy_bytes, ..base_demand };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, work + 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(invalid("package resource binding exceeded Work")); }
        let Some((key, progress)) = PackageUriKey::new(base, uri, effect)? else { return Ok(None); };
        self.binding = Some(binding);
        self.key = Some(key);
        progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }).map(Some)
    }

    pub(super) fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if !self.transfer.empty() { return self.transfer.close_demands(); }
        if !self.image.empty() { return self.image.close_demands(); }
        let key = self.key.as_ref().ok_or_else(|| invalid("package resource key is absent"))?;
        if !key.terminal_is_empty() { return key.next_close_demand(); }
        Ok(RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() })
    }

    pub(super) fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if !self.transfer.empty() { return self.transfer.close(effect); }
        if !self.image.empty() { return self.image.close(effect); }
        let key = self.key.as_mut().ok_or_else(|| invalid("package resource key is absent"))?;
        if !key.is_closing() { return key.begin_close(effect); }
        if !key.terminal_is_empty() { return key.close(effect); }
        let copy_bytes = size_of::<Self>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(invalid("package resource lookup close exceeded Work")); }
        *self = Self::default();
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
    }
}

impl SourcePackage {
    /// 🔗️ Resolves the external address of the exact selected typed document resource.
    pub(in super::super) fn find_original_resource(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, slot: ResourceSlot,
        cx: &mut StepContext<'_>,
    ) -> Result<Option<Option<usize>>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(None); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(None); }
        let (binding, uri) = resource_binding(document, slot)?;
        let snapshot = self.retirement.original_mut().ok_or_else(|| invalid("snapshot source is absent"))?;
        let base = self.wire.directory.selected().ok_or_else(|| invalid("package root directory is not settled"))?;
        let lookup = &mut self.wire.resource_lookup;
        if lookup.empty() {
            if snapshot.lookup_started() { return Err(invalid("another resource lookup owns the archive index").into()); }
            perform(cx, |effect| lookup.begin(binding, base, uri, effect))?;
            return Ok(None);
        }
        if lookup.binding != Some(binding) { return Err(invalid("package typed resource owner changed").into()); }
        let key = lookup.key.as_mut().ok_or_else(|| invalid("package resource key is absent"))?;
        if key.next_demand(base, uri)?.is_some() {
            perform(cx, |effect| key.advance(base, uri, effect))?;
            return Ok(None);
        }
        if let Some(result) = lookup.result { return Ok(Some(result)); }
        match key.result().ok_or_else(|| invalid("package resource key is not settled"))? {
            UriKeyResult::Key(key) => { perform(cx, |effect| probe(snapshot, key, &mut lookup.result, effect))?; }
            UriKeyResult::Unresolved => { perform(cx, |effect| {
                let copy_bytes = size_of::<Option<Option<usize>>>();
                let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
                if !effect.performed(1)? { return Err(invalid("package unresolved resource exceeded Work")); }
                lookup.result = Some(None);
                Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() }))
            })?; }
            UriKeyResult::Unsafe => return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "the resource URI leaves the archive").into()),
        }
        Ok(lookup.result)
    }

    /// 📭️ Returns a confirmed resource lookup after its result has been consumed.
    pub(in super::super) fn finish_original_resource(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, slot: ResourceSlot,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        let lookup = &mut self.wire.resource_lookup;
        let handed_off = match slot {
            ResourceSlot::Buffer(_) => lookup.transfer.handed_off(),
            ResourceSlot::Image(_) => lookup.image.handed_off(),
        };
        if lookup.confirmed(document, slot)?.is_some() && !handed_off {
            return Err(invalid("the archived resource has not been consumed").into());
        }
        perform(cx, |effect| lookup.close(effect))?;
        Ok(lookup.empty())
    }

    /// ♻️ Returns the owned input and normalized key once its lookup probe has retired.
    pub(in super::super) fn close_resource_owner(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let lookup = &mut self.wire.resource_lookup;
        if lookup.empty() { return Ok(false); }
        if !cx.retirement_should_yield() { perform(cx, |effect| lookup.close(effect))?; }
        Ok(true)
    }
}

fn resource_binding(document: &GltfDocument, slot: ResourceSlot) -> Result<(ResourceBinding, &str), ValueError> {
    let (uri, mime) = match slot {
        ResourceSlot::Buffer(ordinal) => {
            let buffer = document.buffers.get(ordinal).ok_or_else(|| invalid("package buffer ordinal is absent"))?;
            let uri = match BufferSource::for_buffer(buffer, ordinal) {
                BufferSource::External(uri) => Some(uri),
                _ => None,
            };
            (uri, None)
        }
        ResourceSlot::Image(ordinal) => {
            let image = document.images.get(ordinal).ok_or_else(|| invalid("package image ordinal is absent"))?;
            let uri = image.uri.as_deref().filter(|uri| !data_uri::has_scheme(uri));
            (uri, image.mime_type.as_deref())
        }
    };
    let uri = uri.ok_or_else(|| invalid("package resource has no external URI"))?;
    let mime = mime.map(|mime| (mime.as_ptr() as usize, mime.len()));
    Ok((ResourceBinding { document: document as *const _ as usize, slot, uri: uri.as_ptr() as usize, length: uri.len(), mime }, uri))
}
