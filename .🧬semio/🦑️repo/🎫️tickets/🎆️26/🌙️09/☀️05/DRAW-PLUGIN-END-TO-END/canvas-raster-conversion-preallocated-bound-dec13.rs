/// 🧺 Retains a request, decoder and paid finalizer under one frame generation.
pub struct CanvasRasterConversion {
    frame_generation: u64,
    request: semio_framework_value::retirement::controlled::ControlledRetirement<CanvasRasterRequest>,
    decoder: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pixels::image_decoding::ImageDecodeJob>>,
    image: Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pixels::RasterImage>>,
    reservation: Option<semio_ui_prepared::PreparedRasterReservation>,
    initial_claimed: bool,
    rejected: Option<semio_ui_prepared::PreparedRasterRejected>,
    finalizer: Option<semio_ui_prepared::PreparedRasterFinalize>,
    identity: Option<semio_ui_prepared::PreparedRasterGeneration>,
    fault: Option<&'static str>,
    cleaning: bool,
    closing: bool,
    unreconciled: bool,
}

/// 🚥 Advances one private conversion boundary.
pub enum CanvasRasterConversionStep {
    Pending(semio_framework_value::RetainedCloneProgress),
    Cleanup,
    Unreconciled(semio_framework_value::RetainedCloneProgress, u128),
    Fault(&'static str, semio_framework_value::RetainedCloneProgress),
}

impl CanvasRasterConversion {
    pub fn new(request: CanvasRasterRequest, frame_generation: u64, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Self, semio_framework_value::RetainedCloneProgress), CanvasRasterRequest> {
        let grant = effect.grant();
        let copy = std::mem::size_of::<Self>() + std::mem::size_of::<CanvasRasterRequest>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().unwrap_or(0) == 0 { return Err(request) }
        if !matches!(effect.performed(1), Ok(true)) { return Err(request) }
        let mime = if request.source.starts_with("data:image/png;") { Some("image/png") } else { None };
        let decoder = mime.and_then(|mime| semio_framework_pixels::image_decoding::ImageDecodeJob::new(semio_framework_pixels::image_decoding::ImageDecodeInput { mime, data: &request.source, max_source_bytes: RASTER_UPLOAD_BYTE_CAPACITY, max_bytes: RASTER_UPLOAD_BYTE_CAPACITY, max_pixels: RASTER_UPLOAD_BYTE_CAPACITY / 4, max_chunks: 4096 }).ok()).map(semio_framework_value::retirement::controlled::ControlledRetirement::retain);
        let fault = if decoder.is_none() { Some("raster decoder admission refused") } else { None };
        Ok((Self { frame_generation, request: semio_framework_value::retirement::controlled::ControlledRetirement::retain(request), decoder, image: None, reservation: None, initial_claimed: false, rejected: None, finalizer: None, identity: None, fault, cleaning: false, closing: false, unreconciled: false }, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))
    }

