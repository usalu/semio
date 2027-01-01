//! 🛰️ Keeps one authorized native range and its funded host binding together.
use super::{ShellNativeRangeAuthorization, ShellNativeRangeRevalidated, ShellNativeRangeRevalidation, ShellNativeRangeSources, ShellSyncChannel};
use semio_framework_blob_folder::{BlobAddress, BlobError, ExactBlobFile};
use semio_framework_job::{close_original_source_effect_step, receive_original_retained_work};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_renderer_wgpu_host_plumbing::native_caller::NativeFrameCaller;
use semio_renderer_wgpu_host_plumbing::native_caller::range_pump::{NativeRangeFrameFault, NativeRangeFramePump, NativeRangeFrameStep};
use semio_renderer_wgpu_native_archive::range_read_job::{NativeRangeReadRequest, NativeRangeReadSources};
use semio_renderer_wgpu_native_archive::range_recipient::NativeRangeCompletedBody;
use semio_renderer_wgpu_program_bridge::{NativeRangeHostSourceWitness, NativeRangeLease};
use std::sync::Arc;

struct ScopedRead(Arc<ShellNativeRangeSources>);

impl NativeRangeReadSources for ScopedRead {
    fn source_count(&self) -> usize { self.0.source_count() }

    fn open_exact_source(&self, index: usize, hash: &BlobAddress, extent: usize) -> Result<Option<ExactBlobFile>, BlobError> {
        self.0.open_exact_source(index, hash, extent)
    }
}

/// 🧷️ Owns the pre-read lease and keeps the response resident while Shell checks it again.
pub struct ShellNativeRangeIo {
    caller_binding: u64,
    authorization: Option<ShellNativeRangeAuthorization>,
    host_binding: ControlledRetirement<NativeRangeHostSourceWitness>,
    pump: NativeRangeFramePump<ScopedRead>,
    closing: bool,
}

fn read_is_live(current: bool, actor_returned: bool, checkout_returned: bool) -> bool {
    current && actor_returned && checkout_returned
}

fn context_fault(message: &'static str) -> NativeRangeFrameFault {
    NativeRangeFrameFault::Context(ValueError::invariant(message))
}

impl ShellNativeRangeIo {
    /// 📥️ Captures the exact authorized packet, current Shell channel and already funded host caller.
    pub fn stage(
        mut authorization: ShellNativeRangeAuthorization, channel: &ShellSyncChannel, caller: &NativeFrameCaller,
    ) -> Result<Self, (NativeRangeFrameFault, ShellNativeRangeAuthorization)> {
        let Some(range) = authorization.range_for_host_binding(channel) else {
            return Err((context_fault("native range lease is not current"), authorization));
        };
        let packet = range.packet();
        let Some(request) = NativeRangeReadRequest::from_url(packet.url(), packet.offset(), packet.length()) else {
            return Err((context_fault("native range lease has an invalid extent"), authorization));
        };
        let sources = ScopedRead(authorization.shared_sources());
        let pump = match NativeRangeFramePump::new(caller, request, sources) {
            Ok(pump) => pump,
            Err(error) => return Err((error, authorization)),
        };
        Ok(Self {
            caller_binding: caller.original_clock_binding(), authorization: Some(authorization),
            host_binding: ControlledRetirement::empty(), pump, closing: false,
        })
    }

    fn check_caller(&self, caller: &NativeFrameCaller) -> Result<(), NativeRangeFrameFault> {
        if caller.original_clock_binding() != self.caller_binding {
            return Err(context_fault("native range Shell caller changed"));
        }
        Ok(())
    }

