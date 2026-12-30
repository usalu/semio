//! 📖️ A funded, zero-flattening reader for merged assembly triangles.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::model::IconSvgModel;

/// 🔺️ One merged triangle with its geometric owner, material source and current local-face identity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgProjectionTriangle {
    pub points: [[f32; 3]; 3],
    pub tint: [f32; 4],
    pub primitive: u32,
    pub source: usize,
    pub material_source: usize,
    pub source_face: usize,
    pub model_face: usize,
}

/// 👣️ A bounded read, a source-boundary turn, completion, or cancellation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IconSvgProjectionRead {
    Working,
    Triangle(IconSvgProjectionTriangle),
    Done,
    Cancelled,
}

/// 📖️ Borrows the funded merged model while visiting triangles in source order.
pub struct IconSvgProjectionCursor<'a> {
    model: &'a IconSvgModel,
    source: usize,
    index: usize,
    cancelled: bool,
    receipt: RetainedCloneProgress,
}

impl<'a> IconSvgProjectionCursor<'a> {
    /// 🎫️ Binds a merged funded model whose source ranges cover each triangle once.
    pub fn new(model: &'a IconSvgModel) -> Result<Self, String> {
        if model.funded_triangles.is_none() || model.origin.is_none() || model.source_triangle_ranges.len() != model.sources.len() || model.sources.len() > 256 {
            return Err("icon SVG projection reader needs a funded merged model".into());
        }
        let mut next = 0;
        for range in &model.source_triangle_ranges {
            if range.start != next || range.end < range.start || range.end > model.triangle_count() { return Err("icon SVG source triangle ranges were invalid".into()) }
            next = range.end;
        }
        if next != model.triangle_count() { return Err("icon SVG source triangle ranges were incomplete".into()) }
        Ok(Self { model, source: 0, index: 0, cancelled: false, receipt: Default::default() })
    }

    /// 🧭️ Returns the common world-space origin for the emitted local coordinates.
    pub fn origin(&self) -> [f64; 3] { self.model.origin.expect("merged origin") }

    /// 📊️ Reports visited triangles and the fixed total.
    pub fn progress(&self) -> (usize, usize) { (self.index, self.model.triangle_count()) }

    /// 📏️ Quotes the next single-triangle copy or source-boundary turn.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG projection receipt must be collected".into()) }
        if self.cancelled || self.source == self.model.source_triangle_ranges.len() { return Ok(Default::default()) }
        let range = &self.model.source_triangle_ranges[self.source];
        Ok(RetirementDemand { copy_bytes: if self.index < range.end { size_of::<IconSvgProjectionTriangle>() } else { 0 }, depth: 1, ..Default::default() })
    }

    /// 🧾️ Transfers the last bounded read receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Cancels subsequent reads without releasing the borrowed model.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 👣️ Reads at most one triangle under the caller's effect.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<IconSvgProjectionRead, String> {
        let demand = self.demand()?;
        if self.cancelled { return Ok(IconSvgProjectionRead::Cancelled) }
        if self.source == self.model.source_triangle_ranges.len() { return Ok(IconSvgProjectionRead::Done) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(IconSvgProjectionRead::Working) }
        let range = &self.model.source_triangle_ranges[self.source];
        if self.index == range.end {
            self.source += 1;
            self.receipt.copied_items = 1;
            return Ok(IconSvgProjectionRead::Working);
        }
        let triangle = self.model.triangle(self.index).ok_or("icon SVG projection triangle was missing")?;
        let primitive = self.model.primitives.get(triangle.primitive as usize).ok_or("icon SVG projection primitive was missing")?;
        let material_source = primitive.source.map(usize::from).filter(|source| *source < self.model.sources.len()).ok_or("icon SVG projection material source was invalid")?;
        let output = IconSvgProjectionTriangle { points: triangle.points, tint: triangle.tint, primitive: triangle.primitive, source: self.source, material_source, source_face: self.index - range.start, model_face: self.index };
        self.index += 1;
        self.receipt.copied_items = 1;
        self.receipt.copied_bytes = size_of::<IconSvgProjectionTriangle>();
        Ok(IconSvgProjectionRead::Triangle(output))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};

    #[test]
    fn reader_advances_empty_source_ranges_without_allocating() {
        let source = |id| serde_json::from_value(serde_json::json!({"id":id,"assetUrl":"/empty.glb"})).unwrap();
        let model = IconSvgModel {
            origin: Some([0.0; 3]),
            sources: vec![source("one"), source("two")],
            source_triangle_ranges: vec![0..0, 0..0],
            funded_triangles: Some(super::super::model::triangles::FundedTriangles::new(0).unwrap()),
            ..Default::default()
        };
        let mut cursor = IconSvgProjectionCursor::new(&model).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut wallet = AuthoringWallet::new(stock, 10);
        let grant = RetainedCloneGrant { maximum_items: 1, ..stock };
        for _ in 0..2 {
            assert_eq!(wallet.run(grant, 1, |effect| cursor.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgProjectionRead::Working);
            let receipt = cursor.take_receipt();
            assert_eq!(receipt.copied_bytes, 0);
            wallet.post(receipt).unwrap();
        }
        assert_eq!(wallet.run(grant, 1, |effect| cursor.step(effect)).unwrap().unwrap().output.unwrap(), IconSvgProjectionRead::Done);
        assert_eq!(cursor.progress(), (0, 0));
    }
}
