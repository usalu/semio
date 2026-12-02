use semio_framework_value::retained_clone::{OriginalEffectCallbackMode, OriginalEffectInvocationIdentity};

type ArrayCloneRoute = (OriginalEffectInvocationIdentity, (u64, usize, usize, usize), usize, u64, RetainedCloneGrant);

/// 🧷 Keeps the outstanding original XML clone advance until its reply is deposited.
pub struct ArrayCloneAdvance {
    clone: ArrayOriginalClone,
    pending: Option<ArrayCloneRoute>,
}

impl ArrayCloneAdvance {
    /// 🪡 Wraps the source-bound real XML clone cursor.
    pub fn new(clone: ArrayOriginalClone) -> Self { Self { clone, pending: None } }

    /// 🛑 Forbids new clone work but preserves a pending invocation for recovery.
    pub fn cancel(&mut self) { self.clone.cancel(); }

    /// 🔒 Borrows the clone for take or close only when no advance reply remains pending.
    pub fn idle_clone(&mut self) -> Option<&mut ArrayOriginalClone> {
        if self.pending.is_some() { None } else { Some(&mut self.clone) }
    }

    /// 📨 Forwards a receive or its exact recovery using the framework reply scope.
    pub fn advance_into<'r>(&mut self, source: RetainedCloneRef<'_, XmlNode>, body: usize, work: u64, effect: &mut RetainedAllocationEffect<'_>, reply: OriginalEffectReply<'r, RetainedCloneStep, OriginalRetirementFailure>) -> Result<OriginalEffectReplyComplete<'r, RetainedCloneStep, OriginalRetirementFailure>, ValueError> {
        let invocation = effect.invocation().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "array clone requires its original invocation"))?;
        let recover = match invocation.mode() {
            OriginalEffectCallbackMode::Receive if self.pending.is_none() => false,
            OriginalEffectCallbackMode::Recover if self.pending.is_some() => true,
            _ => return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "array clone invocation mode changed")),
        };
        let key = (invocation.identity(), source.reference_identity(), body, work, effect.grant());
        let state = self;
        let mut scope = reply.scope(&mut state.pending, key)?;
        let done = state.clone.advance_into(source, body, work, effect, scope.borrow()?, recover)?;
        drop(done);
        Ok(scope.forwarded())
    }
}

