use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retirement::{RetireOwned, controlled::ControlledRetirement};

/// 🖼️ Owns one frame's collector and its private raster conversion until admission or retirement.
pub struct FrameCanvasRasterConversion {
    generation: u64,
    requests: ControlledRetirement<CanvasRasterRequests>,
    pending_request: Option<CanvasRasterRequest>,
    conversion: Option<CanvasRasterConversion>,
    producer: Option<semio_ui_prepared::PreparedRasterProducer>,
    fault: Option<&'static str>,
    closing: bool,
    conversion_closing: bool,
    unreconciled: bool,
}

/// 🚥 Reports one effect-accounted turn without handing ownership to the caller.
pub enum FrameCanvasRasterStep {
    Pending(RetainedCloneProgress),
    Complete,
    Fault(&'static str, RetainedCloneProgress),
    Unreconciled(RetainedCloneProgress, u128),
}

/// 🚦 Keeps a validated source allocation off the frame turn until its exact backing arrives.
pub enum FrameCanvasPreallocatedStep {
    NeedSourceStorage(semio_framework_pixels::image_decoding::BinarySourceStorageRequest, RetirementDemand),
    UnboundSource,
    Step(FrameCanvasRasterStep),
}

fn frame_canvas_copy(effect: &mut RetainedAllocationEffect<'_>, bytes: usize) -> bool {
    let grant = effect.grant();
    grant.maximum_items > 0 && grant.maximum_depth > 0 && grant.maximum_copy_bytes >= bytes
        && effect.remaining_work_units().unwrap_or(0) > 0 && matches!(effect.performed(1), Ok(true))
}

fn frame_canvas_progress(bytes: usize) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }
}

fn frame_canvas_retire<T: RetireOwned>(owner: &mut ControlledRetirement<T>, effect: &mut RetainedAllocationEffect<'_>, unreconciled: &mut bool) -> FrameCanvasRasterStep {
    if owner.terminal_is_empty() { return FrameCanvasRasterStep::Complete }
    match owner.step(effect.grant().maximum_copy_bytes, effect) {
        RetainedWorkPoll::Pending { .. } => FrameCanvasRasterStep::Pending(Default::default()),
        RetainedWorkPoll::Complete(turn) => match turn.result {
            Ok(step) => FrameCanvasRasterStep::Pending(step.progress()),
            Err(_) => { *unreconciled = true; FrameCanvasRasterStep::Unreconciled(Default::default(), turn.work) },
        },
    }
}

fn frame_canvas_quote(effect: &mut RetainedAllocationEffect<'_>, quote: RetainedCloneGrant) -> bool {
    let grant = effect.grant();
    grant.maximum_items > 0 && grant.maximum_depth >= quote.maximum_depth && grant.maximum_copy_bytes >= quote.maximum_copy_bytes
        && grant.maximum_capacity_bytes >= quote.maximum_capacity_bytes && grant.maximum_release_bytes >= quote.maximum_release_bytes
        && effect.remaining_work_units().unwrap_or(0) > 0 && matches!(effect.performed(1), Ok(true))
}

fn frame_canvas_close_result(result: Result<semio_framework_job::InteractiveJobCloseStep, ValueError>, unreconciled: &mut bool) -> FrameCanvasRasterStep {
    match result { Ok(step) => FrameCanvasRasterStep::Pending(step.progress()), Err(_) => { *unreconciled = true; FrameCanvasRasterStep::Unreconciled(Default::default(), 0) } }
}

impl FrameCanvasRasterConversion {
    pub fn new(requests: CanvasRasterRequests, generation: u64) -> Self {
        Self { generation, requests: ControlledRetirement::retain(requests), pending_request: None, conversion: None, producer: None, fault: None, closing: false, conversion_closing: false, unreconciled: false }
    }

    pub fn preallocated_source_demand(&self, effect: &RetainedAllocationEffect<'_>) -> Option<(semio_framework_pixels::image_decoding::BinarySourceStorageRequest, RetirementDemand)> {
        if self.closing || self.unreconciled { return None }
        self.conversion.as_ref()?.preallocated_source_demand(effect)
    }

    pub fn install_preallocated_source(&mut self, storage: &mut Option<semio_framework_pixels::image_decoding::BinarySourceStorage>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.closing || self.unreconciled { return Ok(None) }
        let Some(owner) = self.conversion.as_mut() else { return Ok(None) };
        owner.install_preallocated_source(storage, effect)
    }

