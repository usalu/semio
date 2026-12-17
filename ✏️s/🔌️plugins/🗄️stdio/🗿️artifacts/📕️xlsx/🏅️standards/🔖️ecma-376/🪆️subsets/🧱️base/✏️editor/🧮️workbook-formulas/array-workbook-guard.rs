//! 🔍 Bounded workbook formula guard for direct array-cache publication.

use super::{
    owned_formula_presence::{FormulaPresenceStep, NoFormulaCertificate, OwnedFormulaPresence},
    owned_workbook::OwnedWorkbookDiscovery,
};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_workbook_source::insertion_revision::InsertionRevisionOutput;
use std::sync::Arc;

/// 🚦 Reports the safe direct-cache route or the need for general recalculation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayWorkbookGuardStep { Pending, Clear, FormulaPresent }

/// 📦 Owns formula discovery and returns the original proof and snapshot alias to the next stage.
#[derive(Default)]
pub struct ArrayWorkbookGuard {
    workbook: Option<OwnedWorkbookDiscovery>,
    presence: Option<OwnedFormulaPresence>,
    certificate: Option<NoFormulaCertificate>,
    formula_present: bool,
}

impl ArrayWorkbookGuard {
    /// 📏 Quotes the next scan, proof issue, or original parent return.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(presence) = &self.presence {
            if self.certificate.is_some() || self.formula_present { return Ok(presence.close_demand()); }
            return if presence.is_absent() { Ok(OwnedFormulaPresence::certify_demand()) } else { presence.demand() };
        }
        Ok(if self.certificate.is_some() || self.formula_present { RetirementDemand::default() }
            else if self.workbook.is_some() { OwnedFormulaPresence::receive_demand() }
            else { OwnedWorkbookDiscovery::receive_demand() })
    }

    /// ⏭ Performs one paid scan or returns the original parents with the result.
    pub fn advance(&mut self, proof: &mut Option<InsertionRevisionOutput>, owner: &mut Option<Arc<XlsxSnapshot>>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<ArrayWorkbookGuardStep, OriginalTurnFailure> {
        use ArrayWorkbookGuardStep as Step;
        if let Some(presence) = &mut self.presence {
            if self.certificate.is_some() || self.formula_present {
                cx.with_original_retirement(|cx| OwnedFormulaPresence::close(&mut self.presence, proof, owner, cx))?;
            } else if presence.is_absent() {
                presence.certify(&mut self.certificate, cx)?;
            } else if presence.advance(cx)? == FormulaPresenceStep::Present {
                self.formula_present = true;
            }
        } else if self.certificate.is_some() {
            return Ok(Step::Clear);
        } else if self.formula_present {
            return Ok(Step::FormulaPresent);
        } else if self.workbook.is_some() {
            OwnedFormulaPresence::receive(&mut self.workbook, &mut self.presence, cx)?;
        } else {
            OwnedWorkbookDiscovery::receive(proof, owner, generation, revision, &mut self.workbook, cx)?;
        }
        Ok(Step::Pending)
    }

    /// 🔐 Borrows the certificate after its original parents have returned.
    pub fn certificate(&self) -> Option<&NoFormulaCertificate> {
        if self.presence.is_none() { self.certificate.as_ref() } else { None }
    }

    /// 📉 Quotes the next stale-safe retirement action.
    pub fn close_demand(&self) -> RetirementDemand {
        if let Some(presence) = &self.presence { return presence.close_demand(); }
        if let Some(workbook) = &self.workbook { return workbook.close_demand(); }
        if self.certificate.is_some() { return NoFormulaCertificate::retire_demand(); }
        RetirementDemand::default()
    }

    /// ♻️ Returns a partially scanned workbook or the completed proof on its original Source.
    pub fn close(&mut self, proof: &mut Option<InsertionRevisionOutput>, owner: &mut Option<Arc<XlsxSnapshot>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.presence.is_some() { OwnedFormulaPresence::close(&mut self.presence, proof, owner, cx)?; }
        else if self.workbook.is_some() { OwnedWorkbookDiscovery::close(&mut self.workbook, proof, owner, cx)?; }
        else if self.certificate.is_some() {
            let proof = proof.as_ref().ok_or_else(|| ValueError::invariant("array workbook guard needs the original insertion proof"))?;
            NoFormulaCertificate::retire(&mut self.certificate, proof, cx)?;
        }
        Ok(self.is_empty())
    }

    /// ✅ Reports complete return of the guard's source owners.
    pub fn is_empty(&self) -> bool {
        self.workbook.is_none() && self.presence.is_none() && self.certificate.is_none()
    }
}
