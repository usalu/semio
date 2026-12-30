//! 🔁️ Connects funded operand intake to complete staged Boolean output.

use super::{SolidCut, SolidCutInput, SolidCutStaging};
use super::super::{cut_plan::CutPair, model::{IconSvgModel, triangles::FundedTriangles}};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};

/// 🔁️ Owns one planned pair until its output and intermediate owners are transferred.
pub(super) struct SolidCutFlow {
    pair: CutPair,
    input: Option<SolidCutInput>,
    cut: Option<SolidCut>,
    staging: SolidCutStaging,
    ready: bool,
    cancelled: bool,
    receipt: RetainedCloneProgress,
}

impl SolidCutFlow {
    /// 🎫️ Selects the current ranges of a planned pair without changing the model.
    pub fn new(model: &IconSvgModel, pair: CutPair, limit: usize) -> Result<Self, String> {
        let stock = model.source_triangle_range(pair.stock).ok_or("missing stock range")?;
        let cutter = model.source_triangle_range(pair.cutter).ok_or("missing cutter range")?;
        let input = SolidCutInput::new(model, [(stock.start, stock.end), (cutter.start, cutter.end)]).map_err(|error| format!("{error:?}"))?;
        Ok(Self { pair, input: Some(input), cut: None, staging: SolidCutStaging::new(limit)?, ready: false, cancelled: false, receipt: Default::default() })
    }

    /// 🎟️ Quotes the next intake, transfer, Boolean, or output-page event.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("cut flow receipt must be collected".into()); }
        if self.cancelled || self.ready { return Ok(Default::default()); }
        if let Some(cut) = &self.cut { return self.staging.demand(cut, copy); }
        let input = self.input.as_ref().ok_or("cut input was missing")?;
        if input.progress().0 == 2 { return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<SolidCut>(), depth: 1, ..Default::default() }); }
        input.demand(copy).map_err(|error| format!("{error:?}"))
    }

    /// 🧾️ Transfers the last physical receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Prevents publication and retains all owners for controlled retirement.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        if let Some(input) = &mut self.input { input.cancel(); }
        if let Some(cut) = &mut self.cut { self.staging.cancel(cut); }
    }

    /// 👣️ Advances one admitted event against the unchanged model.
    pub fn step(&mut self, model: &IconSvgModel, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        let demand = self.demand(effect.grant().maximum_copy_bytes)?;
        if self.cancelled { return Err("cut flow was cancelled".into()); }
        if self.ready { return Ok(true); }
        if let Some(cut) = &mut self.cut {
            let result = self.staging.step(cut, effect);
            self.receipt = self.staging.take_progress();
            self.ready = result?;
            return Ok(self.ready);
        }
        let input = self.input.as_mut().ok_or("cut input was missing")?;
        if input.progress().0 == 2 {
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
            self.cut = Some(input.take_cut().ok_or("cut input was already taken")?);
            self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        } else {
            let result = input.step(model, effect);
            self.receipt = input.take_progress();
            result.map_err(|error| format!("{error:?}"))?;
        }
        Ok(false)
    }

    /// 📦️ Transfers completed pages and intermediate owners for placement and retirement.
    pub fn take(&mut self) -> Option<(CutPair, FundedTriangles, SolidCutInput, SolidCut)> {
        if !self.ready || self.cancelled || self.receipt != Default::default() { return None; }
        Some((self.pair, self.staging.take_pages()?, self.input.take()?, self.cut.take()?))
    }

    /// 🧹️ Returns the retained intermediate owners and staging for cancellation retirement.
    pub fn into_owners(self) -> (Option<SolidCutInput>, Option<SolidCut>, SolidCutStaging) { (self.input, self.cut, self.staging) }
}
