use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect};
use semio_framework_value::retained_clone::{OriginalEffectReply, OriginalEffectReplyComplete, RetainedClone, RetainedCloneCursor, RetainedCloneSelection, RetainedCloneStep};

/// 🧬 Owns a real XmlNode clone cursor bound to one original projected source.
pub struct ArrayOriginalClone {
    cursor: <XmlNode as RetainedClone>::Cursor,
    identity: (u64, usize, usize, usize),
    closing: bool,
}

impl ArrayOriginalClone {
    /// 🪡 Seeds the actual XML clone cursor from the verified retained projection.
    pub fn from_projection(source: RetainedCloneRef<'_, XmlNode>) -> Self {
        Self { cursor: XmlNode::retained_clone_cursor(), identity: source.reference_identity(), closing: false }
    }

    fn check(&self, source: RetainedCloneRef<'_, XmlNode>) -> Result<(), ValueError> {
        if self.identity != source.reference_identity() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone source changed")); }
        Ok(())
    }

    /// 📏 Quotes the real child cursor's next clone operation against the same source.
    pub fn selection(&self, source: RetainedCloneRef<'_, XmlNode>, body: usize, work: u64) -> Result<RetainedCloneSelection, ValueError> {
        self.check(source)?;
        if self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone is closing")); }
        self.cursor.advance_selection(source, body, work)
    }

    /// ⏭ Lends the original effect and reply to one real clone advance or recovery.
    pub fn advance_into<'r>(&mut self, source: RetainedCloneRef<'_, XmlNode>, body: usize, work: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check(source)?;
        if self.closing && !recover { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone is closing")); }
        if recover { self.cursor.recover_advance_into(source, body, work, effect, reply) } else { self.cursor.advance_into(source, body, work, effect, reply) }
    }

    /// 📤 Quotes transfer of the finished original node to the inverse owner.
    pub fn take_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if self.closing || !self.cursor.output_ready() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone is not ready")); }
        Ok((self.cursor.take_demand()?, self.cursor.take_work_demand()?))
    }

    /// 📨 Transfers into a caller-owned slot, or recovers the same pending transfer.
    pub fn take_into<'r>(&mut self, output: &mut Option<XmlNode>, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, ValueError>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, ValueError>, ValueError> {
        if self.closing && !recover { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone is closing")); }
        if recover { self.cursor.recover_take(output, effect, reply) } else { self.cursor.take(output, effect, reply) }
    }

    /// 🛑 Forbids new advance and take turns while outstanding callbacks settle.
    pub fn cancel(&mut self) { self.closing = true; }

    /// 📏 Quotes the real cursor close-start before any close effect.
    pub fn begin_close_quote(&self) -> Result<(RetirementDemand, u64), ValueError> {
        if !self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone has not been cancelled")); }
        Ok((self.cursor.begin_close_demand()?, self.cursor.begin_close_work_demand()?))
    }

    /// 🚦 Lends the actual funded close-start or recovery reply to the XML cursor.
    pub fn begin_close_into<'r>(&mut self, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        if !self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone has not been cancelled")); }
        if recover { self.cursor.recover_begin_close_into(effect, reply) } else { self.cursor.begin_close_into(effect, reply) }
    }

    /// ♻ Quotes a bound close turn while the genuine projected source is still live.
    pub fn close_quote(&self, source: RetainedCloneRef<'_, XmlNode>, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        self.check(source)?;
        if !self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone has not been cancelled")); }
        Ok((self.cursor.close_bound_demands(source, body)?, self.cursor.close_bound_work_demand(source, body)?))
    }

    /// 🪢 Returns the bound source alias under the real clone cursor's close producer.
    pub fn close_into<'r>(&mut self, source: RetainedCloneRef<'_, XmlNode>, body: usize, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>, recover: bool) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        self.check(source)?;
        if !self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array original clone has not been cancelled")); }
        if recover { self.cursor.recover_close_bound_into(source, body, effect, reply) } else { self.cursor.close_bound_into(source, body, effect, reply) }
    }

    /// ✅ Reports only the underlying cursor's terminal state.
    pub fn terminal_is_empty(&self) -> bool { self.cursor.terminal_is_empty() }
}

