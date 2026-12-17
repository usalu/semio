
    /// 🔁 Restarts a fully delivered grammar cursor while keeping any empty reserved pages.
    pub fn restart_completed(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>)
        -> Result<Option<RetainedCloneProgress>, ValueError>
    {
        if !self.complete || !self.frames.is_empty() || self.lexeme.is_some() || self.pending.is_some()
            || self.result.is_some() || !self.retired.is_empty() || self.obsolete.is_some()
        {
            return Err(ValueError::invariant("JSON restart requires delivery of the completed root"));
        }
        let bytes = 2 * size_of::<usize>() + size_of::<bool>() + size_of::<u64>() + size_of::<RetainedCloneProgress>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || !effect.performed(1)? {
            return Ok(None);
        }
        self.position = 0;
        self.validated_position = 0;
        self.complete = false;
        self.normal_step_progress = Default::default();
        self.normal_step_work = 0;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }
