//! 🌱️ Bounded private genesis framing over one retained spatial member Pack.
use semio_framework_job::{close_original_effect_step, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{ByteReadSource, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{NativeAllocationIdentity, retained_clone_grant_admits}};
use semio_os_kernel::{MemberGenesisEnvelopeSource, os_store::owned_schema_decode::OwnedSchemaDecodePages};
use semio_plugin_composition_emission::private_child_input::PrivateChildGenesisInput;

fn invalid(message: &'static str) -> ValueError { ValueError::literal(ValueRefusalKind::InvariantViolated, message) }

/// 🧳️ Preserves the exact member source and its original caller through framing and cancellation.
pub struct SpatialMemberEnvelopePreparation {
    binding: OriginalSourceBinding,
    decoder: (NativeAllocationIdentity, u64),
    source: [(usize, usize); 13],
    writer: PrivateChildGenesisInput,
    output_identity: Option<(usize, usize)>,
    transferred: bool,
    closing: bool,
}

impl SpatialMemberEnvelopePreparation {
    /// 🪫️ Reports whether the original genesis writer has closed.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.writer.terminal_is_empty() }
    /// 🌱️ Binds the exact source ranges and original decoder without borrowing sibling owners.
    pub fn new<R: ByteReadSource + ?Sized>(source: MemberGenesisEnvelopeSource<'_, R>, cx: &StepContext<'_>) -> Result<Self, OriginalTurnFailure> {
        let decoder = cx.native_receiving_identity().ok_or_else(|| invalid("spatial member envelope requires its original decoder"))?;
        Ok(Self { binding: OriginalSourceBinding::borrow(cx), decoder, source: source.seal(), writer: PrivateChildGenesisInput::default(), output_identity: None, transferred: false, closing: false })
    }

    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.binding.matches(cx) || cx.native_receiving_identity() != Some(self.decoder) { return Err(invalid("spatial member envelope changed its original source or decoder").into()); }
        Ok(())
    }

    /// 🪪️ Checks that the transferred pages came from this exact member source and caller.
    pub fn matches_transferred<R: ByteReadSource + ?Sized>(&self, source: MemberGenesisEnvelopeSource<'_, R>, pages: &OwnedSchemaDecodePages, cx: &StepContext<'_>) -> bool {
        self.transferred && self.output_identity == Some((pages.slot_address(), pages.byte_count())) && self.source == source.seal() && self.validate(cx).is_ok()
    }

    /// ⏯️ Frames bounded original input and transfers the completed paged envelope once.
    pub fn advance<R: ByteReadSource + ?Sized>(&mut self, source: MemberGenesisEnvelopeSource<'_, R>, output: &mut Option<OwnedSchemaDecodePages>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if source.seal() != self.source || self.closing || self.transferred || output.is_some() { return Err(invalid("spatial member envelope changed its source or output phase").into()); }
        if self.writer.ready {
            let bytes = 2 * std::mem::size_of::<Option<OwnedSchemaDecodePages>>() + std::mem::size_of::<Option<(usize, usize)>>() + 1;
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            *output = self.writer.take_ready();
            if output.is_none() { return Err(invalid("spatial member envelope lost its completed pages").into()); }
            let pages = output.as_ref().expect("transferred spatial envelope pages");
            self.output_identity = Some((pages.slot_address(), pages.byte_count()));
            self.transferred = true;
            cx.consume_retained(progress)?; cx.consume_fuel(1);
            return Ok(true);
        }
        let capacity = self.writer.next_capacity_byte_demand(source)?;
        let demand = RetirementDemand { copy_bytes: 64, capacity_bytes: capacity, depth: 1, ..Default::default() };
        if cx.should_yield() || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: capacity, maximum_release_bytes: 0, maximum_depth: cx.retained_grant().maximum_depth };
        let Some((result, work)) = cx.with_original_effect(grant, |_, effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.writer.advance(source, grant)
        })? else { return Ok(false); };
        let progress = result.as_ref().map(|step| step.progress()).unwrap_or_else(|error| error.retained_progress());
        cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX)); cx.consume_retained(progress)?; result?;
        Ok(false)
    }

    /// ♻️ Closes every partial framing and page owner through the original retirement turn.
    /// 📏️ Quotes the next member genesis writer close action.
    pub fn close_demands(&self, _body: usize) -> Result<RetirementDemand, ValueError> {
        Ok(if !self.closing { RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() } } else if self.writer.terminal_is_empty() { Default::default() } else { RetirementDemand { copy_bytes: 64, release_bytes: self.writer.next_close_byte_demand(), depth: 1, ..Default::default() } })
    }
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if !self.closing {
            let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !progress.fits(cx.retained_grant()) { return Ok(false); }
            self.writer.begin_close(); self.closing = true; cx.consume_retained(progress)?; cx.consume_fuel(1);
            return Ok(false);
        }
        if self.writer.terminal_is_empty() { return Ok(true); }
        let demand = RetirementDemand { copy_bytes: 64, release_bytes: self.writer.next_close_byte_demand(), depth: 1, ..Default::default() };
        close_original_effect_step(cx, demand, |effect| {
            let grant = effect.grant();
            let result = match effect.performed(1) { Ok(true) => self.writer.close_granted(grant), Ok(false) => Ok(RetainedCloneStep::Progress(Default::default())), Err(error) => Err(error) };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() })
        })?;
        Ok(self.writer.terminal_is_empty())
    }
}

impl Drop for SpatialMemberEnvelopePreparation {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.writer.terminal_is_empty(), "spatial member envelope requires funded close"); }
}