    pub fn begin_close(&mut self) { self.closing = true; }

    pub fn terminal_is_empty(&self) -> bool {
        !self.unreconciled && self.requests.terminal_is_empty() && self.pending_request.is_none() && self.conversion.is_none() && self.producer.is_none()
    }

    pub fn step_preallocated(&mut self, input: &mut semio_ui_prepared::PreparedRenderInput, effect: &mut RetainedAllocationEffect<'_>) -> FrameCanvasPreallocatedStep {
        if self.conversion.as_ref().is_some_and(CanvasRasterConversion::needs_preallocated_source) {
            return match self.preallocated_source_demand(effect) { Some((request, demand)) => FrameCanvasPreallocatedStep::NeedSourceStorage(request, demand), None => FrameCanvasPreallocatedStep::UnboundSource };
        }
        FrameCanvasPreallocatedStep::Step(self.step(input, effect))
    }

    pub fn step(&mut self, input: &mut semio_ui_prepared::PreparedRenderInput, effect: &mut RetainedAllocationEffect<'_>) -> FrameCanvasRasterStep {
        if self.unreconciled { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }
        if self.closing { return self.close_step(effect) }
        if let Some(fault) = self.fault { return FrameCanvasRasterStep::Fault(fault, Default::default()) }
        if self.producer.is_some() {
            if !input.frame_raster_page_ready() {
                return match input.prepare_frame_raster_page(effect) {
                    Ok(Some(progress)) => FrameCanvasRasterStep::Pending(progress),
                    Ok(None) => FrameCanvasRasterStep::Pending(Default::default()),
                    Err(_) => { self.fault = Some("frame raster metadata admission refused"); FrameCanvasRasterStep::Fault("frame raster metadata admission refused", Default::default()) },
                };
            }
            let bytes = std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            let producer = self.producer.take().expect("owned producer");
            if let Err((producer, fault)) = input.try_admit_preallocated_frame_raster_producer(producer) {
                self.producer = Some(producer); self.fault = Some(fault);
                return FrameCanvasRasterStep::Fault(fault, frame_canvas_progress(bytes));
            }
            return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
        }
        if let Some(owner) = self.conversion.as_mut() {
            match owner.step(effect) {
                CanvasRasterConversionStep::Pending(progress) => return FrameCanvasRasterStep::Pending(progress),
                CanvasRasterConversionStep::Fault(fault, progress) => { self.fault = Some(fault); return FrameCanvasRasterStep::Fault(fault, progress) },
                CanvasRasterConversionStep::Unreconciled(progress, work) => { self.unreconciled = true; return FrameCanvasRasterStep::Unreconciled(progress, work) },
                CanvasRasterConversionStep::Cleanup => {}
            }
            if let Some(child) = owner.decoder_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            if let Some(child) = owner.request_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            if let Some(child) = owner.image_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            let bytes = std::mem::size_of::<CanvasRasterConversion>() + std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            if let Some((producer, progress)) = owner.take_ready(self.generation, effect.grant()) { self.producer = Some(producer); return FrameCanvasRasterStep::Pending(progress) }
            if owner.terminal_is_empty() {
                if owner.reap(effect.grant()).is_none() { return FrameCanvasRasterStep::Fault("canvas conversion reap refused", frame_canvas_progress(bytes)) }
                self.conversion = None;
                return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes))
            }
            return FrameCanvasRasterStep::Fault("canvas producer not ready after cleanup", frame_canvas_progress(bytes));
        }
        if self.pending_request.is_some() {
            let request = self.pending_request.take().expect("owned request");
            return match CanvasRasterConversion::new(request, self.generation, effect) {
                Ok((owner, progress)) => { self.conversion = Some(owner); FrameCanvasRasterStep::Pending(progress) },
                Err(request) => { self.pending_request = Some(request); FrameCanvasRasterStep::Pending(Default::default()) },
            }
        }
        if self.requests.original().is_some_and(CanvasRasterRequests::has_requests) {
            let bytes = std::mem::size_of::<Option<CanvasRasterRequest>>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            self.pending_request = self.requests.original_mut().and_then(CanvasRasterRequests::take_next_owned);
            return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
        }
        if !self.requests.terminal_is_empty() { return frame_canvas_retire(&mut self.requests, effect, &mut self.unreconciled) }
        FrameCanvasRasterStep::Complete
    }

    pub fn next_demand(&mut self, input: &semio_ui_prepared::PreparedRenderInput, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if self.unreconciled { return Err(ValueError::invariant("canvas child receipt remains unreconciled")) }
        if self.closing { return self.next_close_demand(body).map(Some) }
        if self.producer.is_some() {
            return if input.frame_raster_page_ready() { Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>(), depth: 1, ..Default::default() })) } else { input.next_frame_raster_page_demand().map(Some) };
        }
        if let Some(owner) = self.conversion.as_mut() {
            if owner.cleaning {
                if let Some(child) = owner.decoder_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); Some(demand) }) } }
                if let Some(child) = owner.request_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); Some(demand) }) } }
                if let Some(child) = owner.image_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); Some(demand) }) } }
                return Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<CanvasRasterConversion>() + std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>(), depth: 1, ..Default::default() }));
            }
            if !owner.initial_claimed {
                let copy_bytes = std::mem::size_of::<semio_ui_prepared::PreparedRasterReservation>() + if owner.reservation.is_none() { std::mem::size_of::<String>() } else { 0 };
                return Ok(Some(RetirementDemand { copy_bytes, depth: 1, ..Default::default() }));
            }
            if let Some(finalizer) = owner.finalizer.as_ref() { return finalizer.next_demand().map(Some) }
            if owner.image.is_some() { return Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<semio_ui_prepared::PreparedRasterFinalize>() + std::mem::size_of::<semio_framework_pixels::RasterImage>(), depth: 1, ..Default::default() })) }
            if owner.decoder.as_ref().and_then(|decoder| decoder.original()).is_some_and(|decoder| decoder.progress().done) { return Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<semio_framework_pixels::RasterImage>(), depth: 1, ..Default::default() })) }
            return owner.next_decode_turn_quote().map(|quote| quote.map(|(demand, _)| demand))
        }
        if self.pending_request.is_some() {
            return Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<CanvasRasterConversion>() + std::mem::size_of::<CanvasRasterRequest>(), depth: 1, ..Default::default() }));
        }
        if self.requests.original().is_some_and(CanvasRasterRequests::has_requests) {
            return Ok(Some(RetirementDemand { copy_bytes: std::mem::size_of::<Option<CanvasRasterRequest>>(), depth: 1, ..Default::default() }));
        }
        if !self.requests.terminal_is_empty() { return self.requests.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); Some(demand) }) }
        Ok(Some(Default::default()))
    }

    pub fn next_turn_work(&mut self, body: usize) -> Result<u64, ValueError> {
        if self.unreconciled { return Err(ValueError::invariant("canvas child receipt remains unreconciled")) }
        if self.producer.is_some() || self.pending_request.is_some() { return Ok(1) }
        if let Some(owner) = self.conversion.as_mut() {
            if self.closing && !self.conversion_closing { return Ok(1) }
            if owner.cleaning {
                if let Some(child) = owner.decoder_retirement() { if !child.terminal_is_empty() { return child.next_computational_work(body) } }
                if let Some(child) = owner.request_retirement() { if !child.terminal_is_empty() { return child.next_computational_work(body) } }
                if let Some(child) = owner.image_retirement() { if !child.terminal_is_empty() { return child.next_computational_work(body) } }
                return Ok(1)
            }
            if let Some((_, work)) = owner.next_decode_turn_quote()? { return Ok(work) }
            return Ok(1)
        }
        if self.requests.original().is_some_and(CanvasRasterRequests::has_requests) && !self.closing { return Ok(1) }
        if !self.requests.terminal_is_empty() { return self.requests.next_computational_work(body) }
        Ok(0)
    }

    pub fn next_close_demand(&mut self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.unreconciled { return Err(ValueError::invariant("canvas child receipt remains unreconciled")) }
        fn copy(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
        fn quote(grant: RetainedCloneGrant) -> RetirementDemand { RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes, release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth } }
        if let Some(producer) = self.producer.as_ref() {
            return if producer.terminal_is_empty() { Ok(copy(std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>())) } else { producer.next_close_demands(body).map(quote) };
        }
        if let Some(owner) = self.conversion.as_mut() {
            if owner.is_unreconciled() { return Err(ValueError::invariant("canvas decoder receipt remains unreconciled")) }
            if !self.conversion_closing { return Ok(copy(std::mem::size_of::<CanvasRasterConversion>())) }
            if let Some(child) = owner.decoder_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); demand }) } }
            if let Some(child) = owner.request_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); demand }) } }
            if let Some(child) = owner.image_retirement() { if !child.terminal_is_empty() { return child.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); demand }) } }
            if let Some(child) = owner.rejected() { if !child.terminal_is_empty() { return child.next_close_demands(body).map(quote) } }
            if let Some(child) = owner.finalizer() { if !child.terminal_is_empty() { return child.next_close_demands(body).map(quote) } }
            return Ok(copy(std::mem::size_of::<CanvasRasterConversion>()));
        }
        if self.pending_request.is_some() { return Ok(copy(std::mem::size_of::<Option<CanvasRasterRequest>>())) }
        if !self.requests.terminal_is_empty() { return self.requests.next_demand(body).map(|mut demand| { demand.copy_bytes = demand.copy_bytes.max(body); demand }) }
        Ok(Default::default())
    }

    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> FrameCanvasRasterStep {
        self.closing = true;
        if self.unreconciled { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }
        if let Some(producer) = self.producer.as_mut() {
            if !producer.terminal_is_empty() {
                let Ok(quote) = producer.next_close_demands(effect.grant().maximum_copy_bytes) else { return FrameCanvasRasterStep::Fault("canvas producer close quote failed", Default::default()) };
                if !frame_canvas_quote(effect, quote) { return FrameCanvasRasterStep::Pending(Default::default()) }
                producer.begin_close(); return frame_canvas_close_result(producer.close_step(quote), &mut self.unreconciled);
            }
            let bytes = std::mem::size_of::<Option<semio_ui_prepared::PreparedRasterProducer>>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            self.producer = None; return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
        }
        if let Some(owner) = self.conversion.as_mut() {
            if owner.is_unreconciled() { return FrameCanvasRasterStep::Unreconciled(Default::default(), 0) }
            if !self.conversion_closing {
                let bytes = std::mem::size_of::<CanvasRasterConversion>();
                if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
                owner.begin_close(); self.conversion_closing = true;
                return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
            }
            if let Some(child) = owner.decoder_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            if let Some(child) = owner.request_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            if let Some(child) = owner.image_retirement() { if !child.terminal_is_empty() { return frame_canvas_retire(child, effect, &mut self.unreconciled) } }
            if let Some(child) = owner.rejected() { if !child.terminal_is_empty() {
                let Ok(quote) = child.next_close_demands(effect.grant().maximum_copy_bytes) else { return FrameCanvasRasterStep::Fault("canvas rejected close quote failed", Default::default()) };
                if !frame_canvas_quote(effect, quote) { return FrameCanvasRasterStep::Pending(Default::default()) }
                return frame_canvas_close_result(child.close_step(quote), &mut self.unreconciled);
            } }
            if let Some(child) = owner.finalizer() { if !child.terminal_is_empty() {
                let Ok(quote) = child.next_close_demands(effect.grant().maximum_copy_bytes) else { return FrameCanvasRasterStep::Fault("canvas finalizer close quote failed", Default::default()) };
                if !frame_canvas_quote(effect, quote) { return FrameCanvasRasterStep::Pending(Default::default()) }
                return frame_canvas_close_result(child.close_step(quote), &mut self.unreconciled);
            } }
            let bytes = std::mem::size_of::<CanvasRasterConversion>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            if owner.reap(effect.grant()).is_none() { return FrameCanvasRasterStep::Fault("canvas conversion close reap refused", frame_canvas_progress(bytes)) }
            self.conversion = None; self.conversion_closing = false;
            return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
        }
        if self.pending_request.is_some() {
            let Some(requests) = self.requests.original_mut() else { return FrameCanvasRasterStep::Fault("canvas request owner unavailable", Default::default()) };
            let bytes = std::mem::size_of::<Option<CanvasRasterRequest>>();
            if !frame_canvas_copy(effect, bytes) { return FrameCanvasRasterStep::Pending(Default::default()) }
            requests.restore_next_owned(self.pending_request.take().expect("owned request"));
            return FrameCanvasRasterStep::Pending(frame_canvas_progress(bytes));
        }
        if !self.requests.terminal_is_empty() { return frame_canvas_retire(&mut self.requests, effect, &mut self.unreconciled) }
        FrameCanvasRasterStep::Complete
    }
}
