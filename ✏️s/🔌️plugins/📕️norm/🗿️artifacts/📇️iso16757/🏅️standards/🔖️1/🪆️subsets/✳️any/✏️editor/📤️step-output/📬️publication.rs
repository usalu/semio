//! 📬️ Shared original-source claimed download publication and retirement.
use super::*;
use semio_framework_job::OriginalCallerSourceLoan;
use semio_plugin::{ArtifactToolCompletion, EditorApp, app::OriginalDownloadCustody};
use std::mem::size_of;

type App = EditorApp<crate::Iso16757PlayApp>;

/// 🧺 Owns every in-flight loan and custody until publication or controlled retirement.
#[derive(Default)]
pub(crate) struct DownloadPublication {
    loan: Option<OriginalCallerSourceLoan>,
    download: Option<ArtifactDownloadOutput>,
    staged: Option<OriginalDownloadCustody>,
    joined: Option<OriginalDownloadCustody>,
    ready: Option<OriginalDownloadCustody>,
    published: bool,
    returned_claim: bool,
}

fn header<T>() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<T>(), depth: 1, ..Default::default() } }

impl DownloadPublication {
    fn custody(&self) -> Option<&OriginalDownloadCustody> { self.ready.as_ref().or(self.joined.as_ref()).or(self.staged.as_ref()) }
    fn custody_slot(&mut self) -> &mut Option<OriginalDownloadCustody> {
        if self.ready.is_some() { &mut self.ready } else if self.joined.is_some() { &mut self.joined } else { &mut self.staged }
    }
    /// 📏️ Quotes the next loan or custody transfer without consuming it.
    pub(crate) fn next_demand(&self, handoff: &DownloadOutputHandoff, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.loan.is_none() && self.download.is_none() && self.custody().is_none() && !self.published {
            return Ok(semio_framework_job::OriginalCallerSourceParent::loan_frame_admission_demand());
        }
        handoff.publication_demand(self.download.is_some(), self.staged.is_some(), self.joined.as_ref(), self.ready.is_some(), body)
    }
    /// ⏭️ Advances one original loan, custody, claim, or completion handoff.
    pub(crate) fn advance(&mut self, handoff: &mut DownloadOutputHandoff, completion: &ArtifactToolCompletion<App>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.loan.is_none() && self.download.is_none() && self.custody().is_none() && !self.published {
            cx.original_source_parent()?.admit_loan(&mut self.loan, cx)?;
            return Ok(false);
        }
        handoff.publish_claimed_completion(&mut self.loan, &mut self.download, &mut self.staged, &mut self.joined, &mut self.ready, completion, &mut self.published, cx)
    }
    /// ✅️ Reports whether no publication owner remains locally.
    pub(crate) fn terminal_is_empty(&self) -> bool { self.loan.is_none() && self.download.is_none() && self.custody().is_none() }
    /// 📏️ Quotes rollback and retirement of the current original owner.
    pub(crate) fn close_demands(&self, handoff: Option<&DownloadOutputHandoff>, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(demand) = handoff.and_then(DownloadOutputHandoff::rollback_claim_demand) { return Ok(demand); }
        if self.download.is_some() { return Ok(header::<(OriginalDownloadCustody, Option<ArtifactDownloadOutput>, Option<OriginalCallerSourceLoan>)>()); }
        if let Some(custody) = self.custody() {
            if custody.terminal_is_empty() { return Ok(header::<Option<OriginalDownloadCustody>>()); }
            return if custody.has_claim() { custody.claim_return_demand(body) } else { custody.close_demand(body) };
        }
        if let Some(loan) = &self.loan { return Ok(if loan.terminal_is_empty() { header::<Option<OriginalCallerSourceLoan>>() } else { loan.retirement_demands() }); }
        if let Some(handoff) = handoff { if !handoff.terminal_is_empty() { return handoff.close_demands(body); } }
        Ok(RetirementDemand::default())
    }
    /// 🧹️ Retires one owner or returns one in-flight claim under the original Source.
    pub(crate) fn advance_close(&mut self, mut handoff: Option<&mut DownloadOutputHandoff>, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if let Some(owner) = handoff.as_deref_mut() {
            if owner.rollback_claim_demand().is_some() { owner.rollback_claim(self.joined.as_mut(), cx)?; return Ok(()); }
        }
        if self.download.is_some() {
            OriginalDownloadCustody::admit_close(&mut self.download, &mut self.loan, &mut self.staged, cx)?;
        } else if self.custody().is_some() {
            let returned = self.returned_claim;
            let custody = self.custody_slot().as_mut().expect("active download custody");
            if custody.terminal_is_empty() {
                let bytes = size_of::<Option<OriginalDownloadCustody>>();
                if cx.charge_retirement_retained_item(bytes, 0, 0)? { self.custody_slot().take(); self.returned_claim = false; }
            } else {
                custody.begin_close();
                if custody.has_claim() {
                    if returned { custody.retire_reserved_download(cx)?; } else { self.returned_claim = custody.return_claim_to_source(cx)?; }
                } else { custody.close_step(cx)?; }
            }
        } else if let Some(loan) = &mut self.loan {
            if loan.terminal_is_empty() {
                let bytes = size_of::<Option<OriginalCallerSourceLoan>>();
                if cx.charge_retirement_retained_item(bytes, 0, 0)? { self.loan.take(); }
            } else { loan.close_step(cx.original_source_parent()?, cx)?; }
        } else if let Some(owner) = handoff { if !owner.terminal_is_empty() { owner.close_step(cx)?; } }
        Ok(())
    }
}
