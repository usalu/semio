/// 🧩 Owns one stable Canvas request and its original stepped decoder.
pub struct CanvasRasterDecodeTurn {
    request: CanvasRasterRequest,
    reservation: Option<semio_ui_prepared::PreparedRasterReservation>,
    decoder: Option<semio_framework_pixels::image_decoding::ImageDecodeJob>,
    image: Option<semio_framework_pixels::RasterImage>,
    producer: Option<semio_ui_prepared::PreparedRasterProducer>,
    returned_key: Option<String>,
    finalizing: bool,
    rejected: Option<semio_ui_prepared::PreparedRasterRejected>,
    fault: Option<&'static str>,
}

/// 🚥 One bounded decode transition or a retained refusal.
pub enum CanvasRasterDecodeStep {
    Pending,
    Ready,
    NeedsFinalization,
    Fault(&'static str),
}

impl CanvasRasterDecodeTurn {
    pub fn new(request: CanvasRasterRequest) -> Self {
        let mut owner = Self { request, reservation: None, decoder: None, image: None, producer: None, returned_key: None, finalizing: false, rejected: None, fault: None };
        let key = std::mem::take(&mut owner.request.key);
        let reservation = match semio_ui_prepared::PreparedRasterReservation::try_reserve_source(key, owner.request.source.len()) {
            Ok(value) => value,
            Err(value) => { owner.rejected = Some(value); owner.fault = Some("raster source credits refused"); return owner }
        };
        let reservation = match reservation.claim(512, 512) {
            Ok(value) => value,
            Err(value) => { owner.rejected = Some(value); owner.fault = Some("raster pixel credits refused"); return owner }
        };
        owner.reservation = Some(reservation);
        let mime = if owner.request.source.starts_with("data:image/png;") { "image/png" } else if owner.request.source.starts_with("data:image/jpeg;") { "image/jpeg" } else { owner.fault = Some("unsupported raster data URL"); return owner };
        let input = semio_framework_pixels::image_decoding::ImageDecodeInput { mime, data: &owner.request.source, max_source_bytes: RASTER_UPLOAD_BYTE_CAPACITY, max_bytes: RASTER_UPLOAD_BYTE_CAPACITY, max_pixels: RASTER_UPLOAD_BYTE_CAPACITY / 4, max_chunks: 4096 };
        match semio_framework_pixels::image_decoding::ImageDecodeJob::new(input) {
            Ok(decoder) => owner.decoder = Some(decoder),
            Err(_) => owner.fault = Some("raster decoder admission refused"),
        }
        owner
    }

    pub fn step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> (CanvasRasterDecodeStep, semio_framework_value::RetainedCloneProgress) {
        if let Some(fault) = self.fault { return (CanvasRasterDecodeStep::Fault(fault), Default::default()) }
        if self.producer.is_some() { return (CanvasRasterDecodeStep::Ready, Default::default()) }
        if let Some(decoder) = self.decoder.as_mut() {
            if self.image.is_none() {
                if !decoder.progress().done {
                    return match decoder.advance(&self.request.source, effect) {
                        Ok((_, progress)) => (CanvasRasterDecodeStep::Pending, progress),
                        Err(_) => { self.fault = Some("raster decode failed"); (CanvasRasterDecodeStep::Fault("raster decode failed"), Default::default()) }
                    };
                }
                return match decoder.take_result(effect.grant()) {
                    Ok(Some((image, progress))) => { self.image = Some(image); (CanvasRasterDecodeStep::Pending, progress) },
                    Ok(None) => (CanvasRasterDecodeStep::Pending, Default::default()),
                    Err(_) => { self.fault = Some("raster result handoff failed"); (CanvasRasterDecodeStep::Fault("raster result handoff failed"), Default::default()) }
                };
            }
        }
        if self.finalizing { return (CanvasRasterDecodeStep::Pending, Default::default()) }
        if self.image.is_some() && self.reservation.is_some() { return (CanvasRasterDecodeStep::NeedsFinalization, Default::default()) }
        self.fault = Some("raster finalization owner missing");
        (CanvasRasterDecodeStep::Fault("raster finalization owner missing"), Default::default())
    }

    pub fn take_finalization(&mut self, grant: semio_framework_value::RetainedCloneGrant) -> Option<CanvasRasterFinalization> {
        let copy = std::mem::size_of::<semio_ui_prepared::PreparedRasterReservation>() + std::mem::size_of::<semio_framework_pixels::RasterImage>();
        if self.fault.is_some() || self.finalizing || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || self.image.is_none() || self.reservation.is_none() { return None }
        let image = self.image.take()?;
        let reservation = self.reservation.take()?;
        self.finalizing = true;
        Some(CanvasRasterFinalization { reservation, image })
    }

    pub fn receive_finalization(&mut self, result: Result<(semio_ui_prepared::PreparedRasterProducer, String), semio_ui_prepared::PreparedRasterRejected>) -> Result<(), Result<(semio_ui_prepared::PreparedRasterProducer, String), semio_ui_prepared::PreparedRasterRejected>> {
        if !self.finalizing || self.fault.is_some() { return Err(result) }
        if let Ok((producer, key)) = &result {
            let expected = key.strip_prefix("canvas-image:").and_then(|tail| tail.strip_prefix(self.request.surface_id.as_str())).and_then(|tail| tail.strip_prefix(':')) == Some(self.request.layer_id.as_str());
            if !expected || producer.key() != key { return Err(result) }
        }
        self.finalizing = false;
        match result {
            Ok((producer, key)) => { self.producer = Some(producer); self.returned_key = Some(key); },
            Err(value) => { self.rejected = Some(value); self.fault = Some("raster producer finalization refused"); },
        }
        Ok(())
    }

    pub fn take_producer(&mut self) -> Option<semio_ui_prepared::PreparedRasterProducer> { self.producer.take() }

    pub fn cancel(&mut self) {
        if let Some(decoder) = self.decoder.as_mut() { decoder.cancel(); }
        if self.rejected.is_none() {
            if let Some(reservation) = self.reservation.take() { self.rejected = Some(reservation.reject("private raster conversion cancelled", Vec::new())); }
        }
        self.fault = Some("private raster conversion cancelled");
    }
}

/// 📦 Retains exact ownership until a funded finalization returns a producer or refusal.
pub struct CanvasRasterFinalization {
    pub reservation: semio_ui_prepared::PreparedRasterReservation,
    pub image: semio_framework_pixels::RasterImage,
}
