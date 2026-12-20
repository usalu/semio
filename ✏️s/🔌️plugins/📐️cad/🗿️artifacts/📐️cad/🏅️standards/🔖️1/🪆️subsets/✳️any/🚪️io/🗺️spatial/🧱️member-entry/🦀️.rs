//! 🧱️ One paid, source-bound spatial member from typed snapshot to archive entry.
use super::{member_append::SpatialMemberAppendPreparation, member_envelope::SpatialMemberEnvelopePreparation, member_pack::SpatialMemberPackPreparation, owner::SpatialOwnerRefPreparation, reference::SpatialArtifactRefPreparation, SpatialModelspaceWire};
use semio_framework_artifact_reference::{ArtifactRef, Dialect, StandardId, SubsetId};
use semio_framework_job::{close_original_effect_step, close_original_retained_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::NativeAllocationIdentity, retirement::{controlled::ControlledRetirement, RetireOwned}};
use semio_os_kernel::{MemberGenesisEnvelopeSource, OwnerRef, os_spr::DocumentArchivePack, os_store::{owned_schema_decode::{OwnedSchemaDecodePage, OwnedSchemaDecodePages}, serialization::OriginalSnapshotPackOutput}};
use semio_s_artifact_cad_cad_model::snapshot::{cad_pane_from_model_definition_id, cad_pane_model_slot};

static MEMBER_SCHEMA: &str = "stdio.semio";
fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }
fn metadata(bytes: usize) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() } }
pub(super) fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
pub(super) fn retire_demands<T: RetireOwned>(value: &Option<T>, owner: &Option<ControlledRetirement<T>>, body: usize) -> Result<RetirementDemand, ValueError> {
    if let Some(owner) = owner { return if owner.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<ControlledRetirement<T>>>() )) } else { owner.next_demand(body) }; }
    Ok(if value.is_some() { fixed(std::mem::size_of::<Option<T>>() + std::mem::size_of::<Option<ControlledRetirement<T>>>()) } else { Default::default() })
}
pub(super) fn page_demands(value: &Option<OwnedSchemaDecodePages>) -> RetirementDemand {
    let Some(pages) = value.as_ref() else { return Default::default(); };
    if pages.close_page_bytes().is_some() { return fixed(std::mem::size_of::<OwnedSchemaDecodePage>()); }
    if !pages.terminal_is_empty() { return RetirementDemand { release_bytes: pages.allocation_byte_demand(), depth: 1, ..Default::default() }; }
    fixed(std::mem::size_of::<Option<OwnedSchemaDecodePages>>())
}
fn wire_seal(wire: &SpatialModelspaceWire) -> [usize; 5] { [std::ptr::from_ref(wire) as usize, wire.models.as_ptr() as usize, wire.models.len(), wire.breps.as_ptr() as usize, wire.breps.len()] }
fn parent_seal(parent: &ArtifactRef) -> [(usize, usize); 4] { [parent.artifact_id.as_str(), parent.dialect.artifact_kind.as_str(), parent.dialect.standard.as_str(), parent.dialect.subset.as_str()].map(|text| (text.as_ptr() as usize, text.len())) }
fn pay(cx: &mut StepContext<'_>, bytes: usize, closing: bool) -> Result<bool, OriginalTurnFailure> {
    let progress = metadata(bytes);
    if (if closing { cx.retirement_should_yield() } else { cx.should_yield() }) || cx.fuel_remaining() == 0 || cx.retained_grant().maximum_depth == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
    cx.consume_retained(progress)?; cx.consume_fuel(1); Ok(true)
}
fn member(wire: &SpatialModelspaceWire, ordinal: usize) -> Result<(&str, &'static str, &'static str), ValueError> {
    if let Some(model) = wire.models.get(ordinal) {
        let pane = cad_pane_from_model_definition_id(&model.id).ok_or_else(|| invalid("spatial member pane is not declared"))?;
        Ok((&model.child_id, "model", cad_pane_model_slot(pane)))
    } else {
        let index = ordinal.checked_sub(wire.models.len()).ok_or_else(|| invalid("spatial member ordinal underflow"))?;
        let brep = wire.breps.get(index).ok_or_else(|| invalid("spatial member ordinal is absent"))?;
        Ok((&brep.child_id, "brep", "breps"))
    }
}

