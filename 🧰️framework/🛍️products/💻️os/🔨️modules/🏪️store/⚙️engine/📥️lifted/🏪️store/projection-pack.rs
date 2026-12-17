//! 📦️ Paid admission and retirement of a Pack projection over an exact Store read.
use super::*;
use semio_os_store_text_io::{ArtifactStoreSnapshot, OriginalSnapshotPackExport, OriginalSnapshotPackOutput, OriginalSnapshotPackProjection, OriginalSnapshotPackView};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step, close_original_retained_step};
use semio_framework_value::{NativeEncodeControl, RetainedAllocationEffect, RetirementDemand, RetirementPollExit, RetainedWorkOutcome, ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 🪪️ Fixed-size Store-issued authority and its exact original registry lease.
pub struct ProjectionPackWitness<P> {
    read: SnapshotRead<P>,
    generation: u64,
    revision: [u8; 32],
}

impl<P> ProjectionPackWitness<P> {
    /// 🔢️ The issuing Store generation at the captured frontier.
    pub fn generation(&self) -> u64 { self.generation }

    /// 📡️ Checks the original registry authority without borrowing the live Store.
    pub fn is_current(&self) -> bool { self.read.commit_authority_matches(self.generation, self.revision) }

    /// 📏️ Quotes the fixed-size transfer of the original read to its return owner.
    pub fn read_transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<SnapshotRead<P>>>(), depth: 1, ..Default::default() }
    }

    /// 🫴️ Transfers the original read without dropping its registry lease.
    pub fn take_read(owner: &mut Option<Self>, output: &mut Option<SnapshotRead<P>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() { return Err(invalid()); }
        let demand = Self::read_transfer_demand();
        if owner.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        *output = owner.take().map(|witness| witness.read);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

/// 🎫️ Mounted authority retaining the exact Store witness behind one host-issued receipt.
pub struct ProjectionReceiptAuthority<P> {
    witness: Option<ProjectionPackWitness<P>>,
    session: [u8; 16],
    receipt: [u8; 32],
}

impl<P> ProjectionReceiptAuthority<P> {
    /// 📏️ Quotes the fixed-size authority and witness transfer.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() }
    }

    /// 📭️ Reports whether the mounted owner has returned its original witness.
    pub fn terminal_is_empty(&self) -> bool { self.witness.is_none() }

    /// ♻️ Returns the original read witness only on a funded owner turn.
    pub fn take_witness(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ProjectionPackWitness<P>, RetainedCloneProgress)>, ValueError> {
        if self.witness.is_none() { return Ok(None); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        Ok(self.witness.take().map(|witness| (witness, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

impl<P> Drop for ProjectionReceiptAuthority<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.witness.is_none(), "projection receipt authority requires funded witness return"); }
}

/// 🧷️ A job-paired authority retained while the original scheduler admits the job.
pub struct PreparedProjectionReceipt<P> { authority: Option<ProjectionReceiptAuthority<P>> }

impl<P> PreparedProjectionReceipt<P> {
    /// 📏️ Quotes the fixed-size transfer into or out of the preparation.
    pub fn transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<Option<ProjectionReceiptAuthority<P>>>(), depth: 1, ..Default::default() }
    }

    /// ↩️ Returns the authority after refused or cancelled job admission.
    pub fn take_authority(&mut self, output: &mut Option<ProjectionReceiptAuthority<P>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() { return Err(invalid()); }
        let demand = Self::transfer_demand();
        if self.authority.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        *output = self.authority.take();
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}

impl<P> Drop for PreparedProjectionReceipt<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.authority.is_none(), "prepared projection receipt requires funded installation or return"); }
}

/// 🗃️ One mounted receipt slot; its authority must be returned before the slot closes.
pub struct ProjectionReceiptRegistry<P> {
    entry: Option<(u64, ProjectionReceiptAuthority<P>)>,
}

impl<P> ProjectionReceiptRegistry<P> {
    /// 🪹️ Creates an empty inline registry without allocating backing storage.
    pub fn new() -> Self { Self { entry: None } }

