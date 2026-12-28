//! 🧷️ A source-bound single-member archive operation.
use super::intake::{PackageCollection, PackageIntake, PackageIntakeError, PackageIntakeStage, PackageMemberBytes};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::paged::PagedBytes;

/// 🚨️ An archive step or original Work action refused the operation.
#[derive(Debug)]
pub enum VerifiedMemberError { Intake(PackageIntakeError), IntakeProgress { error: PackageIntakeError, progress: RetainedCloneProgress }, Work(ValueError), Collection(super::intake::PackageCollectionError), Inflate(semio_framework_deflate::RetainedInflateFundedError) }
impl From<ValueError> for VerifiedMemberError { fn from(value: ValueError) -> Self { Self::Work(value) } }
impl From<PackageIntakeError> for VerifiedMemberError { fn from(value: PackageIntakeError) -> Self { Self::Intake(value) } }

/// ♻️ Opaque partial custody is available only for controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct VerifiedCancellation { collection: PackageCollection, member: Option<PackageMemberBytes>, staged: Option<PagedBytes<{1 << 30}>> }

/// 🪪️ The only canonical paths admitted by this single-member prototype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonicalMember { Gltf, Glb }
impl CanonicalMember {
    fn name(self) -> &'static [u8] { match self { Self::Gltf => b"model.gltf", Self::Glb => b"model.glb" } }
}

enum ArchiveSource<'a> { Borrowed(&'a [u8]), Owned(Vec<u8>), Released }
impl ArchiveSource<'_> {
    fn bytes(&self) -> Result<&[u8], ValueError> { match self { Self::Borrowed(bytes) => Ok(bytes), Self::Owned(bytes) => Ok(bytes), Self::Released => Err(ValueError::invariant("archive source is retired")) } }
}