/// 🧳️ Holds exactly one member and every partial encoder, identity, page and close owner.
pub struct SpatialMemberEntryPreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    wire: [usize; 5],
    parent: [(usize, usize); 4],
    ordinal: usize,
    maximum_pack_bytes: usize,
    address: Option<usize>,
    archive: Option<(usize, usize, usize)>,
    entry: Option<(usize, usize)>,
    pack: Option<SpatialMemberPackPreparation>,
    pack_output: Option<OriginalSnapshotPackOutput>,
    reference_stage: Option<SpatialArtifactRefPreparation>,
    reference: Option<ArtifactRef>,
    owner_stage: Option<SpatialOwnerRefPreparation>,
    owner: Option<OwnerRef>,
    envelope: Option<SpatialMemberEnvelopePreparation>,
    pages: Option<OwnedSchemaDecodePages>,
    append: Option<SpatialMemberAppendPreparation>,
    retiring_pack: Option<ControlledRetirement<OriginalSnapshotPackOutput>>,
    retiring_reference: Option<ControlledRetirement<ArtifactRef>>,
    retiring_owner: Option<ControlledRetirement<OwnerRef>>,
    appended: bool,
    closing: bool,
}

impl SpatialMemberEntryPreparation {
    /// 🌱️ Selects one exact wire member and parent without retaining sibling borrows.
    pub fn new(wire: &SpatialModelspaceWire, ordinal: usize, parent: &ArtifactRef, maximum_pack_bytes: usize, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        member(wire, ordinal)?;
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial member entry requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, wire: wire_seal(wire), parent: parent_seal(parent), ordinal, maximum_pack_bytes, address: None, archive: None, entry: None, pack: None, pack_output: None, reference_stage: None, reference: None, owner_stage: None, owner: None, envelope: None, pages: None, append: None, retiring_pack: None, retiring_reference: None, retiring_owner: None, appended: false, closing: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) || self.address.is_some_and(|address| address != std::ptr::from_ref(self) as usize) { return Err(invalid("spatial member entry changed its original source, decoder or owner address").into()); } Ok(())
    }

    /// ⏯️ Encodes and appends the selected member, closing all intermediate owners before success.
    pub fn advance(&mut self, wire: &SpatialModelspaceWire, parent: &ArtifactRef, archive: &mut DocumentArchivePack, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.wire != wire_seal(wire) || self.parent != parent_seal(parent) { return Err(invalid("spatial member entry changed its exact wire or parent").into()); }
        if self.archive.is_some_and(|identity| identity != (std::ptr::from_ref(&*archive) as usize, archive.members.as_ptr() as usize, archive.members.capacity())) { return Err(invalid("spatial member entry changed its original archive").into()); }
        if let Some(identity) = self.entry {
            let entry = archive.members.get(self.ordinal).ok_or_else(|| invalid("spatial appended member disappeared"))?;
            if identity != (entry.envelope_pack.as_ptr() as usize, entry.envelope_pack.len()) || archive.members.len() != self.ordinal + 1 { return Err(invalid("spatial appended member changed before cleanup").into()); }
        }
        if self.appended { return cx.with_original_retirement(|cx| self.close_step(cx)); }
        if self.closing { return Err(invalid("closing spatial member entry cannot resume").into()); }
        if self.address.is_none() {
            if archive.members.len() != self.ordinal || archive.members.len() >= archive.members.capacity() { return Err(invalid("spatial member needs its pre-reserved archive ordinal").into()); }
            if !pay(cx, std::mem::size_of::<Option<usize>>() + std::mem::size_of::<Option<(usize, usize, usize)>>(), false)? { return Ok(false); }
            self.address = Some(std::ptr::from_ref(self) as usize); self.archive = Some((std::ptr::from_ref(&*archive) as usize, archive.members.as_ptr() as usize, archive.members.capacity())); return Ok(false);
        }
        if self.append.is_some() && self.reference.is_none() && self.owner.is_none() && archive.members.len() == self.ordinal + 1 {
            if !pay(cx, 1 + std::mem::size_of::<Option<(usize, usize)>>(), false)? { return Ok(false); }
            let entry = &archive.members[self.ordinal]; self.entry = Some((entry.envelope_pack.as_ptr() as usize, entry.envelope_pack.len())); self.appended = true; return Ok(false);
        }
        if archive.members.len() != self.ordinal { return Err(invalid("spatial member archive ordinal changed").into()); }
        let (id, subset, slot) = member(wire, self.ordinal)?;
        if self.pack.is_none() && self.pack_output.is_none() {
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>(), false)? { return Ok(false); }
            self.pack = Some(if let Some(model) = wire.models.get(self.ordinal) { SpatialMemberPackPreparation::new(&model.semio_model, cx.generation().0, self.maximum_pack_bytes) } else { SpatialMemberPackPreparation::new(&wire.breps[self.ordinal - wire.models.len()].snapshot, cx.generation().0, self.maximum_pack_bytes) }); return Ok(false);
        }
        if self.pack_output.is_none() {
            let stage = self.pack.as_mut().expect("spatial member Pack stage admitted");
            if let Some(model) = wire.models.get(self.ordinal) { stage.advance(&model.semio_model, &mut self.pack_output, cx)?; } else { stage.advance(&wire.breps[self.ordinal - wire.models.len()].snapshot, &mut self.pack_output, cx)?; }
            return Ok(false);
        }
        if let Some(stage) = self.pack.as_mut() {
            if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>(), false)? { return Ok(false); } self.pack = None; return Ok(false);
        }
        if self.reference.is_none() {
            if self.reference_stage.is_none() {
                if !pay(cx, std::mem::size_of::<Option<SpatialArtifactRefPreparation>>(), false)? { return Ok(false); }
                let dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId(subset) };
                self.reference_stage = Some(SpatialArtifactRefPreparation::new(id, dialect, cx)?); return Ok(false);
            }
            self.reference_stage.as_mut().expect("spatial reference stage admitted").advance(id, &mut self.reference, cx)?; return Ok(false);
        }
        if let Some(stage) = self.reference_stage.as_mut() {
            if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialArtifactRefPreparation>>(), false)? { return Ok(false); } self.reference_stage = None; return Ok(false);
        }
        if self.owner.is_none() {
            if self.owner_stage.is_none() {
                if !pay(cx, std::mem::size_of::<Option<SpatialOwnerRefPreparation>>(), false)? { return Ok(false); }
                self.owner_stage = Some(SpatialOwnerRefPreparation::new(parent, slot, id, cx)?); return Ok(false);
            }
            self.owner_stage.as_mut().expect("spatial owner stage admitted").advance(parent, slot, id, &mut self.owner, cx)?; return Ok(false);
        }
        if let Some(stage) = self.owner_stage.as_mut() {
            if !cx.with_original_retirement(|cx| stage.close_step(cx))? { return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialOwnerRefPreparation>>(), false)? { return Ok(false); } self.owner_stage = None; return Ok(false);
        }
        let expected = self.reference.as_ref().expect("spatial member reference ready");
        let owner = self.owner.as_ref().expect("spatial member owner ready");
        let pack = self.pack_output.as_ref().expect("spatial member Pack ready");
        let source = MemberGenesisEnvelopeSource { schema: MEMBER_SCHEMA, expected, owner, initial_pack: pack.bytes() };
        if self.envelope.is_none() {
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberEnvelopePreparation>>(), false)? { return Ok(false); }
            self.envelope = Some(SpatialMemberEnvelopePreparation::new(source, cx)?); return Ok(false);
        }
        if self.pages.is_none() { self.envelope.as_mut().expect("spatial member envelope admitted").advance(source, &mut self.pages, cx)?; return Ok(false); }
        if self.append.is_none() {
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberAppendPreparation>>(), false)? { return Ok(false); }
            self.append = Some(SpatialMemberAppendPreparation::new(self.envelope.as_ref().expect("spatial envelope retained"), source, self.pages.as_ref().expect("spatial pages retained"), archive, cx)?); return Ok(false);
        }
        self.append.as_mut().expect("spatial append admitted").advance(MEMBER_SCHEMA, &mut self.reference, &mut self.owner, pack.bytes(), self.pages.as_ref().expect("spatial pages retained"), archive, cx)?; Ok(false)
    }

    /// 📏️ Quotes the selected child and any same-turn slot removal.
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Ok(fixed(1)); }
        if let Some(stage) = self.append.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialMemberAppendPreparation>>())) } else { stage.close_demands(body) }; }
        if let Some(stage) = self.envelope.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialMemberEnvelopePreparation>>())) } else { stage.close_demands(body) }; }
        if self.pages.is_some() { return Ok(page_demands(&self.pages)); }
        if let Some(stage) = self.pack.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialMemberPackPreparation>>())) } else { stage.close_demands(body) }; }
        if let Some(stage) = self.reference_stage.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialArtifactRefPreparation>>())) } else { stage.close_demands(body) }; }
        if let Some(stage) = self.owner_stage.as_ref() { return if stage.terminal_is_empty() { Ok(fixed(std::mem::size_of::<Option<SpatialOwnerRefPreparation>>())) } else { stage.close_demands(body) }; }
        if self.owner.is_some() || self.retiring_owner.is_some() { return retire_demands(&self.owner, &self.retiring_owner, body); }
        if self.reference.is_some() || self.retiring_reference.is_some() { return retire_demands(&self.reference, &self.retiring_reference, body); }
        retire_demands(&self.pack_output, &self.retiring_pack, body)
    }

    /// ♻️ Retires every partial child owner and its source-backed allocations before returning.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing { if !pay(cx, 1, true)? { return Ok(false); } self.closing = true; return Ok(false); }
        if let Some(stage) = self.append.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberAppendPreparation>>(), true)? { return Ok(false); } self.append = None; return Ok(false);
        }
        if let Some(stage) = self.envelope.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberEnvelopePreparation>>(), true)? { return Ok(false); } self.envelope = None; return Ok(false);
        }
        if !close_pages(&mut self.pages, cx)? { return Ok(false); }
        if let Some(stage) = self.pack.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialMemberPackPreparation>>(), true)? { return Ok(false); } self.pack = None; return Ok(false);
        }
        if let Some(stage) = self.reference_stage.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialArtifactRefPreparation>>(), true)? { return Ok(false); } self.reference_stage = None; return Ok(false);
        }
        if let Some(stage) = self.owner_stage.as_mut() {
            if !stage.terminal_is_empty() { stage.close_step(cx)?; return Ok(false); }
            if !pay(cx, std::mem::size_of::<Option<SpatialOwnerRefPreparation>>(), true)? { return Ok(false); } self.owner_stage = None; return Ok(false);
        }
        if !retire(&mut self.owner, &mut self.retiring_owner, cx)? { return Ok(false); }
        if !retire(&mut self.reference, &mut self.retiring_reference, cx)? { return Ok(false); }
        if !retire(&mut self.pack_output, &mut self.retiring_pack, cx)? { return Ok(false); }
        Ok(true)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.pack.is_none() && self.pack_output.is_none() && self.reference_stage.is_none() && self.reference.is_none() && self.owner_stage.is_none() && self.owner.is_none() && self.envelope.is_none() && self.pages.is_none() && self.append.is_none() && self.retiring_pack.is_none() && self.retiring_reference.is_none() && self.retiring_owner.is_none()
    }
}

