    pub fn needs_preallocated_source(&self) -> bool {
        self.check().is_ok() && matches!(self.phase, "header" | "validate" | "decode") && self.source.needs_preallocated_source()
    }

    /// 🧺 Quotes the stable binary source backing that can arrive from an off-frame producer.
    pub fn preallocated_source_demand(&self, frame_generation: u64, effect: &RetainedAllocationEffect<'_>) -> Option<(semio_framework_io_binary_source::BinarySourceStorageRequest, semio_framework_value::RetirementDemand)> {
        if self.check().is_err() || !matches!(self.phase, "header" | "validate" | "decode") { return None }
        self.source.preallocated_source_demand(frame_generation, effect)
    }

    /// 📥 Transfers the original paid binary backing without creating another allocation.
    pub fn install_preallocated_source(&mut self, frame_generation: u64, buffer: &mut Option<semio_framework_io_binary_source::BinarySourceStorage>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ImageDecodeError> {
        if self.check().is_err() || !matches!(self.phase, "header" | "validate" | "decode") { return Ok(None) }
        self.source.install_preallocated_source(frame_generation, buffer, effect).map_err(|_| ImageDecodeError::Invalid("Encoded image source backing handoff refused"))
    }