    pub fn step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> CanvasRasterConversionStep {
        if self.unreconciled { return CanvasRasterConversionStep::Unreconciled(Default::default(), 0) }
        if self.cleaning { return CanvasRasterConversionStep::Cleanup }
        if let Some(fault) = self.fault { return CanvasRasterConversionStep::Fault(fault, Default::default()) }
        if let Some(finalizer) = self.finalizer.as_mut() {
            return match finalizer.step(effect) {
                semio_ui_prepared::PreparedRasterFinalizeStep::Pending(progress) => CanvasRasterConversionStep::Pending(progress),
                semio_ui_prepared::PreparedRasterFinalizeStep::Ready(progress) => { self.cleaning = true; CanvasRasterConversionStep::Pending(progress) },
                semio_ui_prepared::PreparedRasterFinalizeStep::Fault(fault, progress) => { self.fault = Some(fault); CanvasRasterConversionStep::Fault(fault, progress) },
            };
        }
        if self.reservation.is_none() {
            let grant = effect.grant();
            let copy = std::mem::size_of::<String>() + std::mem::size_of::<semio_ui_prepared::PreparedRasterReservation>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().unwrap_or(0) == 0 { return CanvasRasterConversionStep::Pending(Default::default()) }
            let Some(request) = self.request.original_mut() else { self.fault = Some("raster request owner missing"); return CanvasRasterConversionStep::Fault("raster request owner missing", Default::default()) };
            if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster reservation work refused"); return CanvasRasterConversionStep::Fault("raster reservation work refused", Default::default()) }
            let key = std::mem::take(&mut request.key);
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            return match semio_ui_prepared::PreparedRasterReservation::try_reserve_source_step(key, request.source.len()) {
                semio_ui_prepared::PreparedRasterReserveStep::Pending(key) => { request.key = key; CanvasRasterConversionStep::Pending(progress) },
                semio_ui_prepared::PreparedRasterReserveStep::Ready(reservation) => { self.reservation = Some(reservation); CanvasRasterConversionStep::Pending(progress) },
                semio_ui_prepared::PreparedRasterReserveStep::Rejected(rejected) => { self.rejected = Some(rejected); self.fault = Some("raster credits refused"); CanvasRasterConversionStep::Fault("raster credits refused", progress) },
            }
        }
        if !self.initial_claimed {
            let grant = effect.grant();
            let copy = std::mem::size_of::<semio_ui_prepared::PreparedRasterReservation>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().unwrap_or(0) == 0 { return CanvasRasterConversionStep::Pending(Default::default()) }
            if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster initial claim work refused"); return CanvasRasterConversionStep::Fault("raster initial claim work refused", Default::default()) }
            let reservation = self.reservation.take().expect("retained raster reservation");
            let progress = semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() };
            return match reservation.try_claim_step(512, 512) {
                semio_ui_prepared::PreparedRasterClaimStep::Pending(reservation) => { self.reservation = Some(reservation); CanvasRasterConversionStep::Pending(progress) },
                semio_ui_prepared::PreparedRasterClaimStep::Ready(reservation) => { self.reservation = Some(reservation); self.initial_claimed = true; CanvasRasterConversionStep::Pending(progress) },
                semio_ui_prepared::PreparedRasterClaimStep::Rejected(rejected) => { self.rejected = Some(rejected); self.fault = Some("raster initial claim refused"); CanvasRasterConversionStep::Fault("raster initial claim refused", progress) },
            }
        }
        if self.image.is_none() {
            let Some(request) = self.request.original() else { self.fault = Some("raster source owner missing"); return CanvasRasterConversionStep::Fault("raster source owner missing", Default::default()) };
            let Some(decoder) = self.decoder.as_mut().and_then(|owner| owner.original_mut()) else { self.fault = Some("raster decoder owner missing"); return CanvasRasterConversionStep::Fault("raster decoder owner missing", Default::default()) };
            if !decoder.progress().done {
                let mut grant = effect.grant();
                grant.maximum_items = grant.maximum_items.min(1);
                let mut nested = effect.nested(grant);
                let turn = decoder.advance_one(&request.source, &mut nested);
                if !turn.reconciled {
                    self.unreconciled = true;
                    return CanvasRasterConversionStep::Unreconciled(turn.progress, turn.work);
                }
                return match turn.result {
                    Ok(_) => CanvasRasterConversionStep::Pending(turn.progress),
                    Err(_) => { self.fault = Some("raster decode failed"); CanvasRasterConversionStep::Fault("raster decode failed", turn.progress) },
                };
            }
            let grant = effect.grant();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < std::mem::size_of::<semio_framework_pixels::RasterImage>() || effect.remaining_work_units().unwrap_or(0) == 0 { return CanvasRasterConversionStep::Pending(Default::default()) }
            if !matches!(effect.performed(1), Ok(true)) { self.fault = Some("raster result work refused"); return CanvasRasterConversionStep::Fault("raster result work refused", Default::default()) }
            return match decoder.take_result(grant) {
                Ok(Some((image, progress))) => { self.image = Some(semio_framework_value::retirement::controlled::ControlledRetirement::retain(image)); CanvasRasterConversionStep::Pending(progress) },
                Ok(None) => CanvasRasterConversionStep::Pending(Default::default()),
                Err(_) => { self.fault = Some("raster result handoff failed"); CanvasRasterConversionStep::Fault("raster result handoff failed", Default::default()) },
            };
        }
        let grant = effect.grant();
        let copy = std::mem::size_of::<semio_ui_prepared::PreparedRasterFinalize>() + std::mem::size_of::<semio_framework_pixels::RasterImage>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || effect.remaining_work_units().unwrap_or(0) == 0 { return CanvasRasterConversionStep::Pending(Default::default()) }
        let Some(image) = self.image.as_ref().and_then(|owner| owner.original()) else { self.fault = Some("raster image owner missing"); return CanvasRasterConversionStep::Fault("raster image owner missing", Default::default()) };
        let Some(reservation) = self.reservation.take() else { self.fault = Some("raster reservation owner missing"); return CanvasRasterConversionStep::Fault("raster reservation owner missing", Default::default()) };
        if !matches!(effect.performed(1), Ok(true)) { self.reservation = Some(reservation); self.fault = Some("raster claim work refused"); return CanvasRasterConversionStep::Fault("raster claim work refused", Default::default()) }
        let reservation = match reservation.try_claim_step(image.width, image.height) {
            semio_ui_prepared::PreparedRasterClaimStep::Ready(value) => value,
            semio_ui_prepared::PreparedRasterClaimStep::Pending(value) => { self.reservation = Some(value); return CanvasRasterConversionStep::Pending(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }) },
            semio_ui_prepared::PreparedRasterClaimStep::Rejected(value) => { self.rejected = Some(value); self.fault = Some("raster exact claim refused"); return CanvasRasterConversionStep::Fault("raster exact claim refused", semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }) },
        };
        let Some(image) = self.image.as_mut().and_then(|owner| owner.take_original()) else { self.reservation = Some(reservation); self.fault = Some("raster image transfer refused"); return CanvasRasterConversionStep::Fault("raster image transfer refused", Default::default()) };
        let finalizer = semio_ui_prepared::PreparedRasterFinalize::new(reservation, image.pixels, Vec::new(), image.width, image.height);
        self.identity = finalizer.identity();
        self.finalizer = Some(finalizer);
        CanvasRasterConversionStep::Pending(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }

    pub fn needs_preallocated_source(&self) -> bool {
        !self.cleaning && self.fault.is_none() && !self.unreconciled && self.initial_claimed && self.decoder.as_ref().and_then(|owner| owner.original()).is_some_and(|decoder| decoder.needs_preallocated_source())
    }

    pub fn preallocated_source_demand(&self, effect: &semio_framework_value::RetainedAllocationEffect<'_>) -> Option<(semio_framework_pixels::image_decoding::BinarySourceStorageRequest, semio_framework_value::RetirementDemand)> {
        if self.cleaning || self.fault.is_some() || self.unreconciled || !self.initial_claimed { return None }
        self.decoder.as_ref()?.original()?.preallocated_source_demand(self.frame_generation, effect)
    }

    pub fn install_preallocated_source(&mut self, storage: &mut Option<semio_framework_pixels::image_decoding::BinarySourceStorage>, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        if self.cleaning || self.fault.is_some() || self.unreconciled || !self.initial_claimed { return Ok(None) }
        let Some(decoder) = self.decoder.as_mut().and_then(|owner| owner.original_mut()) else { return Ok(None) };
        decoder.install_preallocated_source(self.frame_generation, storage, effect).map_err(|_| semio_framework_value::ValueError::invariant("canvas source storage handoff refused"))
    }

    pub fn next_decode_turn_quote(&self) -> Result<Option<(semio_framework_value::RetirementDemand, u64)>, semio_framework_value::ValueError> {
        if self.cleaning || self.fault.is_some() || self.unreconciled || !self.initial_claimed || self.image.is_some() || self.finalizer.is_some() { return Ok(None) }
        let Some(decoder) = self.decoder.as_ref().and_then(|owner| owner.original()) else { return Err(semio_framework_value::ValueError::invariant("canvas decoder owner missing")) };
        if decoder.progress().done { return Ok(None) }
        let copy_bytes = decoder.next_copy_byte_demand().map_err(|_| semio_framework_value::ValueError::invariant("canvas decoder copy quote refused"))?;
        let capacity_bytes = decoder.next_capacity_byte_demand().map_err(|_| semio_framework_value::ValueError::invariant("canvas decoder capacity quote refused"))?;
        let depth = decoder.next_depth_demand().map_err(|_| semio_framework_value::ValueError::invariant("canvas decoder depth quote refused"))?;
        let work = decoder.next_canvas_work_demand().map_err(|_| semio_framework_value::ValueError::invariant("canvas decoder work quote refused"))?;
        Ok(Some((semio_framework_value::RetirementDemand { copy_bytes, capacity_bytes, release_bytes: 0, depth }, work)))
    }

    pub fn is_unreconciled(&self) -> bool { self.unreconciled }

    pub fn begin_close(&mut self) {
        if self.closing { return }
        self.closing = true;
        self.cleaning = true;
        if self.unreconciled { return }
        if let Some(owner) = self.decoder.as_mut() {
            if owner.original_is_untouched() { if let Some(decoder) = owner.original_mut() { decoder.cancel(); } }
        }
        if self.rejected.is_none() { if let Some(reservation) = self.reservation.take() { self.rejected = Some(reservation.reject("private raster conversion cancelled", Vec::new())); } }
        if let Some(finalizer) = self.finalizer.as_mut() { finalizer.begin_close(); }
    }

    pub fn decoder_retirement(&mut self) -> Option<&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pixels::image_decoding::ImageDecodeJob>> {
        if !self.cleaning || self.unreconciled { return None }
        self.decoder.as_mut()
    }

    pub fn image_retirement(&mut self) -> Option<&mut semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_pixels::RasterImage>> {
        if !self.cleaning || self.unreconciled { return None }
        self.image.as_mut()
    }

    pub fn request_retirement(&mut self) -> Option<&mut semio_framework_value::retirement::controlled::ControlledRetirement<CanvasRasterRequest>> {
        if !self.cleaning || self.unreconciled || self.decoder.as_ref().is_some_and(|owner| !owner.terminal_is_empty()) { return None }
        Some(&mut self.request)
    }

    pub fn rejected(&mut self) -> Option<&mut semio_ui_prepared::PreparedRasterRejected> { if self.cleaning && !self.unreconciled { self.rejected.as_mut() } else { None } }
    pub fn finalizer(&mut self) -> Option<&mut semio_ui_prepared::PreparedRasterFinalize> { if self.cleaning && !self.unreconciled { self.finalizer.as_mut() } else { None } }

    pub fn terminal_is_empty(&self) -> bool {
        self.cleaning && !self.unreconciled && self.request.terminal_is_empty()
            && self.decoder.as_ref().is_none_or(|owner| owner.terminal_is_empty())
            && self.image.as_ref().is_none_or(|owner| owner.terminal_is_empty())
            && self.reservation.is_none()
            && self.rejected.as_ref().is_none_or(|owner| owner.terminal_is_empty())
            && self.finalizer.as_ref().is_none_or(|owner| owner.terminal_is_empty())
    }

    pub fn reap(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> Option<semio_framework_value::RetainedCloneProgress> {
        if !self.terminal_is_empty() { return None }
        let copy = std::mem::size_of_val(&self.decoder) + std::mem::size_of_val(&self.image) + std::mem::size_of_val(&self.rejected) + std::mem::size_of_val(&self.finalizer);
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy { return None }
        self.decoder = None;
        self.image = None;
        self.rejected = None;
        self.finalizer = None;
        Some(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })
    }

    pub fn take_ready(&mut self, frame_generation: u64, grant: semio_framework_value::RetainedCloneGrant) -> Option<(semio_ui_prepared::PreparedRasterProducer, semio_framework_value::RetainedCloneProgress)> {
        if !self.cleaning || self.closing || self.unreconciled || self.fault.is_some() || self.frame_generation != frame_generation || !self.request.terminal_is_empty() || self.decoder.as_ref().is_some_and(|owner| !owner.terminal_is_empty()) || self.image.as_ref().is_some_and(|owner| !owner.terminal_is_empty()) || self.reservation.is_some() || self.rejected.is_some() { return None }
        self.finalizer.as_mut()?.take_result(self.identity?, grant)
    }
}
