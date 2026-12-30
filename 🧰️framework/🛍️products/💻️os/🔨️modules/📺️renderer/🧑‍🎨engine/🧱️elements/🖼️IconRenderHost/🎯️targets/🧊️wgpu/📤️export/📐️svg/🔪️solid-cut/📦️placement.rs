//! 📦️ Stages and atomically places one cut result in the merged funded model.

use std::{mem::size_of, ops::Range};
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::super::model::{IconSvgModel, Triangle, triangles::FundedTriangles};

/// 🧱️ Holds exclusive model custody until replacement and old-page retirement are complete.
pub(in super::super) struct SolidCutPlacement<'a> {
    model: &'a mut IconSvgModel,
    cut: &'a FundedTriangles,
    output: Option<FundedTriangles>,
    ranges: Vec<Range<usize>>,
    retired: Option<FundedTriangles>,
    retired_ranges: Option<Vec<Range<usize>>>,
    stock: usize,
    source: usize,
    offset: usize,
    start: usize,
    bounds: Option<([f32; 3], [f32; 3])>,
    reserved: bool,
    committed: bool,
    cancelled: bool,
    receipt: RetainedCloneProgress,
}

impl<'a> SolidCutPlacement<'a> {
    /// 🎫️ Admits a merged model and one finished cut without changing either owner.
    pub fn new(model: &'a mut IconSvgModel, cut: &'a FundedTriangles, stock: usize) -> Result<Self, String> {
        let count = model.sources.len();
        if model.funded_triangles.is_none() || model.origin.is_none() || count == 0 || count > 256 || model.source_triangle_ranges.len() != count || stock >= count || model.frame.is_some() || model.section.is_some() || !model.authored.is_empty() || !model.curves.is_empty() { return Err("cut placement requires an unprojected funded model without authored edges".into()); }
        let mut next = 0;
        for range in &model.source_triangle_ranges {
            if range.start != next || range.end < range.start || range.end > model.triangle_count() { return Err("cut placement source ranges are invalid".into()); }
            next = range.end;
        }
        if next != model.triangle_count() { return Err("cut placement source ranges are incomplete".into()); }
        let range = &model.source_triangle_ranges[stock];
        let limit = model.triangle_count().checked_sub(range.len()).and_then(|count| count.checked_add(cut.len())).ok_or("cut placement triangle count overflow")?;
        Ok(Self { model, cut, output: Some(FundedTriangles::new(limit)?), ranges: Vec::new(), retired: None, retired_ranges: None, stock, source: 0, offset: 0, start: 0, bounds: None, reserved: false, committed: false, cancelled: false, receipt: Default::default() })
    }

    /// 📊️ Reports completed source ranges and their total.
    pub fn progress(&self) -> (usize, usize) { (self.source, self.model.sources.len()) }

    fn count(&self) -> usize {
        if self.source == self.stock { self.cut.len() } else { self.model.source_triangle_ranges[self.source].len() }
    }

