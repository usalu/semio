    pub fn next_frame_raster_page_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.raster_producers.len().checked_add(self.uploads.len()).is_none_or(|items| items >= self.limits.max_upload_items) { return Err(ValueError::invariant("frame raster upload item credits exceeded")) }
        self.raster_producers.next_push_page_demand()
    }

    pub fn frame_raster_page_ready(&self) -> bool { self.raster_producers.next_push_page_ready() }

    pub fn prepare_frame_raster_page(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        self.next_frame_raster_page_demand()?;
        self.raster_producers.prepare_next_push_page(effect)
    }

    pub fn try_admit_preallocated_frame_raster_producer(&mut self, producer: PreparedRasterProducer) -> Result<(), (PreparedRasterProducer, &'static str)> {
        if !self.frame_raster_page_ready() { return Err((producer, "frame raster metadata page is not prepared")) }
        self.try_admit_frame_raster_producer(producer)
    }