/// 🧷️ The archive borrow, decoder, staged member and collection share one private owner.
pub struct VerifiedArchiveMember<'a> {
    source: ArchiveSource<'a>, canonical: CanonicalMember, intake: PackageIntake, collection: PackageCollection,
    member: Option<PackageMemberBytes>, staged: Option<PagedBytes<{1 << 30}>>, path: [u8; 32], indexed: bool, reserved: bool, adopted: bool, committed: bool, cancelled: bool, retired: bool, issued: bool, buffer: [u8; 128], filled: usize, flushed: usize,
}
impl<'a> VerifiedArchiveMember<'a> {
    /// 📥️ Binds one immutable archive and a fresh private package operation.
    pub fn new(source: &'a [u8]) -> Result<Self, VerifiedMemberError> { Self::with_canonical(source, CanonicalMember::Gltf) }
    /// 📥️ Selects exactly one supported canonical archive member.
    pub fn with_canonical(source: &'a [u8], canonical: CanonicalMember) -> Result<Self, VerifiedMemberError> {
        Ok(Self { source: ArchiveSource::Borrowed(source), canonical, intake: PackageIntake::new(source.len(), 0, 0)?, collection: PackageCollection::default(), member: None, staged: None, path: [0; 32], indexed: false, reserved: false, adopted: false, committed: false, cancelled: false, retired: false, issued: false, buffer: [0; 128], filled: 0, flushed: 0 })
    }
    /// 📐️ Quotes construction of the actor and transfer of the original Vec header without copying its backing.
    pub fn owned_admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<VerifiedArchiveMember<'static>>() + std::mem::size_of::<Vec<u8>>() + std::mem::size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() }
    }
    /// ⛽️ Quotes the fixed cursor setup and zeroing of the bounded output frame.
    pub const fn owned_admission_work_demand() -> u64 { 129 }
    /// 📥️ Builds only inside the original construction scope; the admission owner must settle before exposing the actor.
    pub fn construct_owned(source: &mut Option<Vec<u8>>, scope: &mut semio_framework_value::native_decoding::construction::NativeConstructionScope<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<(VerifiedArchiveMember<'static>, RetainedCloneProgress)> {
        Self::construct_owned_for(source, CanonicalMember::Gltf, scope)
    }
    /// 📥️ Builds a source-owning actor for one explicit canonical member under the original scope.
    pub fn construct_owned_for(source: &mut Option<Vec<u8>>, canonical: CanonicalMember, scope: &mut semio_framework_value::native_decoding::construction::NativeConstructionScope<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<(VerifiedArchiveMember<'static>, RetainedCloneProgress)> {
        let mut work = 0;
        let result = (|| {
            scope.checkpoint()?; let demand = Self::owned_admission_demand(); let required = Self::owned_admission_work_demand();
            if scope.retained_grant().maximum_items == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(scope.retained_grant(), demand) || scope.remaining_work_units()? < required { return Err(ValueError::invariant("original archive construction grant is insufficient")); }
            let length = source.as_ref().ok_or_else(|| ValueError::invariant("original archive is absent"))?.len(); work = u128::from(required);
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
            let intake = PackageIntake::new(length, 0, 0).map_err(|_| ValueError::invariant("original archive intake could not start").with_retained_progress(progress))?;
            let bytes = source.take().ok_or_else(|| ValueError::invariant("original archive disappeared").with_retained_progress(progress))?;
            Ok((VerifiedArchiveMember { source: ArchiveSource::Owned(bytes), canonical, intake, collection: PackageCollection::default(), member: None, staged: None, path: [0; 32], indexed: false, reserved: false, adopted: false, committed: false, cancelled: false, retired: false, issued: false, buffer: [0; 128], filled: 0, flushed: 0 }, progress))
        })();
        semio_framework_value::RetainedWorkOutcome { result, work }
    }
    /// 📐️ Quotes transfer of the original Vec header to a controlled-retirement receiver.
    pub fn owned_source_handoff_demand() -> RetirementDemand { RetirementDemand { copy_bytes: 2 * std::mem::size_of::<ArchiveSource<'static>>() + std::mem::size_of::<Option<Vec<u8>>>(), depth: 1, ..Default::default() } }
    /// ♻️ Returns the unchanged original backing only after terminal snapshot or cancellation custody has settled.
    pub fn handoff_owned_source(&mut self, output: &mut Option<Vec<u8>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if !self.intake.terminal_is_empty() || !(self.issued || self.retired) || output.is_some() || !matches!(&self.source, ArchiveSource::Owned(_)) { return Err(ValueError::invariant("original archive source is not ready for retirement").into()); }
        let demand = Self::owned_source_handoff_demand(); if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("original archive handoff exceeded Work").into()); }
        let ArchiveSource::Owned(bytes) = std::mem::replace(&mut self.source, ArchiveSource::Released) else { unreachable!("owned source checked") };
        *output = Some(bytes); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    pub fn stage(&self) -> PackageIntakeStage { self.intake.stage() }
    /// 📐️ Quotes the next central-directory or path step.
    pub fn next_read_demand(&self) -> Option<(RetirementDemand, u64)> {
        match self.intake.stage() {
            PackageIntakeStage::Preflight | PackageIntakeStage::Directory => self.intake.next_directory_budget(0).map(|budget| (RetirementDemand { copy_bytes: budget.copy_bytes, depth: 1, ..Default::default() }, budget.work as u64)),
            PackageIntakeStage::Path => self.intake.next_path_budget(0).map(|budget| (RetirementDemand { copy_bytes: budget.copy_bytes, depth: 1, ..Default::default() }, budget.work as u64)),
            _ => None,
        }
    }
    /// ⏩️ Advances a bounded source-bound directory or canonical path read.
    pub fn read_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        let (demand, work) = self.next_read_demand().ok_or_else(|| ValueError::invariant("archive has no read step"))?;
        if effect.grant().maximum_items == 0 || !effect.funds(demand, work)? { return Ok(Default::default()); }
        match self.intake.stage() {
            PackageIntakeStage::Preflight | PackageIntakeStage::Directory => {
                let budget = self.intake.next_directory_budget(0).expect("read demand"); let (step, result) = self.intake.directory_step(self.source.bytes()?, budget, &mut || true);
                if !effect.performed(step.work as u64)? { return Err(ValueError::invariant("archive read exceeded Work").into()); }
                let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
                if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
            }
            PackageIntakeStage::Path => {
                let budget = self.intake.next_path_budget(0).expect("path demand"); let (step, result) = self.intake.path_step(self.source.bytes()?, &mut self.path, budget, &mut || true);
                if !effect.performed(step.work as u64)? { return Err(ValueError::invariant("archive path exceeded Work").into()); }
                let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
                if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); }
                if step.required_capacity.is_some() { return Err(ValueError::invariant("canonical test path exceeds its fixed frame").with_retained_progress(progress).into()); } Ok(progress)
            }
            _ => Err(ValueError::invariant("archive read stage changed").into()),
        }
    }
    /// 🔁️ Starts the candidate pass after full envelope admission.
    pub fn restart(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.intake.stage() != PackageIntakeStage::Restart { return Err(ValueError::invariant("archive restart is unavailable").into()); }
        let quote = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("archive restart is unavailable"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work as u64)? { return Ok(Default::default()); }
        if !effect.performed(quote.work as u64)? { return Err(ValueError::invariant("archive restart exceeded Work").into()); }
        let (step, result) = self.intake.restart(quote);
        let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
    }

