//! 🚪️ The IO job retains both native directions until the caller has paid for their retirement.
use super::IoRunControl;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_job_receiving::{OriginalJobConstructionDriver, OriginalJobConstructionRecipient, OriginalJobWorkDriver, OriginalJobWorkRecipient};
use semio_framework_value::{ErasedSnapshotRetirement, NativeEncodeControl, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll, ValueError, native_encoding::NativeEncodeRetirementRecipient};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient, OriginalConstructionAuthority, OriginalWorkAuthority};

pub(super) struct IoOwners {
    decode: NativeDecodeRetirementRecipient,
    encode: NativeEncodeRetirementRecipient,
}

impl IoOwners {
    pub fn new() -> Self {
        Self { decode: NativeDecodeRetirementRecipient::new(), encode: NativeEncodeRetirementRecipient::new() }
    }

    /// 🧾 Establishes the caller's retirement receipt before nested IO can leave any native owners behind.
    pub fn prepare(cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if cx.native_receiving_identity().is_some() { return Ok(true) }
        let mut outcome = None;
        if cx.with_native_receiving(&mut outcome, |_, _| Ok(()))? {
            outcome.ok_or_else(|| ValueError::invariant("IO decoder returned no receiving outcome"))?.into_result()?;
            cx.settle_receiving_scope()?;
        }
        Ok(false)
    }

    pub fn pending(&self) -> Option<&dyn ErasedSnapshotRetirement> {
        if self.decode.has_owner() { Some(&self.decode) }
        else if self.encode.has_owner() { Some(&self.encode) }
        else { None }
    }

    pub fn retire(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let owner: &mut dyn ErasedSnapshotRetirement = if self.decode.has_owner() { &mut self.decode } else { &mut self.encode };
        let grant = cx.retained_grant();
        let step = |cx: &mut StepContext<'_>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>| {
            if owner.requires_original_control() || owner.requires_original_birth() {
                cx.with_native_retirement(|control| Ok(owner.close_step_controlled(grant.maximum_copy_bytes, effect, control)))
            } else {
                Ok(owner.close_step(grant.maximum_copy_bytes, effect))
            }
        };
        let outcome = if cx.original_source_turn_identity().is_some() {
            cx.with_original_source_effect(grant, step)?
        } else {
            cx.with_original_effect(grant, step)?
        };
        if let Some((poll, performed)) = outcome {
            let turn = match poll {
                Ok(RetainedWorkPoll::Complete(turn)) => turn,
                Ok(RetainedWorkPoll::Pending { work }) => semio_framework_value::RetainedWorkOutcome { result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work },
                Err(error) => { cx.consume_work(performed); return Err(error.into()); }
            };
            let overrun = performed > turn.work;
            let result = semio_framework_job::receive_original_retained_work(cx, turn);
            if overrun {
                let refusal = || ValueError::invariant("original IO retirement performed more work than it settled");
                return Err(match result {
                    Ok(step) => OriginalTurnFailure { effects: step.progress(), primary: refusal().into(), receipt_refusal: None, context_refusal: None, work_refusal: None },
                    Err(mut failure) => { failure.work_refusal = Some(refusal()); failure }
                });
            }
            result?;
        }
        Ok(())
    }

    /// 🎟️ Lends disjoint portions of the active turn and returns only the receipts actually submitted.
    pub fn run<T>(&mut self, cx: &mut StepContext<'_>, minimum: u64, operation: impl FnOnce(&mut IoRunControl<'_, '_>) -> T) -> Result<T, ValueError> {
        let source = cx.original_source_turn_identity();
        let now = cx.clock_source();
        let deadline = cx.deadline_us();
        let cancel = cx.borrowed_original_cancel_token()?;
        let ready = || !cancel.is_cancelled_now() && now().is_none_or(|time| time < deadline);
        let (mut read_ready, mut write_ready) = (ready, ready);
        let fuel = cx.fuel_remaining() / 2;
        let total = cx.retained_grant();
        let grant = RetainedCloneGrant {
            maximum_items: total.maximum_items / 2,
            maximum_copy_bytes: total.maximum_copy_bytes / 2,
            maximum_capacity_bytes: total.maximum_capacity_bytes / 2,
            maximum_release_bytes: total.maximum_release_bytes / 2,
            maximum_depth: total.maximum_depth,
        };
        let mut read_construction = OriginalConstructionAuthority::new(OriginalJobConstructionDriver);
        let mut write_construction = OriginalConstructionAuthority::new(OriginalJobConstructionDriver);
        let mut read_work = OriginalWorkAuthority::new(OriginalJobWorkDriver);
        let mut write_work = OriginalWorkAuthority::new(OriginalJobWorkDriver);
        let [mut read, mut write, mut read_received, mut write_received] = [RetainedCloneProgress::default(); 4];
        let mut reading = OriginalJobConstructionRecipient::new(grant, Default::default(), &mut read, &mut read_received).with_source(source);
        let mut writing = OriginalJobConstructionRecipient::new(grant, Default::default(), &mut write, &mut write_received).with_source(source);
        let mut work = 0;
        let result = read_construction.with_loan(&mut reading, |rc| {
            write_construction.with_loan(&mut writing, |wc| {
                read_work.with_loan(&mut OriginalJobWorkRecipient::new(&fuel, &mut read_ready).with_source(source), |rw| {
                    write_work.with_loan(&mut OriginalJobWorkRecipient::new(&fuel, &mut write_ready).with_source(source), |ww| {
                        let (mut rc, mut wc, mut rw, mut ww) = (rc.reborrow(), wc.reborrow(), rw.reborrow(), ww.reborrow());
                        let mut receive = |_| ready();
                        let mut emit = |_| ready();
                        let mut decode = NativeDecodeControl::new(grant.maximum_capacity_bytes, &mut receive);
                        let mut encode = NativeEncodeControl::new(grant.maximum_capacity_bytes, &mut emit);
                        decode.install_retirement_recipient(&mut self.decode)?;
                        encode.install_retirement_recipient(&mut self.encode)?;
                        decode.install_work_recipient(&mut rw)?;
                        encode.install_work_recipient(&mut ww)?;
                        decode.install_construction_recipient(&mut rc)?;
                        encode.install_construction_recipient(&mut wc)?;
                        let output = operation(&mut IoRunControl::new(&mut decode, &mut encode, grant));
                        work = decode.actual_work().saturating_add(encode.actual_work());
                        Ok::<_, ValueError>(output)
                    })
                })
            })
        });
        cx.consume_work(work.max(u128::from(minimum)));
        cx.consume_retained(read.checked_add(write)?)?;
        result????
    }
}