    /// 🎟️ Quotes one range allocation, page allocation, triangle copy or range boundary.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("cut placement receipt must be collected".into()); }
        if self.cancelled || self.committed || self.source == self.model.sources.len() { return Ok(Default::default()); }
        if !self.reserved { return Ok(RetirementDemand { capacity_bytes: self.model.sources.len() * size_of::<Range<usize>>(), depth: 1, ..Default::default() }); }
        if self.offset == self.count() { return Ok(RetirementDemand { copy_bytes: size_of::<Range<usize>>(), depth: 1, ..Default::default() }); }
        self.output.as_ref().ok_or("cut placement output was missing")?.demand()
    }

    /// 🧾️ Transfers the last placement or retirement receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Prevents a pending replacement from being published.
    pub fn cancel(&mut self) { self.cancelled = true; }

    /// 👣️ Copies one triangle or source boundary without modifying the model.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        let demand = self.demand()?;
        if self.cancelled { return Err("cut placement was cancelled".into()); }
        if self.committed { return Err("cut placement was already committed".into()); }
        if self.source == self.model.sources.len() { return Ok(true); }
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(false); }
        if !self.reserved {
            if !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
            self.ranges.try_reserve_exact(self.model.sources.len()).map_err(|_| "cut placement range allocation refused")?;
            let actual = self.ranges.capacity() * size_of::<Range<usize>>();
            *effect.actual() = Some(actual);
            self.receipt = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: actual, ..Default::default() };
            if actual != demand.capacity_bytes { self.cancelled = true; return Err("cut placement range allocation differed from its quote".into()); }
            self.reserved = true;
            return Ok(false);
        }
        if self.offset == self.count() {
            if !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
            let end = self.output.as_ref().expect("placement pages").len();
            self.ranges.push(self.start..end);
            self.start = end; self.source += 1; self.offset = 0;
            self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Range<usize>>(), ..Default::default() };
            return Ok(self.source == self.model.sources.len());
        }
        let triangle = if self.source == self.stock { self.cut.get(self.offset) } else { self.model.triangle(self.model.source_triangle_ranges[self.source].start + self.offset) }.copied().ok_or("cut placement input triangle was missing")?;
        let material = self.model.primitives.get(triangle.primitive as usize).and_then(|primitive| primitive.source).map(usize::from).filter(|source| *source < self.model.sources.len()).ok_or("cut placement material source was invalid")?;
        let _ = material;
        if triangle.points.iter().flatten().any(|value| !value.is_finite()) { return Err("cut placement triangle was not finite".into()); }
        let output = self.output.as_mut().expect("placement pages");
        if !output.prepare(effect, &mut self.receipt)? { return Ok(false); }
        if !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
        output.push(triangle)?;
        for point in triangle.points {
            if let Some((low, high)) = &mut self.bounds { for axis in 0..3 { low[axis] = low[axis].min(point[axis]); high[axis] = high[axis].max(point[axis]); } }
            else { self.bounds = Some((point, point)); }
        }
        self.offset += 1;
        self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Triangle>(), ..Default::default() };
        Ok(false)
    }

    /// 🎟️ Quotes the atomic owner and bounds exchange after every range is staged.
    pub fn commit_demand(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * (size_of::<Option<FundedTriangles>>() + size_of::<Vec<Range<usize>>>() + size_of::<([f32;3], [f32;3])>()), depth: 1, ..Default::default() }
    }

    /// 📤️ Atomically replaces pages, source ranges and bounds, retaining the old owners for retirement.
    pub fn commit(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.receipt != Default::default() { return Err("cut placement receipt must be collected".into()); }
        if self.cancelled || self.committed || self.source != self.model.sources.len() { return Err("cut placement is not ready to commit".into()); }
        let demand = self.commit_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
        self.retired = self.model.funded_triangles.replace(self.output.take().expect("placement pages"));
        self.retired_ranges = Some(std::mem::replace(&mut self.model.source_triangle_ranges, std::mem::take(&mut self.ranges)));
        self.model.bounds = self.bounds.unwrap_or(([0.0;3], [0.0;3]));
        self.committed = true;
        self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok(true)
    }

    /// 📏️ Quotes the next abandoned or replaced page or range allocation.
    pub fn retirement_demand(&self) -> RetirementDemand {
        if let Some(pages) = self.retired.as_ref().or(self.output.as_ref()) { return pages.retirement_demand(); }
        let ranges = self.retired_ranges.as_ref().unwrap_or(&self.ranges);
        RetirementDemand { release_bytes: ranges.capacity() * size_of::<Range<usize>>(), depth: 1, ..Default::default() }
    }

    /// 🧹️ Retires one old or abandoned page or the bounded range allocation.
    pub fn retire_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.receipt != Default::default() { return Err("cut placement receipt must be collected".into()); }
        if !self.committed { self.cancelled = true; }
        let slot = if self.retired.is_some() { &mut self.retired } else { &mut self.output };
        if let Some(pages) = slot { if pages.retire(effect, &mut self.receipt)? { *slot = None; } return Ok(false); }
        let demand = self.retirement_demand();
        if demand.release_bytes == 0 { return Ok(true); }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
        let ranges = self.retired_ranges.take().unwrap_or_else(|| std::mem::take(&mut self.ranges));
        self.receipt = RetainedCloneProgress { copied_items: 1, released_bytes: ranges.capacity() * size_of::<Range<usize>>(), ..Default::default() };
        drop(ranges);
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use super::super::super::{model::Primitive, paint::Surface, triangle_cursor::{IconSvgProjectionCursor, IconSvgProjectionRead}};

    fn grant(demand: RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
    }

    fn pages(rows: &serde_json::Value, wallet: &mut AuthoringWallet) -> FundedTriangles {
        let rows = rows.as_array().unwrap();
        let mut pages = FundedTriangles::new(rows.len()).unwrap();
        for row in rows {
            loop {
                let demand = pages.demand().unwrap();
                let mut receipt = RetainedCloneProgress::default();
                let ready = wallet.run(grant(demand), 32, |effect| pages.prepare(effect, &mut receipt)).unwrap().unwrap().output.unwrap();
                wallet.post(receipt).unwrap();
                if ready { break; }
            }
            let points = std::array::from_fn(|i| std::array::from_fn(|j| row["points"][i][j].as_f64().unwrap() as f32));
            let primitive = row["primitive"].as_u64().unwrap() as u32;
            pages.push(Triangle { points, primitive, tint: [primitive as f32,0.,0.,1.] }).unwrap();
        }
        pages
    }

    #[test]
    fn placement_is_atomic_and_preserves_geometric_and_material_sources() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("📦️placement.json")).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(stock, 1<<27);
        let original = pages(&fixture["original"], &mut wallet);
        let cut = pages(&fixture["cut"], &mut wallet);
        let surface = Surface { color: [1.;4], emissive: [0.;3], alpha: ui_scene::math::SceneMaterialAlpha3d::Opaque, cutoff: 0.5, double_sided: false, vertex_color: false };
        let sources = (0..3).map(|id| serde_json::from_value(serde_json::json!({"id":format!("s{id}"),"assetUrl":"/solid.glb"})).unwrap()).collect();
        let primitives = (0..3).map(|source| Primitive { surface, layer: 0, node: source, source: Some(source), opacity: 1.0 }).collect();
        let mut model = IconSvgModel { origin: Some([0.;3]), sources, primitives, funded_triangles: Some(original), source_triangle_ranges: vec![0..1,1..2,2..3], bounds: ([0.;3],[5.,1.,0.]), ..Default::default() };
        {
            let mut abandoned = SolidCutPlacement::new(&mut model, &cut, 1).unwrap();
            for _ in 0..1000 {
                let demand = abandoned.demand().unwrap();
                wallet.run(grant(demand), 32, |effect| abandoned.step(effect)).unwrap().unwrap().output.unwrap();
                wallet.post(abandoned.take_receipt()).unwrap();
                if abandoned.output.as_ref().unwrap().len() != 0 { break; }
            }
            assert_eq!(abandoned.output.as_ref().unwrap().len(), 1);
            abandoned.cancel();
            let demand = abandoned.commit_demand();
            assert!(wallet.run(grant(demand), 32, |effect| abandoned.commit(effect)).unwrap().unwrap().output.is_err());
            loop {
                let demand = abandoned.retirement_demand();
                let done = wallet.run(grant(demand), 32, |effect| abandoned.retire_step(effect)).unwrap().unwrap().output.unwrap();
                let receipt = abandoned.take_receipt(); assert!(receipt.fits(grant(demand))); wallet.post(receipt).unwrap();
                if done { break; }
            }
        }
        assert_eq!(model.triangle_count(), 3);
        assert_eq!(model.source_triangle_range(1), Some(1..2));
        {
            let mut placement = SolidCutPlacement::new(&mut model, &cut, 1).unwrap();
            for _ in 0..1000 {
                let demand = placement.demand().unwrap();
                let done = wallet.run(grant(demand), 32, |effect| placement.step(effect)).unwrap().unwrap().output.unwrap();
                let receipt = placement.take_receipt(); assert!(receipt.fits(grant(demand))); wallet.post(receipt).unwrap();
                if done { break; }
            }
            assert_eq!(placement.progress(), (3,3));
            assert_eq!(placement.model.triangle_count(), 3);
            let short = RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
            assert!(!wallet.run(short, 32, |effect| placement.commit(effect)).unwrap().unwrap().output.unwrap());
            assert_eq!(placement.model.triangle_count(), 3);
            let demand = placement.commit_demand();
            assert!(wallet.run(grant(demand), 32, |effect| placement.commit(effect)).unwrap().unwrap().output.unwrap());
            let receipt = placement.take_receipt(); assert!(receipt.fits(grant(demand))); wallet.post(receipt).unwrap();
            loop {
                let demand = placement.retirement_demand();
                let done = wallet.run(grant(demand), 32, |effect| placement.retire_step(effect)).unwrap().unwrap().output.unwrap();
                let receipt = placement.take_receipt(); assert!(receipt.fits(grant(demand))); wallet.post(receipt).unwrap();
                if done { break; }
            }
        }
        let expected = fixture["expectedRanges"].as_array().unwrap();
        for (index, range) in expected.iter().enumerate() { assert_eq!(model.source_triangle_range(index), Some(range[0].as_u64().unwrap() as usize..range[1].as_u64().unwrap() as usize)); }
        let bounds = &fixture["expectedBounds"];
        let expected_bounds = (std::array::from_fn(|i| bounds[0][i].as_f64().unwrap() as f32), std::array::from_fn(|i| bounds[1][i].as_f64().unwrap() as f32));
        assert_eq!(model.bounds, expected_bounds);
        let mut cursor = IconSvgProjectionCursor::new(&model).unwrap();
        let mut identities = Vec::new();
        loop {
            let demand = cursor.demand().unwrap();
            let event = wallet.run(grant(demand), 32, |effect| cursor.step(effect)).unwrap().unwrap().output.unwrap();
            wallet.post(cursor.take_receipt()).unwrap();
            match event {
                IconSvgProjectionRead::Triangle(face) => identities.push((face.source, face.material_source, face.primitive)),
                IconSvgProjectionRead::Working => {},
                IconSvgProjectionRead::Done => break,
                IconSvgProjectionRead::Cancelled => panic!("reader cancelled"),
            }
        }
        assert_eq!(identities, vec![(0,0,0),(1,1,1),(1,2,2),(2,2,2)]);
        assert_eq!(fixture["expectedMaterialSources"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect::<Vec<_>>(), identities.iter().map(|identity| identity.1).collect::<Vec<_>>());
    }
}