    /// 🔑️ Starts the sole canonical candidate's owner-scoped index probe.
    pub fn begin_candidate(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        let name = self.canonical.name();
        if self.intake.stage() != PackageIntakeStage::AwaitAdmission || self.intake.path_len() != Some(name.len()) || &self.path[..name.len()] != name { return Err(ValueError::invariant("expected canonical test candidate").into()); }
        self.collection.begin_path(name, effect).map_err(VerifiedMemberError::Collection)
    }
    /// 🔎️ Advances the same candidate index probe under its original effect.
    pub fn advance_candidate(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || self.retired { return Err(ValueError::invariant("archive operation is cancelled").into()); }
        self.collection.advance_path(self.canonical.name(), effect).map_err(VerifiedMemberError::Collection)
    }
    pub fn candidate_done(&self) -> bool { self.collection.path_done() }
    /// ✅️ Retires the probe and refuses an existing path before local-header validation.
    pub fn finish_candidate(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || self.retired || self.indexed { return Err(ValueError::invariant("candidate already indexed or cancelled").into()); }
        let base = super::intake::PackageSnapshotInput::finish_probe_demand(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(1).ok_or_else(|| ValueError::invariant("candidate copy overflow"))?, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("candidate frame exceeded Work").into()); }
        let Some((mut progress, found)) = self.collection.finish_path(effect).map_err(VerifiedMemberError::Collection)? else { return Ok(None); };
        if found.is_some() { return Err(ValueError::invariant("duplicate canonical candidate").with_retained_progress(progress).into()); }
        self.indexed = true; progress.copied_items += 1; progress.copied_bytes += 1; Ok(Some(progress))
    }
    /// 🎟️ Reserves the exact member extent in this same private package.
    pub fn reserve_member(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || self.retired || !self.indexed || self.reserved { return Err(ValueError::invariant("candidate is not ready for reservation").into()); }
        let base = PackageCollection::member_transition_demand(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(1).ok_or_else(|| ValueError::invariant("reservation copy overflow"))?, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("reservation frame exceeded Work").into()); }
        let result = self.collection.begin_member(self.intake.member_raw_bytes(), effect).map_err(VerifiedMemberError::Collection)?;
        Ok(result.map(|mut progress| { self.reserved = true; progress.copied_items += 1; progress.copied_bytes += 1; progress }))
    }
    /// 🪪️ Admits the same indexed candidate before reading its local header.
    pub fn admit_candidate(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if !self.indexed || !self.reserved || self.intake.stage() != PackageIntakeStage::AwaitAdmission { return Err(ValueError::invariant("candidate is not admitted").into()); }
        let quote = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("candidate demand absent"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work as u64)? { return Ok(Default::default()); }
        if !effect.performed(quote.work as u64)? { return Err(ValueError::invariant("candidate admission exceeded Work").into()); }
        let (step, result) = self.intake.admit_path(super::intake::PackagePathAdmission::Unique, quote);
        let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
    }
    /// 🔎️ Checks one local-header turn against the original immutable archive.
    pub fn local_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        let quote = self.intake.next_local_budget(0).ok_or_else(|| ValueError::invariant("local header is unavailable"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work as u64)? { return Ok(Default::default()); }
        let (step, result) = self.intake.local_step(self.source.bytes()?, quote, &mut || true);
        if !effect.performed(step.work as u64)? { return Err(ValueError::invariant("local header exceeded Work").into()); }
        let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
    }
    /// 🏗️ Creates the private decoder after the local range and path are admitted.
    pub fn admit_decoder(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.intake.stage() != PackageIntakeStage::DecoderAdmission { return Err(ValueError::invariant("decoder admission unavailable").into()); }
        let quote = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("decoder demand absent"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work as u64)? { return Ok(Default::default()); }
        if !effect.performed(quote.work as u64)? { return Err(ValueError::invariant("decoder admission exceeded Work").into()); }
        let (step, result) = self.intake.admit_decoder(quote);
        let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
    }
    /// 📦️ Creates a provisional page owner for this decoder's declared output.
    pub fn prepare_output(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.intake.stage() != PackageIntakeStage::Decode || self.member.is_some() { return Err(ValueError::invariant("output preparation unavailable").into()); }
        let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<PackageMemberBytes>() + std::mem::size_of::<Option<PackageMemberBytes>>(), depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("output preparation exceeded Work").into()); }
        self.member = Some(PackageMemberBytes::new(self.intake.member_raw_bytes())?);
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 🎟️ Funds only this private decoder's deflate history using its original effect.
    pub fn reserve_history(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || self.retired || self.member.is_none() { return Err(ValueError::invariant("output is absent or cancelled").into()); }
        self.intake.reserve_history_funded(effect).result.map_err(VerifiedMemberError::Inflate)
    }
    /// 🚰️ Decodes a bounded turn into this owner's provisional buffer; CRC errors never advance to ready.
    pub fn decode(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.member.is_none() || self.filled != self.flushed { return Err(ValueError::invariant("provisional output is pending").into()); }
        let range = self.intake.data_range().ok_or_else(|| ValueError::invariant("decoder range absent"))?;
        let start = range.start.checked_add(self.intake.compressed_read().ok_or_else(|| ValueError::invariant("decoder offset absent"))?).ok_or_else(|| ValueError::invariant("decoder offset overflow"))?;
        let quote = self.intake.next_decode_budget(start < range.end, true, 0, 0).ok_or_else(|| ValueError::invariant("decoder needs funding or is terminal"))?;
        let extra = 2 * std::mem::size_of::<usize>(); let items = quote.actions.checked_add(1).ok_or_else(|| ValueError::invariant("decoder items overflow"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("decoder copy overflow"))?, depth: 1, ..Default::default() };
        let work = quote.work.checked_add(1).ok_or_else(|| ValueError::invariant("decoder work overflow"))?;
        let input = self.source.bytes()?.get(start..range.end).ok_or_else(|| ValueError::invariant("decoder source range changed"))?;
        if effect.grant().maximum_items < items || !effect.funds(demand, work)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::invariant("decoder frame exceeded Work").into()); }
        let (step, result) = self.intake.decode_step(input, true, &mut self.buffer, quote, &mut || true);
        self.filled = step.written; self.flushed = 0;
        let progress = RetainedCloneProgress { copied_items: step.actions + 1, copied_bytes: step.copy_bytes + extra, ..Default::default() };
        if !effect.performed(step.work)? { return Err(ValueError::invariant("decoder exceeded Work").with_retained_progress(progress).into()); }
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); } Ok(progress)
    }
    /// 🧱️ Funds provisional member page backing without consuming pending output.
    pub fn reserve_output(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || self.retired { return Err(ValueError::invariant("archive operation is cancelled").into()); }
        self.member.as_mut().ok_or_else(|| ValueError::invariant("output is absent"))?.reserve(effect).map_err(VerifiedMemberError::Work)
    }
    /// 🫗️ Copies one pending span into this owner's provisional pages.
    pub fn flush_output(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || self.retired { return Err(ValueError::invariant("archive operation is cancelled").into()); }
        if self.flushed == self.filled { return Ok(Default::default()); }
        let member = self.member.as_mut().ok_or_else(|| ValueError::invariant("output is absent"))?;
        let Some((count, base, work)) = member.next_span_demand(self.filled - self.flushed)? else { return Ok(Default::default()); };
        let extra = std::mem::size_of::<usize>(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("flush copy overflow"))?, ..base };
        if effect.grant().maximum_items < count + 1 || !effect.funds(demand, work.checked_add(1).ok_or_else(|| ValueError::invariant("flush work overflow"))?)? { return Ok(Default::default()); }
        if !effect.performed(1)? { return Err(ValueError::invariant("flush frame exceeded Work").into()); }
        let turn = member.append_span(&self.buffer[self.flushed..self.filled], effect)?;
        let Some((count, mut progress)) = turn.result.map_err(VerifiedMemberError::Work)? else { return Ok(Default::default()); };
        self.flushed += count; progress.copied_items += 1; progress.copied_bytes += extra; Ok(progress)
    }

    /// 📐️ Quotes the next decoder or cancellation close action.
    pub fn close_demand(&self) -> Option<(RetirementDemand, u64, usize)> {
        self.intake.next_close_demand().map(|quote| (RetirementDemand { copy_bytes: quote.copy_bytes, release_bytes: quote.release_bytes, depth: 1, ..Default::default() }, quote.work, quote.items))
    }
    /// 🧹️ Retires one decoder action; provisional bytes must be flushed before verified readiness.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if !self.cancelled && (!matches!(self.intake.stage(), PackageIntakeStage::CloseEntry | PackageIntakeStage::Closing) || self.filled != self.flushed) { return Err(ValueError::invariant("verified decoder closure is unavailable").into()); }
        let quote = self.intake.next_close_demand().ok_or_else(|| ValueError::invariant("archive close is unavailable"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, release_bytes: quote.release_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work)? { return Ok(Default::default()); }
        let step = self.intake.close_step(quote)?;
        let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, released_bytes: step.released_bytes, ..Default::default() };
        if !effect.performed(step.work).map_err(|error| error.with_retained_progress(progress))? { return Err(ValueError::invariant("archive close exceeded Work").with_retained_progress(progress).into()); }
        Ok(progress)
    }
    /// 🫴️ Moves only this source-bound, CRC-verified ready body into the private adoption slot.
    pub fn handoff_verified_body(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || self.adopted || self.staged.is_some() || self.intake.stage() != PackageIntakeStage::MemberReady || self.filled != self.flushed { return Err(ValueError::invariant("verified body is unavailable").into()); }
        let member = self.member.as_mut().ok_or_else(|| ValueError::invariant("verified body is absent"))?;
        if !member.is_complete() { return Err(ValueError::invariant("verified body extent is incomplete").into()); }
        member.handoff(&mut self.staged, effect).map_err(VerifiedMemberError::Work)
    }
    /// 🧱️ Funds an original collection slot for the already verified body.
    pub fn reserve_collection_slot(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || self.adopted || self.intake.stage() != PackageIntakeStage::MemberReady || self.staged.is_none() { return Err(ValueError::invariant("verified collection slot is unavailable").into()); }
        self.collection.reserve_member_slot(effect).map_err(VerifiedMemberError::Collection)
    }
    /// ✅️ Adopts the exact verified original body once into its indexed ordinal.
    pub fn adopt_verified(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || self.adopted || self.intake.stage() != PackageIntakeStage::MemberReady || self.staged.is_none() { return Err(ValueError::invariant("verified body adoption is unavailable").into()); }
        let base = self.collection.member_adoption_demand(&self.staged)?; let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(1).ok_or_else(|| ValueError::invariant("adoption copy overflow"))?, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, 3)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("adoption frame exceeded Work").into()); }
        let result = self.collection.adopt_verified_member(&mut self.staged, effect).map_err(VerifiedMemberError::Collection)?;
        Ok(result.map(|mut progress| { self.adopted = true; progress.copied_items += 1; progress.copied_bytes += 1; progress }))
    }
    /// ✅️ Commits the adopted member's package accounting once.
    pub fn commit_verified(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || !self.adopted || self.committed || self.intake.stage() != PackageIntakeStage::MemberReady { return Err(ValueError::invariant("verified member commit is unavailable").into()); }
        let base = PackageCollection::member_transition_demand(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(1).ok_or_else(|| ValueError::invariant("commit copy overflow"))?, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("commit frame exceeded Work").into()); }
        let result = self.collection.commit_member(effect).map_err(VerifiedMemberError::Collection)?;
        Ok(result.map(|mut progress| { self.committed = true; progress.copied_items += 1; progress.copied_bytes += 1; progress }))
    }
    /// ✅️ Acknowledges exactly one verified member after collection commit.
    pub fn acknowledge(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, VerifiedMemberError> {
        if self.cancelled || !self.committed || self.intake.stage() != PackageIntakeStage::MemberReady { return Err(ValueError::invariant("verified acknowledgement is unavailable").into()); }
        let quote = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("acknowledgement demand absent"))?;
        let demand = RetirementDemand { copy_bytes: quote.copy_bytes, depth: 1, ..Default::default() };
        if effect.grant().maximum_items < quote.items || !effect.funds(demand, quote.work as u64)? { return Ok(Default::default()); }
        if !effect.performed(quote.work as u64)? { return Err(ValueError::invariant("acknowledgement exceeded Work").into()); }
        let (step, result) = self.intake.acknowledge_member(quote); let progress = RetainedCloneProgress { copied_items: step.items, copied_bytes: step.copy_bytes, ..Default::default() };
        if let Err(error) = result { return Err(VerifiedMemberError::IntakeProgress { error, progress }); }
        if self.intake.stage() != PackageIntakeStage::Done { return Err(ValueError::invariant("single-member archive has another entry").with_retained_progress(progress).into()); } Ok(progress)
    }
    /// 🛑️ Starts paid cancellation or the final close after one committed member.
    pub fn begin_close(&mut self, cancel: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.retired || self.cancelled || self.issued || (!cancel && self.intake.stage() != PackageIntakeStage::Done) { return Err(ValueError::invariant("archive close cannot start").into()); }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<PackageIntakeStage>() + 1, depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("archive close start exceeded Work").into()); }
        self.cancelled = cancel; self.intake.begin_close(); Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📸️ Transfers the verified package once only after the intake is empty.
    pub fn handoff_snapshot(&mut self, output: &mut Option<super::intake::PackageSnapshotInput>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if self.cancelled || self.issued || !self.committed || !self.intake.terminal_is_empty() { return Err(ValueError::invariant("verified snapshot is unavailable").into()); }
        let base = PackageCollection::handoff_demand(); let demand = RetirementDemand { copy_bytes: base.copy_bytes.checked_add(1).ok_or_else(|| ValueError::invariant("snapshot copy overflow"))?, ..base };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, 2)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("snapshot frame exceeded Work").into()); }
        let result = self.collection.handoff(true, output, effect).map_err(VerifiedMemberError::Collection)?;
        Ok(result.map(|mut progress| { self.issued = true; progress.copied_items += 1; progress.copied_bytes += 1; progress }))
    }
    /// ♻️ Transfers private cancelled custody solely for controlled retirement after decoder closure.
    pub fn handoff_cancelled(&mut self, output: &mut Option<VerifiedCancellation>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, VerifiedMemberError> {
        if !self.cancelled || self.retired || !self.intake.terminal_is_empty() || output.is_some() { return Err(ValueError::invariant("cancelled custody is unavailable").into()); }
        let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<VerifiedCancellation>() + std::mem::size_of::<Option<VerifiedCancellation>>() + 1, depth: 1, ..Default::default() };
        if effect.grant().maximum_items == 0 || !effect.funds(demand, 1)? { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("cancelled custody exceeded Work").into()); }
        *output = Some(VerifiedCancellation { collection: std::mem::take(&mut self.collection), member: self.member.take(), staged: self.staged.take() }); self.retired = true;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

}