    /// 📭️ Reports whether no mounted receipt remains owned.
    pub fn terminal_is_empty(&self) -> bool { self.entry.is_none() }

    /// 📏️ Quotes the fixed-size transfer into or out of this mounted slot.
    pub fn transfer_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<(u64, ProjectionReceiptAuthority<P>)>>(), depth: 1, ..Default::default() }
    }

    /// 🫴️ Transfers the retained authority to the caller for paid witness retirement.
    pub fn take(&mut self, output: &mut Option<ProjectionReceiptAuthority<P>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() { return Err(invalid()); }
        let demand = Self::transfer_demand();
        if self.entry.is_none() || !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        *output = self.entry.take().map(|(_, authority)| authority);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 🎫️ Transfers only the authority named by the original operation and trusted session receipt.
    pub fn take_exact(&mut self, operation: u64, session: &[u8; 16], receipt: &[u8; 32], output: &mut Option<ProjectionReceiptAuthority<P>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.entry.as_ref().is_some_and(|(id, authority)| *id == operation && &authority.session == session && &authority.receipt == receipt) { return Err(invalid()); }
        self.take(output, effect)
    }
}

impl<P> Default for ProjectionReceiptRegistry<P> { fn default() -> Self { Self::new() } }

impl<P> Drop for ProjectionReceiptRegistry<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.entry.is_none(), "mounted projection receipt must close before its registry"); }
}

/// 🧷️ Keeps the exact Store lease alive until its paid Pack projection has closed.
pub struct ProjectionPackCapture<P: 'static> {
    witness: Option<ProjectionPackWitness<P>>,
    projection: Option<Box<dyn OriginalSnapshotPackProjection<P>>>,
    closing: bool,
}

