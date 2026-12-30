//! 🗺️ Bounded ordering of each cutter over each geometric subject.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::model::IconSvgModel;
use crate::request::IconRenderSourceRole;

/// 🪢️ The current stock and cutter source indexes in one merged model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutPair { pub stock: usize, pub cutter: usize }

/// 👣️ A bounded role read, pending cut, completion or cancellation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutPlanStep { Working, Pair(CutPair), Awaiting, Done, Cancelled }

/// 🗺️ Reads each source role once, then schedules cutters in source order over every subject.
/// Source identities and roles must remain fixed until this owner is retired.
pub struct SolidCutPlan {
    roles: [bool; 256],
    count: usize,
    scanned: usize,
    cutter: usize,
    stock: usize,
    pending: Option<CutPair>,
    cancelled: bool,
    receipt: RetainedCloneProgress,
}

impl SolidCutPlan {
    /// 🎫️ Selects a funded merged model without copying its source metadata.
    pub fn new(model: &IconSvgModel) -> Result<Self, String> {
        let count = model.sources.len();
        if count > 256 || model.origin.is_none() || model.funded_triangles.is_none() || model.source_triangle_ranges.len() != count { return Err("cut plan requires a funded merged model".into()); }
        Ok(Self { roles: [false; 256], count, scanned: 0, cutter: 0, stock: 0, pending: None, cancelled: false, receipt: Default::default() })
    }

    /// 📊️ Reports the number of source roles copied and the fixed source count.
    pub fn progress(&self) -> (usize, usize) { (self.scanned, self.count) }

    /// 🎟️ Quotes one source-role read, candidate check or pair publication.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("cut plan receipt must be collected".into()); }
        if self.cancelled || self.pending.is_some() || self.scanned == self.count && self.cutter == self.count { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: 2 * size_of::<CutPair>(), depth: 1, ..Default::default() })
    }

    /// 🧾️ Transfers the last plan receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Prevents additional pairs from being issued.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 👣️ Reads one role, examines one candidate, or issues one pair.
    pub fn step(&mut self, model: &IconSvgModel, effect: &mut RetainedAllocationEffect<'_>) -> Result<CutPlanStep, String> {
        let demand = self.demand()?;
        if self.cancelled { return Ok(CutPlanStep::Cancelled); }
        if self.pending.is_some() { return Ok(CutPlanStep::Awaiting); }
        if model.sources.len() != self.count { return Err("cut plan source count changed".into()); }
        if self.scanned == self.count && self.cutter == self.count { return Ok(CutPlanStep::Done); }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(CutPlanStep::Working); }
        self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        if self.scanned < self.count {
            self.roles[self.scanned] = model.sources[self.scanned].role == IconRenderSourceRole::Cutter;
            self.receipt.copied_bytes = size_of::<bool>();
            self.scanned += 1;
            return Ok(CutPlanStep::Working);
        }
        if !self.roles[self.cutter] { self.cutter += 1; self.stock = 0; return Ok(CutPlanStep::Working); }
        if self.stock == self.count { self.cutter += 1; self.stock = 0; return Ok(CutPlanStep::Working); }
        if self.roles[self.stock] { self.stock += 1; return Ok(CutPlanStep::Working); }
        let pair = CutPair { stock: self.stock, cutter: self.cutter };
        self.pending = Some(pair);
        self.receipt.copied_bytes = 2 * size_of::<CutPair>();
        Ok(CutPlanStep::Pair(pair))
    }

    /// ✅️ Advances only after the caller has committed this pair's result.
    pub fn complete(&mut self, pair: CutPair, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.receipt != Default::default() { return Err("cut plan receipt must be collected".into()); }
        if self.cancelled || self.pending != Some(pair) { return Err("cut plan pair was not pending".into()); }
        let demand = RetirementDemand { depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
        self.pending = None; self.stock += 1;
        self.receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use super::super::model::triangles::FundedTriangles;

    #[test]
    fn orders_cutters_and_requires_each_commit_before_the_next_pair() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🗺️plan.json")).unwrap();
        let sources = law["roles"].as_array().unwrap().iter().enumerate().map(|(index, role)| serde_json::from_value(serde_json::json!({"id":format!("s{index}"),"assetUrl":"/solid.glb","role":role})).unwrap()).collect::<Vec<_>>();
        let count = sources.len();
        let model = IconSvgModel { origin: Some([0.;3]), sources, source_triangle_ranges: vec![0..0;count], funded_triangles: Some(FundedTriangles::new(0).unwrap()), ..Default::default() };
        let mut plan = SolidCutPlan::new(&model).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 1000, maximum_copy_bytes: 1<<20, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(stock, 1<<20);
        let short = RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
        assert_eq!(wallet.run(short, 32, |effect| plan.step(&model, effect)).unwrap().unwrap().output.unwrap(), CutPlanStep::Working);
        assert_eq!(plan.progress(), (0,count));
        let mut pairs = Vec::new();
        let mut done = false;
        for _ in 0..1000 {
            let demand = plan.demand().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
            let event = wallet.run(grant, 32, |effect| plan.step(&model, effect)).unwrap().unwrap().output.unwrap();
            let receipt = plan.take_receipt(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
            match event {
                CutPlanStep::Working => {},
                CutPlanStep::Done => { done = true; break; },
                CutPlanStep::Pair(pair) => {
                    pairs.push([pair.stock,pair.cutter]);
                    assert_eq!(wallet.run(short, 32, |effect| plan.step(&model, effect)).unwrap().unwrap().output.unwrap(), CutPlanStep::Awaiting);
                    assert!(wallet.run(short, 32, |effect| plan.complete(CutPair { stock: pair.cutter, cutter: pair.stock }, effect)).unwrap().unwrap().output.is_err());
                    assert!(wallet.run(short, 32, |effect| plan.complete(pair, effect)).unwrap().unwrap().output.unwrap());
                    wallet.post(plan.take_receipt()).unwrap();
                },
                _ => panic!("unexpected plan state"),
            }
        }
        let expected = law["pairs"].as_array().unwrap().iter().map(|pair| [pair[0].as_u64().unwrap() as usize,pair[1].as_u64().unwrap() as usize]).collect::<Vec<_>>();
        assert!(done);
        assert_eq!(pairs, expected);
        plan.cancel();
        assert_eq!(wallet.run(short, 32, |effect| plan.step(&model, effect)).unwrap().unwrap().output.unwrap(), CutPlanStep::Cancelled);
    }
}