/// 🧮️ One next indivisible action and its minimum original effect grant.
#[derive(Clone, Copy, Debug)]
pub struct VerifiedMemberPlan { pub demand: RetirementDemand, pub items: usize, pub work: u64, action: VerifiedAction }
#[derive(Clone, Copy, Debug)]
enum VerifiedAction { Read, Restart, BeginPath, AdvancePath, FinishPath, ReserveMember, AdmitPath, Local, Decoder, Prepare, History, ReserveOutput, Flush, Decode, Close, Body, Slot, Adopt, Commit, Acknowledge, BeginClose, Cancel, Snapshot, Cancelled, Source }
/// 🚦️ Reports a refused grant, one paid turn, or completion of all custody transfers.
pub enum VerifiedMemberStep { Denied, Advanced(RetainedCloneProgress), Complete }
/// 🧺️ The host owns these vacant destinations across every turn.
pub struct VerifiedMemberReceivers<'a> { pub snapshot: &'a mut Option<super::intake::PackageSnapshotInput>, pub cancelled: &'a mut Option<VerifiedCancellation>, pub source: &'a mut Option<Vec<u8>> }
impl<'a> VerifiedArchiveMember<'a> {
    fn plan_action(action: VerifiedAction, demand: RetirementDemand, items: usize, work: u64) -> Option<VerifiedMemberPlan> { Some(VerifiedMemberPlan { action, demand, items, work }) }
    fn fixed(action: VerifiedAction, copy_bytes: usize, items: usize, work: u64) -> Option<VerifiedMemberPlan> { Self::plan_action(action, RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, items, work) }
    fn augmented(base: RetirementDemand, extra: usize) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand { copy_bytes: base.copy_bytes.checked_add(extra).ok_or_else(|| ValueError::invariant("driver copy overflow"))?, ..base }) }
    /// 📐️ Quotes one action without mutating state; retain a cancellation request until custody returns.
    pub fn plan(&self, cancel: bool) -> Result<Option<VerifiedMemberPlan>, VerifiedMemberError> {
        use VerifiedAction::*;
        if self.issued || self.retired { return Ok(if matches!(&self.source, ArchiveSource::Owned(_)) { Self::plan_action(Source, Self::owned_source_handoff_demand(), 1, 1) } else { None }); }
        if cancel && !self.cancelled { return Ok(Self::fixed(Cancel, std::mem::size_of::<PackageIntakeStage>() + 1, 1, 1)); }
        if self.cancelled {
            if self.intake.terminal_is_empty() { return Ok(Self::fixed(Cancelled, 2 * std::mem::size_of::<VerifiedCancellation>() + std::mem::size_of::<Option<VerifiedCancellation>>() + 1, 1, 1)); }
            let (demand, work, items) = self.close_demand().ok_or_else(|| ValueError::invariant("cancel close quote absent"))?;
            return Ok(Self::plan_action(Close, demand, items, work));
        }
        let planned = match self.intake.stage() {
            PackageIntakeStage::Preflight | PackageIntakeStage::Directory => { let q = self.intake.next_directory_budget(0).ok_or_else(|| ValueError::invariant("directory quote absent"))?; Self::fixed(Read, q.copy_bytes, q.items.max(1), q.work as u64) }
            PackageIntakeStage::Path => { let q = self.intake.next_path_budget(0).ok_or_else(|| ValueError::invariant("path quote absent"))?; Self::fixed(Read, q.copy_bytes, q.items.max(1), q.work as u64) }
            PackageIntakeStage::Restart | PackageIntakeStage::DecoderAdmission => { let q = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("transition quote absent"))?; Self::fixed(if self.intake.stage() == PackageIntakeStage::Restart { Restart } else { Decoder }, q.copy_bytes, q.items, q.work as u64) }
            PackageIntakeStage::AwaitAdmission if !self.indexed && !self.collection.path_started() => Self::plan_action(BeginPath, PackageCollection::begin_path_demand(), 1, 1),
            PackageIntakeStage::AwaitAdmission if !self.indexed && !self.candidate_done() => { let (demand, work) = self.collection.path_demand()?.ok_or_else(|| ValueError::invariant("candidate quote absent"))?; Self::plan_action(AdvancePath, demand, 1, work) }
            PackageIntakeStage::AwaitAdmission if !self.indexed => Self::plan_action(FinishPath, Self::augmented(super::intake::PackageSnapshotInput::finish_probe_demand(), 1)?, 2, 2),
            PackageIntakeStage::AwaitAdmission if !self.reserved => Self::plan_action(ReserveMember, Self::augmented(PackageCollection::member_transition_demand(), 1)?, 2, 2),
            PackageIntakeStage::AwaitAdmission => { let q = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("admission quote absent"))?; Self::fixed(AdmitPath, q.copy_bytes, q.items, q.work as u64) }
            PackageIntakeStage::Local => { let q = self.intake.next_local_budget(0).ok_or_else(|| ValueError::invariant("local quote absent"))?; Self::fixed(Local, q.copy_bytes, q.items, q.work as u64) }
            PackageIntakeStage::Decode if self.member.is_none() => Self::fixed(Prepare, 2 * std::mem::size_of::<PackageMemberBytes>() + std::mem::size_of::<Option<PackageMemberBytes>>(), 1, 1),
            PackageIntakeStage::Decode if self.intake.history_funding_demand().is_some() => { let (demand, work) = self.intake.history_funding_demand().unwrap(); Self::plan_action(History, demand, 1, work) }
            PackageIntakeStage::Decode | PackageIntakeStage::CloseEntry if self.filled != self.flushed => {
                let member = self.member.as_ref().ok_or_else(|| ValueError::invariant("pending member absent"))?;
                if member.bytes().reserved_byte_slots() == 0 { let (demand, work) = member.next_append_demand()?.ok_or_else(|| ValueError::invariant("member reservation quote absent"))?; Self::plan_action(ReserveOutput, demand, 1, work) }
                else { let (count, demand, work) = member.next_span_demand(self.filled - self.flushed)?.ok_or_else(|| ValueError::invariant("member span quote absent"))?; Self::plan_action(Flush, Self::augmented(demand, std::mem::size_of::<usize>())?, count + 1, work.checked_add(1).ok_or_else(|| ValueError::invariant("flush work overflow"))?) }
            }
            PackageIntakeStage::Decode => {
                let range = self.intake.data_range().ok_or_else(|| ValueError::invariant("decoder range absent"))?;
                let start = range.start.checked_add(self.intake.compressed_read().ok_or_else(|| ValueError::invariant("decoder offset absent"))?).ok_or_else(|| ValueError::invariant("decoder offset overflow"))?;
                let q = self.intake.next_decode_budget(start < range.end, true, 0, 0).ok_or_else(|| ValueError::invariant("decoder quote absent"))?;
                Self::fixed(Decode, q.copy_bytes.checked_add(2 * std::mem::size_of::<usize>()).ok_or_else(|| ValueError::invariant("decoder copy overflow"))?, q.actions.checked_add(1).ok_or_else(|| ValueError::invariant("decoder items overflow"))?, q.work.checked_add(1).ok_or_else(|| ValueError::invariant("decoder work overflow"))?)
            }
            PackageIntakeStage::CloseEntry | PackageIntakeStage::Closing => { let (demand, work, items) = self.close_demand().ok_or_else(|| ValueError::invariant("close quote absent"))?; Self::plan_action(Close, demand, items, work) }
            PackageIntakeStage::MemberReady if !self.adopted && self.staged.is_none() => Self::plan_action(Body, self.member.as_ref().and_then(PackageMemberBytes::handoff_demand).ok_or_else(|| ValueError::invariant("body quote absent"))?, 1, 1),
            PackageIntakeStage::MemberReady if !self.adopted => if let Some((demand, work)) = self.collection.member_slot_demand()? { Self::plan_action(Slot, demand, 1, work) } else { Self::plan_action(Adopt, Self::augmented(self.collection.member_adoption_demand(&self.staged)?, 1)?, 2, 3) },
            PackageIntakeStage::MemberReady if !self.committed => Self::plan_action(Commit, Self::augmented(PackageCollection::member_transition_demand(), 1)?, 2, 2),
            PackageIntakeStage::MemberReady => { let q = self.intake.next_transition_demand().ok_or_else(|| ValueError::invariant("acknowledgement quote absent"))?; Self::fixed(Acknowledge, q.copy_bytes, q.items, q.work as u64) }
            PackageIntakeStage::Done => Self::fixed(BeginClose, std::mem::size_of::<PackageIntakeStage>() + 1, 1, 1),
            PackageIntakeStage::Closed => Self::plan_action(Snapshot, Self::augmented(PackageCollection::handoff_demand(), 1)?, 2, 2),
            PackageIntakeStage::Fault => return Err(ValueError::invariant("faulted archive requires cancellation").into()),
        }; Ok(planned)
    }
    /// ⏩️ Rechecks and performs at most one quoted action with the original effect and caller-owned receivers.
    pub fn step(&mut self, cancel: bool, receivers: &mut VerifiedMemberReceivers<'_>, effect: &mut RetainedAllocationEffect<'_>) -> Result<VerifiedMemberStep, VerifiedMemberError> {
        use VerifiedAction::*;
        let Some(plan) = self.plan(cancel)? else { return Ok(VerifiedMemberStep::Complete); };
        if effect.grant().maximum_items < plan.items || !effect.funds(plan.demand, plan.work)? { return Ok(VerifiedMemberStep::Denied); }
        let progress = match plan.action {
            Read => self.read_step(effect)?, Restart => self.restart(effect)?, BeginPath => self.begin_candidate(effect)?.unwrap_or_default(), AdvancePath => self.advance_candidate(effect)?, FinishPath => self.finish_candidate(effect)?.unwrap_or_default(),
            ReserveMember => self.reserve_member(effect)?.unwrap_or_default(), AdmitPath => self.admit_candidate(effect)?, Local => self.local_step(effect)?, Decoder => self.admit_decoder(effect)?, Prepare => self.prepare_output(effect)?.unwrap_or_default(), History => self.reserve_history(effect)?, ReserveOutput => self.reserve_output(effect)?, Flush => self.flush_output(effect)?, Decode => self.decode(effect)?, Close => self.close_step(effect)?, Body => self.handoff_verified_body(effect)?.unwrap_or_default(), Slot => self.reserve_collection_slot(effect)?, Adopt => self.adopt_verified(effect)?.unwrap_or_default(), Commit => self.commit_verified(effect)?.unwrap_or_default(), Acknowledge => self.acknowledge(effect)?, BeginClose => self.begin_close(false, effect)?.unwrap_or_default(), Cancel => self.begin_close(true, effect)?.unwrap_or_default(), Snapshot => self.handoff_snapshot(receivers.snapshot, effect)?.unwrap_or_default(), Cancelled => self.handoff_cancelled(receivers.cancelled, effect)?.unwrap_or_default(), Source => self.handoff_owned_source(receivers.source, effect)?.unwrap_or_default(),
        }; Ok(VerifiedMemberStep::Advanced(progress))
    }
}

impl Drop for VerifiedArchiveMember<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || !matches!(&self.source, ArchiveSource::Owned(_)), "original archive dropped before controlled source retirement"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
