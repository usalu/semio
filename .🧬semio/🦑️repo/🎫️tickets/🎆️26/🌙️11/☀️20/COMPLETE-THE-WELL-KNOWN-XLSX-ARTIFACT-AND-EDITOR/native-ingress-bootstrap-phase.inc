/// 🚦 Next bootstrap action inferred from its resident child and handoff slots.
pub enum BootstrapPhase {
    Admit, Receive, Settle(BirthSettlementPlan), Finish, Transfer, Handback, Retire,
}

impl<A: ArtifactApp> BootstrapOwner<A> {
    /// 📭 Reports an empty bootstrap before admission or after controlled retirement.
    pub fn terminal_is_empty(self: Pin<&Self>) -> bool {
        let this = self.get_ref();
        this.authority.is_none() && this.producer.is_none() && this.result.is_none() && this.failure.is_none()
            && !this.settlement.has_started() && this.child.terminal_is_empty() && this.child.effect.has_no_retained_custody()
    }

    /// 🧭 Names the next bootstrap operation without consuming any original receipts.
    pub fn phase(self: Pin<&Self>, context: &BirthContext<'_, A>) -> Result<BootstrapPhase, ValueError> {
        let this = self.get_ref();
        if this.producer.is_some() {
            return Ok(if this.result.is_some() { BootstrapPhase::Handback } else { BootstrapPhase::Retire });
        }
        let Some(authority) = this.authority.as_ref() else { return Ok(BootstrapPhase::Admit); };
        if this.result.is_some() { return Ok(BootstrapPhase::Transfer); }
        if let Some(plan) = this.settlement.plan(context, &this.child, authority, &this.failure)? {
            return Ok(BootstrapPhase::Settle(plan));
        }
        if this.settlement.has_started() && this.child.terminal_is_empty() && this.child.effect.has_no_retained_custody() {
            return Ok(BootstrapPhase::Finish);
        }
        Ok(BootstrapPhase::Receive)
    }
}
