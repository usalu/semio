//! 🧾 Retains the exact issued Work records while a caller resumes settlement.
use semio_framework_value_control_contract::{OriginalWork,OriginalWorkActionIdentity,OriginalWorkActionProof,OriginalWorkPartialOutcome,OriginalWorkPerformedReceipt};
use semio_framework_value_retained_clone::ValueError;

/// 🧾 Owns an issued action and every subsequent settlement record.
pub struct OriginalIssuedWorkCursor {
    action: Option<OriginalWorkActionIdentity>,
    receipt: Option<OriginalWorkPerformedReceipt>,
    partial: Option<OriginalWorkPartialOutcome>,
    proof: Option<OriginalWorkActionProof>,
    performed: Option<u128>,
    committed: Option<bool>,
}

impl OriginalIssuedWorkCursor {
    /// 📦 Captures the already issued record without replacing its Work authority.
    pub fn new(action: Option<OriginalWorkActionIdentity>, receipt: Option<OriginalWorkPerformedReceipt>) -> Self {
        Self { action, receipt, partial: None, proof: None, performed: None, committed: None }
    }

    /// 📥 Installs a genuine performed receipt in the exact issuing Work action.
    pub fn claim(&mut self, work: &mut OriginalWork<'_>) -> Result<(), ValueError> {
        if self.performed.is_none() {
            let receipt = self.receipt.as_ref().ok_or_else(|| ValueError::invariant("original performed receipt absent"))?;
            self.performed = Some(semio_framework_value_control_contract::OriginalWorkSink::observed_work(receipt));
        }
        if self.receipt.is_some() { work.claim_performed_for_action(self.action, &mut self.receipt)?; }
        Ok(())
    }

    /// 🧮 Resumes settlement without discarding the action, partial outcome or proof on refusal.
    pub fn settle(&mut self, work: &mut OriginalWork<'_>) -> Result<bool, ValueError> {
        self.claim(work)?;
        let performed = self.performed.ok_or_else(|| ValueError::invariant("original performed work absent"))?;
        if self.committed.is_none() {
            if self.partial.is_none() && !work.settle_partial_for_action_into(self.action, &mut self.partial)? { return Ok(false); }
            let partial = self.partial.as_ref().ok_or_else(|| ValueError::invariant("original partial receipt absent"))?;
            if partial.total() != performed || partial.source_refusal().is_some() || !partial.admitted() { return Err(ValueError::invariant("original partial receipt refused")); }
            self.committed = Some(work.commit_for_action(performed, self.action, &mut self.proof)?);
        }
        if self.committed != Some(true) { return Err(ValueError::invariant("original work exceeded its grant")); }
        work.finish_for_action(&mut self.proof, &mut self.action)?;
        Ok(true)
    }
}

#[cfg(feature="testkit")]
pub fn fixture(source: super::OriginalSourceTurnIdentity) -> Result<(), ValueError> {
    use semio_framework_value_control_contract::{OriginalWorkAuthority, OriginalWorkSink};
    let fuel=8; let mut ready=||true;
    let mut authority=OriginalWorkAuthority::new(semio_framework_job_receiving::OriginalJobWorkDriver);
    authority.with_loan(&mut semio_framework_job_receiving::OriginalJobWorkRecipient::new(&fuel,&mut ready).with_source(Some(source)), |loan| {
        let mut loan=loan.reborrow(); let mut work=OriginalWork::empty(); work.recipient=Some(&mut loan);
        let mut action=None; assert_eq!(work.prepare_for_action(1,&mut action)?,Some(true));
        let mut receipt=None; work.issue_performed_for_action(action,&mut receipt)?;
        assert!(receipt.as_mut().unwrap().performed(1)?);
        let mut cursor=OriginalIssuedWorkCursor::new(action,receipt);
        let mut foreign=OriginalWork::empty(); assert!(cursor.claim(&mut foreign).is_err());
        assert!(cursor.receipt.is_some()); assert!(cursor.settle(&mut work)?);
        assert!(cursor.receipt.is_none() && cursor.action.is_none() && cursor.proof.is_none());
        Ok::<(),ValueError>(())
    })??;
    assert!(!authority.has_live_actions()); Ok(())
}