impl<P: ArtifactStoreSnapshot + 'static> ProjectionPackCapture<P> {
    /// 🎯️ The Store-issued local generation corresponding to the retained snapshot.
    pub fn generation(&self) -> u64 { self.witness.as_ref().expect("capture retains its witness").generation }

    /// 📡️ Checks whether the original registry still publishes this captured frontier.
    pub fn is_current(&self) -> bool { self.witness.as_ref().is_some_and(ProjectionPackWitness::is_current) }

    /// 📏️ Quotes the next preparation step for a projected Pack view.
    pub fn next_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if self.closing { return Err(invalid()); }
        match self.projection.as_ref() {
            Some(owner) if owner.view(self.witness.as_ref().expect("capture retains its witness").read.get())?.is_none() => Ok(Some(owner.next_demand(self.witness.as_ref().unwrap().read.get())?)),
            _ => Ok(None),
        }
    }

    /// ⏭️ Advances the original paid projection by one admitted turn.
    pub fn advance(&mut self, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.closing { return Err(invalid()); }
        let Some(owner) = self.projection.as_mut() else { return Ok(Default::default()); };
        let source = self.witness.as_ref().expect("capture retains its witness").read.get();
        if owner.view(source)?.is_some() { return Ok(Default::default()); }
        let demand = owner.next_demand(source)?;
        if !retained_clone_grant_admits(grant, demand) { return Ok(Default::default()); }
        let progress = owner.advance(source, grant, native)?;
        if !progress.fits(grant) { return Err(invalid().with_retained_progress(progress)); }
        Ok(progress)
    }

    /// 👁️ Borrows only the immutable snapshot captured by this witness.
    pub fn view(&self) -> Result<Option<OriginalSnapshotPackView<'_>>, ValueError> {
        if self.closing { return Err(invalid()); }
        let source = self.witness.as_ref().expect("capture retains its witness").read.get();
        match self.projection.as_ref() { Some(owner) => owner.view(source), None => Ok(source.native_pack_source()) }
    }

    /// 🛑️ Stops further production; cancellation and successful completion share the same close path.
    pub fn begin_close(&mut self) { self.closing = true; }

    /// 📐️ Quotes the next projection close or its boxed-owner release.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        let Some(owner) = self.projection.as_ref() else { return Ok(Default::default()); };
        if !owner.terminal_is_empty() { return owner.close_demand(); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Box<dyn OriginalSnapshotPackProjection<P>>>>(), release_bytes: std::mem::size_of_val(owner.as_ref()), depth: 1, ..Default::default() })
    }

    /// ⏱️ Quotes the original projection work required by the next close turn.
    pub fn close_work(&self) -> Result<u64, ValueError> {
        match self.projection.as_ref() { Some(owner) if !owner.terminal_is_empty() => owner.close_work(), Some(_) => Ok(1), None => Ok(0) }
    }

    /// ♻️ Closes one funded projection turn before the witness may leave this owner.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.closing { return Err(invalid()); }
        let demand = self.close_demand()?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        let Some(owner) = self.projection.as_mut() else { return Ok(Default::default()); };
        if !owner.terminal_is_empty() {
            let progress = owner.close(effect)?;
            if !progress.fits(effect.grant()) { return Err(invalid().with_retained_progress(progress)); }
            return Ok(progress);
        }
        if !effect.performed(1)? { return Ok(Default::default()); }
        self.projection = None;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })
    }

    /// 🫴️ Returns the exact read to its caller only after the projection has fully closed.
    pub fn take_witness(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(ProjectionPackWitness<P>, RetainedCloneProgress)>, ValueError> {
        if !self.closing || self.projection.is_some() { return Err(invalid()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        Ok(self.witness.take().map(|witness| (witness, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

impl<P: 'static> Drop for ProjectionPackCapture<P> {
    fn drop(&mut self) { assert!(std::thread::panicking() || (self.witness.is_none() && self.projection.is_none()), "projection Pack capture requires funded closure and witness return"); }
}

fn invalid() -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, "projection Pack capture lost its exact source or closure authority") }
fn progress_delta(before: RetainedCloneProgress, after: RetainedCloneProgress) -> Result<RetainedCloneProgress, ValueError> {
    Ok(RetainedCloneProgress {
        copied_items: after.copied_items.checked_sub(before.copied_items).ok_or_else(invalid)?,
        copied_bytes: after.copied_bytes.checked_sub(before.copied_bytes).ok_or_else(invalid)?,
        retained_capacity_bytes: after.retained_capacity_bytes.checked_sub(before.retained_capacity_bytes).ok_or_else(invalid)?,
        released_bytes: after.released_bytes.checked_sub(before.released_bytes).ok_or_else(invalid)?,
    })
}

/// 🧵️ Retains one bounded Pack encoder and its exact Store capture until transfer or cancellation closes it.
pub struct ProjectionPackJob<P: 'static> {
    capture: ProjectionPackCapture<P>,
    receipt: [u8; 32],
    writer: Option<Box<OriginalSnapshotPackExport>>,
    maximum_bytes: usize,
    transferred: bool,
    closing: bool,
}

impl<P: ArtifactStoreSnapshot + 'static> ProjectionPackJob<P> {
    /// 🌱️ Starts an owner job with its host-issued session receipt and original capture.
    pub fn new(capture: ProjectionPackCapture<P>, receipt: [u8; 32], maximum_bytes: usize) -> Self {
        Self { capture, receipt, writer: None, maximum_bytes, transferred: false, closing: false }
    }

    /// 🛂️ Rechecks this job's retained Store authority before publishing transferred bytes.
    pub fn is_current<Mutation>(&self, store: &ArtifactStore<P, Mutation>) -> bool
    where P: semio_os_spr::StoreState, Mutation: semio_os_spr::StoreMutationFor<P> {
        store.projection_pack_capture_is_current(&self.capture)
    }

    /// 🎟️ Validates the exact retained receipt and Store witness before publication.
    pub fn accepts_receipt<Mutation>(&self, store: &ArtifactStore<P, Mutation>, receipt: &[u8; 32]) -> bool
    where P: semio_os_spr::StoreState, Mutation: semio_os_spr::StoreMutationFor<P> {
        self.transferred && !self.closing && &self.receipt == receipt && self.is_current(store)
    }

    /// 📡️ Checks the original retained lease while the scheduler owns the job.
    pub fn retained_is_current(&self) -> bool { !self.closing && self.capture.is_current() }

    /// 📏️ Quotes the next native projection turn, or reports that its Pack view is ready.
    pub fn projection_demand(&self) -> Result<Option<RetirementDemand>, ValueError> {
        if self.closing || self.transferred { return Err(invalid()); }
        self.capture.next_demand()
    }

    /// ⏭️ Advances the projection through the caller's original native-encoder loan.
    pub fn advance_projection<Mutation>(&mut self, store: &ArtifactStore<P, Mutation>, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<RetainedCloneProgress, ValueError>
    where P: semio_os_spr::StoreState, Mutation: semio_os_spr::StoreMutationFor<P> {
        if self.closing || self.transferred || !store.projection_pack_capture_is_current(&self.capture) { return Err(invalid()); }
        self.capture.advance(grant, native)
    }

    /// 🧵️ Advances under a retained job's own Source without borrowing the mounted Store.
    pub fn advance_projection_retained(&mut self, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.closing || self.transferred || !self.capture.is_current() { return Err(invalid()); }
        self.capture.advance(grant, native)
    }

    /// ✍️ Advances the bounded Pack writer, transferring pages only while the Store is current.
    pub fn advance_writer<Mutation>(&mut self, store: &ArtifactStore<P, Mutation>, cx: &mut StepContext<'_>, output: &mut Option<OriginalSnapshotPackOutput>) -> Result<bool, OriginalTurnFailure>
    where P: semio_os_spr::StoreState, Mutation: semio_os_spr::StoreMutationFor<P> {
        if !store.projection_pack_capture_is_current(&self.capture) { return Err(invalid().into()); }
        self.advance_writer_retained(cx, output)
    }

    /// ✍️ Advances the writer under its original retained Source and registry authority.
    pub fn advance_writer_retained(&mut self, cx: &mut StepContext<'_>, output: &mut Option<OriginalSnapshotPackOutput>) -> Result<bool, OriginalTurnFailure> {
        if self.closing || self.transferred || output.is_some() || !self.capture.is_current() { return Err(invalid().into()); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false); }
        if self.capture.next_demand()?.is_some() { return Ok(false); }
        let view = self.capture.view()?.ok_or_else(invalid)?;
        if self.writer.is_none() {
            OriginalSnapshotPackExport::admit(view, self.capture.generation(), self.maximum_bytes, cx, &mut self.writer)?;
            return Ok(false);
        }
        let writer = self.writer.as_mut().expect("admitted Pack writer remains owned");
        if !writer.ready() {
            writer.advance(view, self.capture.generation(), cx)?;
            return Ok(false);
        }
        if writer.take(cx, output)? { self.transferred = true; }
        Ok(self.transferred)
    }

    /// 🛑️ Begins the same bounded close after cancellation, failure or successful transfer.
    pub fn begin_close(&mut self) { self.closing = true; self.capture.begin_close(); }

    /// 📭️ Reports that the writer, projection and original read have all left this job.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.writer.is_none() && self.capture.projection.is_none() && self.capture.witness.is_none() }

    /// 📏️ Quotes the next retained writer, projection or witness return turn.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(writer) = self.writer.as_ref() {
            return if writer.terminal_is_empty() { Ok(OriginalSnapshotPackExport::boxed_release_demands()) } else { writer.close_demands() };
        }
        if self.capture.projection.is_some() { return self.capture.close_demand(); }
        if self.capture.witness.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() }); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Self>>(), depth: 1, ..Default::default() })
    }

    /// ♻️ Closes one writer or projection step and returns the original witness under the caller’s retirement context.
    pub fn close(&mut self, cx: &mut StepContext<'_>, witness: &mut Option<ProjectionPackWitness<P>>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Err(invalid().into()); }
        if witness.is_some() {
            return if self.writer.is_none() && self.capture.witness.is_none() { Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) } else { Err(invalid().into()) };
        }
        if let Some(writer) = self.writer.as_mut() {
            if !writer.terminal_is_empty() {
                let before = cx.retained_progress();
                writer.close(cx)?;
                let after = cx.retained_progress();
                return Ok(InteractiveJobCloseStep::Pending { progress: progress_delta(before, after)? });
            }
            let demand = OriginalSnapshotPackExport::boxed_release_demands();
            let step = close_original_retained_step(cx, demand, |_| {
                self.writer = None;
                RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })), work: 1 }
            })?;
            return Ok(match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step });
        }
        if self.capture.projection.is_some() {
            let demand = self.capture.close_demand()?;
            let work = self.capture.close_work()?;
            if cx.fuel_remaining() < work && !cx.fuel_turn_untouched() { return Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }); }
            return close_original_effect_step(cx, demand, |effect| {
                let result = self.capture.close(effect).map(RetainedCloneStep::Progress).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            });
        }
        if self.capture.witness.is_none() { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() };
        close_original_effect_step(cx, demand, |effect| {
            let result = self.capture.take_witness(effect).map(|taken| match taken {
                Some((value, progress)) => { *witness = Some(value); RetainedCloneStep::Progress(progress) }
                None => RetainedCloneStep::Progress(Default::default()),
            }).map_err(Into::into);
            RetirementPollExit::settle(effect, result)
        })
    }
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where P: semio_os_spr::StoreState + ArtifactStoreSnapshot + 'static, Mutation: semio_os_spr::StoreMutationFor<P> {
    /// 📏️ Quotes the fixed-size read and witness transfer before either is issued.
    pub fn projection_pack_witness_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: SnapshotRead::<P>::capture_copy_byte_demand() + size_of::<ProjectionPackWitness<P>>(), depth: 1, ..Default::default() }
    }

    /// 🪪️ Issues an immutable read with the Store-maintained fixed-width authority under the original grant.
    pub fn projection_pack_witness(&self, grant: RetainedCloneGrant) -> Result<Option<(ProjectionPackWitness<P>, RetainedCloneProgress)>, ValueError> {
        let demand = Self::projection_pack_witness_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok(None); }
        let read = self.snapshot_read_original()?;
        let generation = self.generation();
        let revision = self.content_revision_now();
        if !read.commit_authority_matches(generation, revision) { return Err(invalid()); }
        Ok(Some((ProjectionPackWitness { read, generation, revision }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🛂️ Checks the original lease and current Store authority without traversing history.
    pub fn projection_pack_witness_is_current(&self, witness: &ProjectionPackWitness<P>) -> bool {
        let generation = self.generation();
        let revision = self.content_revision_now();
        self.owners.snapshot_read_leases.owns_read(&witness.read)
            && witness.generation == generation && witness.revision == revision
            && witness.read.commit_authority_matches(generation, revision)
            && std::ptr::eq(witness.read.get(), self.live.snapshot_owner_ref(&self.wire).as_ref())
    }

    /// 🧬️ Proves that two independently issued leases belong to this same current Store frontier.
    pub fn projection_pack_witnesses_match(&self, left: &ProjectionPackWitness<P>, right: &ProjectionPackWitness<P>) -> bool {
        self.projection_pack_witness_is_current(left) && self.projection_pack_witness_is_current(right)
            && left.generation == right.generation && left.revision == right.revision
    }

    /// 🎫️ Retains a current witness matching the job read under a trusted host session and receipt.
    pub fn admit_projection_receipt_authority(&self, witness: &mut Option<ProjectionPackWitness<P>>, job_witness: &ProjectionPackWitness<P>, session: [u8; 16], receipt: [u8; 32], grant: RetainedCloneGrant) -> Result<Option<(ProjectionReceiptAuthority<P>, RetainedCloneProgress)>, ValueError> {
        let captured = witness.as_ref().ok_or_else(invalid)?;
        if receipt[..16] != session || !self.projection_pack_witnesses_match(captured, job_witness) { return Err(invalid()); }
        let demand = ProjectionReceiptAuthority::<P>::admission_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok(None); }
        Ok(Some((ProjectionReceiptAuthority { witness: witness.take(), session, receipt }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🎫️ Pairs the mounted witness with the exact still-owned job before scheduler admission.
    pub fn admit_projection_receipt_for_job(&self, witness: &mut Option<ProjectionPackWitness<P>>, job: &ProjectionPackJob<P>, session: [u8; 16], receipt: [u8; 32], grant: RetainedCloneGrant) -> Result<Option<(ProjectionReceiptAuthority<P>, RetainedCloneProgress)>, ValueError> {
        if job.closing || job.receipt != receipt { return Err(invalid()); }
        let captured = job.capture.witness.as_ref().ok_or_else(invalid)?;
        self.admit_projection_receipt_authority(witness, captured, session, receipt, grant)
    }

    /// 🛂️ Checks receipt, session and retained witness together against this exact current Store.
    pub fn projection_receipt_is_current(&self, authority: &ProjectionReceiptAuthority<P>, session: &[u8; 16], receipt: &[u8; 32]) -> bool {
        &authority.session == session && &authority.receipt == receipt
            && authority.witness.as_ref().is_some_and(|witness| self.projection_pack_witness_is_current(witness))
    }

    /// 🧷️ Pairs the exact authority while the caller still owns the job before scheduler admission.
    pub fn prepare_projection_receipt(&self, authority: &mut Option<ProjectionReceiptAuthority<P>>, job: &ProjectionPackJob<P>, session: &[u8; 16], receipt: &[u8; 32], grant: RetainedCloneGrant) -> Result<Option<(PreparedProjectionReceipt<P>, RetainedCloneProgress)>, ValueError> {
        let owner = authority.as_ref().ok_or_else(invalid)?;
        let mounted = owner.witness.as_ref().ok_or_else(invalid)?;
        let captured = job.capture.witness.as_ref().ok_or_else(invalid)?;
        if job.closing || &job.receipt != receipt || !self.projection_receipt_is_current(owner, session, receipt) || !self.projection_pack_witnesses_match(mounted, captured) { return Err(invalid()); }
        let demand = PreparedProjectionReceipt::<P>::transfer_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok(None); }
        Ok(Some((PreparedProjectionReceipt { authority: authority.take() }, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🧬️ Rechecks the prepared authority against the exact job before handing either to the scheduler.
    pub fn prepared_projection_receipt_matches_job(&self, prepared: &PreparedProjectionReceipt<P>, job: &ProjectionPackJob<P>, session: &[u8; 16], receipt: &[u8; 32]) -> bool {
        let Some(owner) = prepared.authority.as_ref() else { return false };
        let (Some(mounted), Some(captured)) = (owner.witness.as_ref(), job.capture.witness.as_ref()) else { return false };
        !job.closing && &job.receipt == receipt && self.projection_receipt_is_current(owner, session, receipt) && self.projection_pack_witnesses_match(mounted, captured)
    }

    /// 🎟️ Installs the prepared authority after the scheduler accepted its corresponding job.
    pub fn install_started_projection_receipt(&self, registry: &mut ProjectionReceiptRegistry<P>, operation: u64, prepared: &mut PreparedProjectionReceipt<P>, session: &[u8; 16], receipt: &[u8; 32], grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let owner = prepared.authority.as_ref().ok_or_else(invalid)?;
        if registry.entry.is_some() || !self.projection_receipt_is_current(owner, session, receipt) { return Err(invalid()); }
        let demand = ProjectionReceiptRegistry::<P>::transfer_demand();
        if !retained_clone_grant_admits(grant, demand) { return Ok(None); }
        registry.entry = Some((operation, prepared.authority.take().expect("validated receipt authority remains present")));
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🛂️ Checks the mounted operation, exact session receipt and retained Store witness together.
    pub fn mounted_projection_receipt_is_current(&self, registry: &ProjectionReceiptRegistry<P>, operation: u64, session: &[u8; 16], receipt: &[u8; 32]) -> bool {
        registry.entry.as_ref().is_some_and(|(id, authority)| *id == operation && self.projection_receipt_is_current(authority, session, receipt))
    }

    /// 🛂️ Runs one funded synchronous publication only while the exact mounted witness is current.
    pub fn publish_current_mounted_projection<T>(&mut self, registry: &ProjectionReceiptRegistry<P>, operation: u64, session: &[u8; 16], receipt: &[u8; 32], effect: &mut RetainedAllocationEffect<'_>, publish: impl FnOnce(&mut Self, &mut RetainedAllocationEffect<'_>) -> Result<T, ValueError>) -> Result<Option<T>, ValueError> {
        if !self.mounted_projection_receipt_is_current(registry, operation, session, receipt) { return Err(invalid()); }
        let demand = RetirementDemand { depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(None); }
        publish(self, effect).map(Some)
    }

    /// ✅️ Checks a retained capture against the same Store before publishing its output.
    pub fn projection_pack_capture_is_current(&self, capture: &ProjectionPackCapture<P>) -> bool {
        capture.witness.as_ref().is_some_and(|witness| self.projection_pack_witness_is_current(witness))
    }

    /// 📏️ Quotes the fixed capture and its first native projection owner without constructing either.
    pub fn projection_pack_capture_demand(&self, witness: &ProjectionPackWitness<P>) -> Result<(RetirementDemand, usize), ValueError> {
        if !self.projection_pack_witness_is_current(witness) { return Err(invalid()); }
        let overhead = size_of::<ProjectionPackCapture<P>>() + size_of::<Option<ProjectionPackWitness<P>>>();
        if witness.read.get().native_pack_source().is_some() { return Ok((RetirementDemand { copy_bytes: overhead, depth: 1, ..Default::default() }, 1)); }
        let root = self.live.snapshot_owner_ref(&self.wire);
        let mut demand = P::native_pack_projection_demand(root)?.ok_or_else(invalid)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(overhead).ok_or_else(invalid)?;
        demand.depth = demand.depth.max(1);
        Ok((demand, 2))
    }

    /// 🎟️ Admits only the exact Store-issued current lease and shared root.
    pub fn admit_projection_pack_capture(&self, witness: &mut Option<ProjectionPackWitness<P>>, grant: RetainedCloneGrant, native: &mut NativeEncodeControl<'_>) -> Result<Option<(ProjectionPackCapture<P>, RetainedCloneProgress)>, ValueError> {
        let captured = witness.as_ref().ok_or_else(invalid)?;
        let root = self.live.snapshot_owner_ref(&self.wire);
        if !self.projection_pack_witness_is_current(captured) { return Err(invalid()); }
        let overhead = RetirementDemand { copy_bytes: size_of::<ProjectionPackCapture<P>>() + size_of::<Option<ProjectionPackWitness<P>>>(), depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(grant, overhead) { return Ok(None); }
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items.saturating_sub(1), maximum_copy_bytes: grant.maximum_copy_bytes - overhead.copy_bytes, ..grant };
        native.checkpoint()?;
        let (projection, progress) = if captured.read.get().native_pack_source().is_some() { (None, RetainedCloneProgress::default()) } else {
            let demand = P::native_pack_projection_demand(root)?.ok_or_else(invalid)?;
            if !retained_clone_grant_admits(child, demand) { return Ok(None); }
            let Some((projection, progress)) = P::admit_native_pack_projection(root, child, native)? else { return Ok(None); };
            (Some(projection), progress)
        };
        let progress = RetainedCloneProgress { copied_items: progress.copied_items + 1, copied_bytes: progress.copied_bytes + overhead.copy_bytes, ..progress };
        Ok(Some((ProjectionPackCapture { witness: witness.take(), projection, closing: false }, progress)))
    }
}
