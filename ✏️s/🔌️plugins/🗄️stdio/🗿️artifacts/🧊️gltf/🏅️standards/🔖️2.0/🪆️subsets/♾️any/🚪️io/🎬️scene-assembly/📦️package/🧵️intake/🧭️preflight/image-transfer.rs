//! 🖼️ Delivers an encoded archived image from original pages into its controlled URI slot.
use super::{Files, ResourceSlot, SourcePackage, StableSource, invalid, perform, perform_with_grant};
use super::super::super::PackageSnapshotInput;
use super::super::super::super::range_read::image_uri::PackageImageUri;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfDocument;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[derive(Default)]
pub(super) struct ImageTransfer {
    encoder: Option<PackageImageUri>,
    limit: usize,
}

impl ImageTransfer {
    pub(super) fn empty(&self) -> bool { self.encoder.as_ref().is_none_or(PackageImageUri::terminal_is_empty) }

    pub(super) fn handed_off(&self) -> bool { self.encoder.as_ref().is_some_and(PackageImageUri::terminal_is_empty) }

    fn begin(
        &mut self, snapshot: &PackageSnapshotInput, member: usize, mime: Option<&str>, limit: usize,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (lookup, traversal) = snapshot.member_demand(member)?;
        let (birth, birth_work) = PackageImageUri::birth_demand();
        let metadata = std::mem::size_of::<usize>();
        let demand = RetirementDemand { copy_bytes: lookup.copy_bytes + birth.copy_bytes + metadata, ..lookup };
        if effect.grant().maximum_items < 3 || !effect.funds(demand, traversal + birth_work + 1)? { return Ok(None); }
        let Some((progress, body)) = snapshot.member(member, effect)? else { return Ok(None); };
        if !effect.performed(1).map_err(|error| error.with_retained_progress(progress))? {
            return Err(invalid("archived image extent exceeded Work").with_retained_progress(progress));
        }
        let Some((encoder, born)) = PackageImageUri::new(snapshot, member, body.len(), mime, limit, effect)
            .map_err(|error| {
                let receipt = progress.saturating_add(error.retained_progress());
                error.with_retained_progress(receipt)
            })?
        else { return Ok(Some(progress)); };
        self.encoder = Some(encoder);
        self.limit = limit;
        progress.checked_add(born)?.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() }).map(Some)
    }

    pub(super) fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        self.encoder.as_ref().ok_or_else(|| invalid("archived image encoder is absent"))?.next_close_demand()
    }

    pub(super) fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let encoder = self.encoder.as_mut().ok_or_else(|| invalid("archived image encoder is absent"))?;
        if encoder.is_closing() { encoder.close(effect) } else { encoder.begin_close(effect) }
    }
}

impl SourcePackage {
    /// 📥️ Encodes the confirmed original image under its resource capacity and moves the result.
    pub(in super::super) fn advance_original_image(
        &mut self, source: &StableSource<Files>, archive: usize, document: &GltfDocument, ordinal: usize,
        limit: usize, output: &mut ControlledRetirement<String>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(false); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(false); }
        let member = self.wire.resource_lookup.confirmed(document, ResourceSlot::Image(ordinal))?
            .ok_or_else(|| invalid("the resolved archive image is absent"))?;
        let mime = document.images[ordinal].mime_type.as_deref();
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let transfer = &mut self.wire.resource_lookup.image;
        let slot = output.original_slot_mut().ok_or_else(|| invalid("archived image receiver is closing"))?;
        if slot.is_some() { return Err(invalid("archived image receiver is occupied").into()); }
        if transfer.handed_off() { return Err(invalid("archived image was already transferred").into()); }
        let Some(encoder) = transfer.encoder.as_mut() else {
            perform(cx, |effect| transfer.begin(snapshot, member, mime, limit, effect))?;
            return Ok(false);
        };
        if limit != transfer.limit { return Err(invalid("archived image resource limit changed").into()); }
        if encoder.ready() {
            return perform(cx, |effect| encoder.handoff(slot, effect));
        }
        let mut grant = cx.retained_grant();
        grant.maximum_capacity_bytes = grant.maximum_capacity_bytes.min(limit);
        perform_with_grant(cx, grant, |effect| encoder.advance(snapshot, mime, effect))?;
        Ok(false)
    }
}