    /// 🪢️ Pays for the lease-to-host-Source binding on the current document before any disk work.
    pub fn bind(&mut self, caller: &mut NativeFrameCaller, channel: &ShellSyncChannel) -> Result<bool, NativeRangeFrameFault> {
        self.check_caller(caller)?;
        if self.closing { return Ok(false); }
        let authorization = self.authorization.as_mut().ok_or_else(|| context_fault("native range lease moved to revalidation"))?;
        let lease = authorization.range_for_host_binding(channel).ok_or_else(|| context_fault("native range lease changed before host binding"))?;
        let slot = self.host_binding.original_slot_mut().ok_or_else(|| context_fault("native range host witness is retiring"))?;
        let result = caller.dispatch_step(|cx| {
            let (demand, fuel) = NativeRangeLease::host_source_binding_quote();
            let grant = cx.retained_grant();
            if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < fuel || !retained_clone_grant_admits(grant, demand) {
                return Ok(false);
            }
            let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                if let Some(witness) = slot.as_ref() {
                    if !witness.matches(lease, effect) { return Err(ValueError::invariant("native range host witness differs")); }
                    return Ok(Default::default());
                }
                lease.bind_host_source(slot, effect)
            })? else { return Ok(false); };
            receive_original_retained_work(cx, RetainedWorkOutcome { result: result.map(RetainedCloneStep::Progress), work: performed })?;
            Ok(slot.is_some())
        }).map_err(NativeRangeFrameFault::Context)?;
        result.result.map_err(NativeRangeFrameFault::Dispatch)
    }

    /// 👣️ Advances one bounded native I/O callback while the document and exact lease stay live.
    pub fn read_step(&mut self, caller: &mut NativeFrameCaller, current: impl Fn() -> bool) -> Result<NativeRangeFrameStep, NativeRangeFrameFault> {
        self.check_caller(caller)?;
        if self.closing { return self.close_step(caller); }
        if !current() { self.begin_close(); return Ok(NativeRangeFrameStep::Cancelled); }
        let Some(authorization) = self.authorization.as_ref() else { return Ok(NativeRangeFrameStep::Ready); };
        if self.host_binding.original().is_none() {
            return Err(context_fault("native range read requires the exact funded host binding"));
        }
        let lease = authorization.range();
        let live = || read_is_live(current(), lease.actor_returned(), lease.fence().ready_for(lease.packet().instance()));
        let result = self.pump.step(caller, &live);
        if !live() {
            self.begin_close();
            return Ok(NativeRangeFrameStep::Cancelled);
        }
        if matches!(&result, Ok(NativeRangeFrameStep::Cancelled | NativeRangeFrameStep::Unavailable) | Err(_)) {
            self.begin_close();
        }
        result
    }

    /// 🔏️ Borrows ready proof while the response stays resident on the original host caller.
    pub fn completed_body(&self) -> Option<NativeRangeCompletedBody<'_>> {
        if self.closing { return None; }
        self.pump.completed_body()
    }

    /// 🔁️ Moves only the lease to the second actor query, leaving the response and host witness resident.
    pub fn stage_revalidation(&mut self, channel: &ShellSyncChannel) -> Option<ShellNativeRangeRevalidation> {
        if self.closing { return None; }
        let body = self.pump.completed_body()?;
        let authorization = self.authorization.take()?;
        match authorization.stage_revalidation(&body, channel) {
            Ok(revalidation) => Some(revalidation),
            Err(authorization) => { self.authorization = Some(authorization); None }
        }
    }

    /// 🪪️ Borrows the funded host binding for a separately revalidated response.
    pub fn host_binding(&self) -> Option<&NativeRangeHostSourceWitness> {
        if self.closing { return None; }
        self.host_binding.original()
    }

    /// 📦️ Settles the one-shot transfer into an empty caller-owned response slot.
    pub fn redeem_into(
        &mut self, caller: &mut NativeFrameCaller, candidate: &mut ShellNativeRangeRevalidated,
        channel: &ShellSyncChannel, destination: &mut ControlledRetirement<Vec<u8>>,
    ) -> Result<bool, NativeRangeFrameFault> {
        self.check_caller(caller)?;
        if self.closing || self.authorization.is_some() || !destination.terminal_is_empty() {
            return Err(context_fault("native range redemption is not ready"));
        }
        let witness = self.host_binding.original().ok_or_else(|| context_fault("native range host witness is absent"))?;
        let slot = destination.original_slot_mut().ok_or_else(|| context_fault("native range response slot is closing"))?;
        let call = self.pump.with_completed_resident(|recipient, handback| {
            caller.dispatch_step(|cx| {
                let (demand, fuel) = ShellNativeRangeRevalidated::redeem_quote()?;
                let grant = cx.retained_grant();
                if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < fuel
                    || !retained_clone_grant_admits(grant, demand) {
                    return Ok(false);
                }
                let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| {
                    candidate.redeem_into(recipient, handback, witness, channel, slot, effect)
                })? else { return Ok(false); };
                receive_original_retained_work(cx, RetainedWorkOutcome {
                    result: result.map(RetainedCloneStep::Progress), work: performed,
                })?;
                Ok(slot.is_some())
            })
        }).ok_or_else(|| context_fault("native range response body is absent"))?;
        let result = call.map_err(NativeRangeFrameFault::Context)
            .and_then(|call| call.result.map_err(NativeRangeFrameFault::Dispatch));
        if slot.is_some() || result.is_err() { self.begin_close(); }
        result
    }

    /// 🛑️ Cancels or finishes the resident range while preserving its original cleanup authority.
    pub fn begin_close(&mut self) {
        self.closing = true;
        self.pump.begin_close();
    }

    /// ♻️ Returns each resident owner before releasing the held lease.
    pub fn close_step(&mut self, caller: &mut NativeFrameCaller) -> Result<NativeRangeFrameStep, NativeRangeFrameFault> {
        self.check_caller(caller)?;
        self.begin_close();
        let frame = self.pump.step(caller, || false)?;
        if frame != NativeRangeFrameStep::Closed { return Ok(frame); }
        if self.host_binding.terminal_is_empty() {
            self.authorization = None;
            return Ok(NativeRangeFrameStep::Closed);
        }
        let call = caller.dispatch_cleanup_step(|cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let demand = self.host_binding.next_demand(body)?;
            let fuel = self.host_binding.next_computational_work(body)?;
            if cx.fuel_remaining() < fuel || !retained_clone_grant_admits(cx.retained_grant(), demand) {
                return Ok(NativeRangeFrameStep::WaitingForCredit);
            }
            let before = cx.original_work_units_spent();
            let turn = close_original_source_effect_step(cx, demand, |effect| self.host_binding.step(body, effect))?;
            Ok(if before == cx.original_work_units_spent() && turn.progress() == Default::default() {
                NativeRangeFrameStep::WaitingForCredit
            } else {
                NativeRangeFrameStep::Advanced
            })
        }).map_err(NativeRangeFrameFault::Context)?;
        call.result.map_err(NativeRangeFrameFault::Dispatch)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_document_actor_and_checkout_on_each_io_turn() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧪️native-range-io.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let state = |name| row[name].as_bool().unwrap();
            assert_eq!(super::read_is_live(state("document"), state("actor"), state("checkout")), state("read"));
        }
    }
}
