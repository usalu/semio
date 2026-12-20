//! 📚️ Bounded append of one exact framed child to an admitted archive roster.
use super::{member_envelope::SpatialMemberEnvelopePreparation, pages_copy::SpatialPagedVecPreparation};
use semio_framework_artifact_reference::ArtifactRef;
use semio_framework_job::{close_original_retained_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_kernel::{MemberGenesisEnvelopeSource, OwnerRef, os_spr::{DocumentArchiveArtifactRef, DocumentArchiveOwnerRef, DocumentArchivePack, OwnedDocumentMemberPackEntry}, os_store::owned_schema_decode::OwnedSchemaDecodePages};

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn archive_ref(value: ArtifactRef) -> DocumentArchiveArtifactRef { DocumentArchiveArtifactRef { artifact_id: value.artifact_id, artifact_kind: value.dialect.artifact_kind, standard: value.dialect.standard, subset: value.dialect.subset } }

/// 🧳️ Holds one exact pages-to-archive append while the containing owner retains all source fields.
pub struct SpatialMemberAppendPreparation {
    binding: OriginalSourceBinding,
    source: [(usize, usize); 13],
    pages: (usize, usize),
    archive: (usize, usize, usize, usize),
    copier: SpatialPagedVecPreparation,
    flat: Option<Vec<u8>>,
    done: bool,
}

impl SpatialMemberAppendPreparation {
    /// 🪫️ Reports whether the original copier and partial output have returned.
    pub fn terminal_is_empty(&self) -> bool { self.copier.terminal_is_empty() && self.flat.is_none() }
    /// 🌱️ Binds the proven envelope, its exact pages and one pre-reserved archive position.
    pub fn new<R: ByteReadSource + ?Sized>(proof: &SpatialMemberEnvelopePreparation, source: MemberGenesisEnvelopeSource<'_, R>, pages: &OwnedSchemaDecodePages, archive: &DocumentArchivePack, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        if !proof.matches_transferred(source, pages, cx) || !pages.is_sealed() || archive.members.len() >= archive.members.capacity() || u32::try_from(archive.members.len()).is_err() { return Err(invalid("spatial archive append requires the exact framed pages and a reserved member position").into()); }
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), source: source.seal(), pages: (pages.slot_address(), pages.byte_count()), archive: (std::ptr::from_ref(archive) as usize, archive.members.as_ptr() as usize, archive.members.len(), archive.members.capacity()), copier: SpatialPagedVecPreparation::new(pages, cx)?, flat: None, done: false })
    }

    /// ⏯️ Copies a bounded page prefix, transfers its backing, then moves the exact member identities into the reserved archive slot.
    pub fn advance<R: ByteReadSource + ?Sized>(&mut self, schema: &str, reference: &mut Option<ArtifactRef>, owner: &mut Option<OwnerRef>, pack: &R, pages: &OwnedSchemaDecodePages, archive: &mut DocumentArchivePack, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.done || self.pages != (pages.slot_address(), pages.byte_count()) || !pages.is_sealed() || self.archive != (std::ptr::from_ref(&*archive) as usize, archive.members.as_ptr() as usize, archive.members.len(), archive.members.capacity()) { return Err(invalid("spatial archive append changed its original source, pages or reserved position").into()); }
        let expected = reference.as_ref().ok_or_else(|| invalid("spatial archive lost its original member reference"))?;
        let parent = owner.as_ref().ok_or_else(|| invalid("spatial archive lost its original owner"))?;
        if (MemberGenesisEnvelopeSource { schema, expected, owner: parent, initial_pack: pack }).seal() != self.source { return Err(invalid("spatial archive changed its framed member identities").into()); }
        if !self.copier.advance(pages, &mut self.flat, cx)? { return Ok(false); }
        let bytes = std::mem::size_of::<OwnedDocumentMemberPackEntry>() + std::mem::size_of::<Option<ArtifactRef>>() + std::mem::size_of::<Option<OwnerRef>>() + std::mem::size_of::<Option<Vec<u8>>>() + 1;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
        let ordinal = u32::try_from(archive.members.len()).map_err(|_| invalid("spatial archive member ordinal overflow"))?;
        let expected = reference.take().expect("spatial archive reference checked");
        let parent = owner.take().expect("spatial archive owner checked");
        archive.members.push(OwnedDocumentMemberPackEntry { ordinal, reference: archive_ref(expected), owner: DocumentArchiveOwnerRef { parent: archive_ref(parent.parent), slot: parent.slot, child_id: parent.child_id }, envelope_pack: self.flat.take().expect("spatial archive bytes checked") });
        self.done = true; cx.consume_retained(progress)?; cx.consume_fuel(1);
        Ok(true)
    }

    /// ♻️ Returns a partial contiguous backing and any already-transferred Vec to the original caller.
    /// 📏️ Quotes the original copier or its untransferred backing.
    pub fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.copier.terminal_is_empty() { return Ok(self.copier.close_demands()); }
        Ok(self.flat.as_ref().map_or_else(Default::default, |flat| RetirementDemand { release_bytes: flat.capacity(), depth: 1, ..Default::default() }))
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) { return Err(invalid("spatial archive close changed its original source").into()); }
        if !self.copier.close_step(cx)? { return Ok(false); }
        if let Some(flat) = self.flat.as_ref() {
            let demand = RetirementDemand { release_bytes: flat.capacity(), depth: 1, ..Default::default() };
            close_original_retained_step(cx, demand, |_| { drop(self.flat.take()); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 } })?;
            return Ok(false);
        }
        Ok(true)
    }
}

impl Drop for SpatialMemberAppendPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.flat.is_none(), "spatial archive append requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