pub(super) fn retire<T: RetireOwned>(value: &mut Option<T>, owner: &mut Option<ControlledRetirement<T>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if let Some(current) = owner.as_mut() {
        if !current.terminal_is_empty() { let demand = current.next_demand(cx.retained_grant().maximum_copy_bytes)?; close_original_effect_step(cx, demand, |effect| current.step(effect.grant().maximum_copy_bytes, effect))?; return Ok(false); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<ControlledRetirement<T>>>(), depth: 1, ..Default::default() };
        close_original_retained_step(cx, demand, |_| { *owner = None; RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
    }
    if value.is_some() {
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<T>>() + std::mem::size_of::<Option<ControlledRetirement<T>>>(), depth: 1, ..Default::default() };
        close_original_retained_step(cx, demand, |_| { *owner = Some(ControlledRetirement::retain(value.take().expect("spatial retirement source checked"))); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
    }
    Ok(true)
}

/// ♻️ Returns each inline page and then its exact backing under original retirement.
pub(super) fn close_pages(value: &mut Option<OwnedSchemaDecodePages>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let Some(pages) = value.as_mut() else { return Ok(true); };
    if pages.close_page_bytes().is_some() {
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<OwnedSchemaDecodePage>(), depth: 1, ..Default::default() };
        close_original_retained_step(cx, demand, |_| { drop(pages.close_take_page()); RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(metadata(demand.copy_bytes))), work: 1 } })?; return Ok(false);
    }
    if !pages.terminal_is_empty() {
        let demand = RetirementDemand { release_bytes: pages.allocation_byte_demand(), depth: 1, ..Default::default() };
        close_original_retained_step(cx, demand, |grant| { let result = pages.close_backing_step(grant); RetainedWorkOutcome { result, work: pages.last_backing_close_work() as u128 } })?; return Ok(false);
    }
    if !pay(cx, std::mem::size_of::<Option<OwnedSchemaDecodePages>>(), true)? { return Ok(false); } *value = None; Ok(false)
}

impl Drop for SpatialMemberEntryPreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "spatial member entry requires funded close"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
