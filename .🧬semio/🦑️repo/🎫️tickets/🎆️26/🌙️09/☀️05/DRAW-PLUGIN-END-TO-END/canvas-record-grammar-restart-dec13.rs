
    /// 🔗 Binds a completed, drained grammar owner to the next span of its source.
    pub fn restart(&mut self, span: CanvasRecordSpan, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<RetainedCloneProgress>, ValueError>
    {
        if !self.terminal || self.transferred || self.retains_value() || self.retains_error() {
            return Err(ValueError::invariant("Canvas grammar restart requires a delivered record"));
        }
        let bytes = size_of::<CanvasRecordSpan>() + size_of::<bool>();
        let outer = effect.grant();
        let Some(copy) = outer.maximum_copy_bytes.checked_sub(bytes) else { return Ok(None); };
        let grant = semio_framework_job::RetainedCloneGrant { maximum_copy_bytes: copy, ..outer };
        let Some(mut progress) = self.parser.restart_completed(&mut effect.nested(grant))? else { return Ok(None); };
        self.span = span;
        self.terminal = false;
        progress.copied_bytes += bytes;
        Ok(Some(progress))
    }
