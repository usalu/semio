//! 🔪️ Applies the retained triangle difference and maps each result back to its rendered primitive.

#[path = "🔁️flow.rs"]
mod flow;

#[path = "📦️placement.rs"]
pub(super) mod placement;

use super::model::Triangle;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use semio_renderer_projected_linework::{
    topology::TrianglePolygonInput,
    triangle_cut::{TriangleDifference, TriangleOutput, TriangleOutputStep},
};

/// 🎨️ Original rendered appearance associated with one input triangle.
#[derive(Clone, Copy, semio_framework_value_derive::RetireOwned)]
pub(super) struct Style { pub primitive: u32, pub tint: [f32; 4] }

/// 🪜️ One result of the native solid-cut consumer.
pub(super) enum SolidCutStep { Working, Triangle(Triangle), Done, Cancelled }

/// 🧵️ Retains both source styles through the first-party Boolean and bounded output mapping.
#[derive(semio_framework_value_derive::RetireOwned)]
pub(super) struct SolidCut {
    job: TriangleDifference,
    output: Option<TriangleOutput>,
    styles: [Vec<Style>; 2],
    done: bool,
    cancelled: bool,
    receipt: [usize; 4],
}

impl SolidCut {
    /// 🌱️ Takes the two certified triangle inputs and styles indexed by their source-face IDs.
    pub fn new(stock: TrianglePolygonInput, tool: TrianglePolygonInput, styles: [Vec<Style>; 2]) -> Self {
        Self { job: TriangleDifference::new(stock, tool), output: None, styles, done: false, cancelled: false, receipt: [0; 4] }
    }

    /// 📈️ Reports the current Boolean or triangulation phase.
    pub fn progress(&self) -> f32 {
        if self.done { return 1.0; }
        self.output.as_ref().map_or_else(|| self.job.progress() * 0.9, |output| {
            let (done, total) = output.progress();
            0.9 + 0.1 * done as f32 / total.max(1) as f32
        })
    }

    /// 🎟️ Quotes the next Boolean event; mapping one triangle needs no retained allocation.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.cancelled || self.done { Ok(Default::default()) } else if self.output.is_some() { Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Triangle>() + 62 * std::mem::size_of::<[u32; 3]>(), depth: 1, ..Default::default() }) } else { self.job.demand(copy) }
    }

    /// 🧾️ Transfers the last retained Boolean receipt.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items, copied_bytes, retained_capacity_bytes, released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
    }

    /// 🛑️ Stops publication and retains all pending owners for bounded retirement.
    pub fn cancel(&mut self) {
        self.cancelled = true;
        self.job.cancel();
        if let Some(output) = &mut self.output { output.cancel(); }
    }

    /// 🪜️ Advances one admitted Boolean turn or maps one result triangle.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<SolidCutStep, ValueError> {
        self.receipt = [0; 4];
        if self.cancelled { return Ok(SolidCutStep::Cancelled); }
        if self.done { return Ok(SolidCutStep::Done); }
        if let Some(output) = &mut self.output {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Triangle>() + 62 * std::mem::size_of::<[u32; 3]>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(SolidCutStep::Working); }
            self.receipt[0] = 1;
            let event = output.step();
            self.receipt[1] = output.take_copied_bytes();
            return match event? {
                TriangleOutputStep::Working => Ok(SolidCutStep::Working),
                TriangleOutputStep::Cancelled => Ok(SolidCutStep::Cancelled),
                TriangleOutputStep::Done => { self.done = true; Ok(SolidCutStep::Done) },
                TriangleOutputStep::Triangle(face) => {
                    let style = self.styles.get(face.operand as usize).and_then(|styles| styles.get(face.source_face as usize))
                        .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "cut face source style was missing"))?;
                    self.receipt[1] += std::mem::size_of::<Triangle>();
                    Ok(SolidCutStep::Triangle(Triangle { points: face.points, tint: style.tint, primitive: style.primitive }))
                }
            };
        }
        let result = self.job.step(effect);
        let receipt = self.job.take_progress();
        self.receipt = [receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes];
        if let Some(source) = result? { self.output = Some(TriangleOutput::new(source)); }
        Ok(SolidCutStep::Working)
    }
}

/// 📦️ Stages a complete difference into caller-funded model pages before publication.
/// The caller retains the cut separately for controlled retirement.
pub(super) struct SolidCutStaging {
    pages: Option<super::model::triangles::FundedTriangles>,
    pending: Option<Triangle>,
    done: bool,
    cancelled: bool,
    receipt: RetainedCloneProgress,
}

impl SolidCutStaging {
    /// 🌱️ Selects a fixed output triangle limit without allocating pages.
    pub fn new(limit: usize) -> Result<Self, String> {
        Ok(Self { pages: Some(super::model::triangles::FundedTriangles::new(limit)?), pending: None, done: false, cancelled: false, receipt: Default::default() })
    }

    /// 📈️ Reports the number of output triangles already staged.
    pub fn len(&self) -> usize { self.pages.as_ref().map_or(0, |pages| pages.len()) }

    /// 🎟️ Quotes one Boolean, page-allocation or triangle-copy event.
    pub fn demand(&self, cut: &SolidCut, copy: usize) -> Result<RetirementDemand, String> {
        if self.cancelled || self.done { return Ok(Default::default()); }
        if self.pending.is_some() { self.pages.as_ref().ok_or("cut output was already taken")?.demand() } else { cut.demand(copy).map_err(|error| format!("{error:?}")) }
    }

    /// 🧾️ Transfers the last Boolean or page receipt.
    pub fn take_progress(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    /// 🛑️ Prevents output publication and stops the retained difference.
    pub fn cancel(&mut self, cut: &mut SolidCut) { self.cancelled = true; cut.cancel(); }

    /// 🪜️ Advances one admitted event; true only after the complete output has been staged.
    pub fn step(&mut self, cut: &mut SolidCut, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        self.receipt = Default::default();
        if self.cancelled { return Err("cut output staging was cancelled".into()); }
        if self.done { return Ok(true); }
        if let Some(triangle) = self.pending {
            let pages = self.pages.as_mut().ok_or("cut output was already taken")?;
            if !pages.prepare(effect, &mut self.receipt)? { return Ok(false); }
            let demand = pages.demand()?;
            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false); }
            pages.push(triangle)?;
            self.pending = None;
            self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Triangle>(), ..Default::default() };
            return Ok(false);
        }
        let result = cut.step(effect);
        self.receipt = cut.take_progress();
        match result.map_err(|error| format!("{error:?}"))? {
            SolidCutStep::Working => {},
            SolidCutStep::Triangle(triangle) => self.pending = Some(triangle),
            SolidCutStep::Done => self.done = true,
            SolidCutStep::Cancelled => return Err("cut was cancelled".into()),
        }
        Ok(self.done)
    }

    /// 📤️ Takes complete pages once; partial or cancelled output remains private.
    pub fn take_pages(&mut self) -> Option<super::model::triangles::FundedTriangles> {
        if !self.done || self.cancelled { return None; }
        self.pages.take()
    }

    /// 📏️ Quotes the next page retirement after cancellation or refusal.
    pub fn retirement_demand(&self) -> RetirementDemand {
        self.pages.as_ref().map_or_else(Default::default, |pages| pages.retirement_demand())
    }

    /// 🧹️ Retires one staged page under caller authority.
    pub fn retire_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        self.cancelled = true;
        self.receipt = Default::default();
        let Some(pages) = &mut self.pages else { return Ok(true); };
        if pages.retire(effect, &mut self.receipt)? { self.pages = None; return Ok(true); }
        Ok(false)
    }
}

/// 🎟️ Incrementally converts two contiguous funded model ranges into a styled difference.
/// The caller must pass the same unchanged model on every turn and retain this owner for retirement.
#[derive(semio_framework_value_derive::RetireOwned)]
pub(super) struct SolidCutInput {
    builders: [semio_renderer_projected_linework::topology::FundedSolidTopology; 2],
    inputs: [Option<TrianglePolygonInput>; 2],
    styles: [Vec<Style>; 2],
    starts: [usize; 2],
    counts: [usize; 2],
    cursor: usize,
    side: usize,
    reserved: bool,
    cancelled: bool,
    receipt: [usize; 4],
}

impl SolidCutInput {
    /// 🌱️ Selects two nonoverlapping ranges in a funded merged model.
    pub fn new(model: &super::model::IconSvgModel, ranges: [(usize, usize); 2]) -> Result<Self, ValueError> {
        let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue, "cut input ranges are invalid or not funded");
        let [(a, b), (c, d)] = ranges;
        if model.funded_triangles.is_none() || a >= b || c >= d || b > model.triangle_count() || d > model.triangle_count() || (a < d && c < b) { return Err(invalid()); }
        let counts = [b - a, d - c];
        Ok(Self { builders: [semio_renderer_projected_linework::topology::FundedSolidTopology::new(counts[0])?, semio_renderer_projected_linework::topology::FundedSolidTopology::new(counts[1])?], inputs: [None, None], styles: [Vec::new(), Vec::new()], starts: [a, c], counts, cursor: 0, side: 0, reserved: false, cancelled: false, receipt: [0; 4] })
    }

    /// 📈️ Reports the current operand and number of triangles copied from it.
    pub fn progress(&self) -> (usize, usize, usize) { (self.side, self.cursor, self.counts[self.side.min(1)]) }

    /// 🛑️ Prevents publication while retaining every partially built owner.
    pub fn cancel(&mut self) { self.cancelled = true; for builder in &mut self.builders { builder.cancel(); } }

    /// 🎟️ Quotes one style allocation, triangle offer, or topology event.
    pub fn demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        use semio_renderer_projected_linework::topology::FundedSolidTopology;
        if self.cancelled || self.side == 2 { return Ok(Default::default()); }
        if !self.reserved {
            let capacity_bytes = self.counts[self.side].checked_mul(std::mem::size_of::<Style>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "cut style extent overflow"))?;
            return Ok(RetirementDemand { capacity_bytes, depth: 1, ..Default::default() });
        }
        let builder = &self.builders[self.side];
        if builder.needs_triangle() {
            let mut demand = FundedSolidTopology::offer_demand();
            demand.copy_bytes += std::mem::size_of::<Style>();
            Ok(demand)
        } else { builder.demand(copy) }
    }

    /// 🧾️ Transfers the physical receipt of the last turn.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items, copied_bytes, retained_capacity_bytes, released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
    }

    /// 🪜️ Advances one admitted event; true when both inputs are ready to take.
    pub fn step(&mut self, model: &super::model::IconSvgModel, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        use semio_renderer_projected_linework::topology::FundedSolidStep;
        self.receipt = [0; 4];
        if self.cancelled { return Err(ValueError::literal(ValueRefusalKind::Canceled, "cut input cancelled")); }
        if self.side == 2 { return Ok(true); }
        let demand = self.demand(effect.grant().maximum_copy_bytes)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(false); }
        if !self.reserved {
            if !effect.performed(1)? { return Ok(false); }
            let styles = &mut self.styles[self.side];
            styles.try_reserve_exact(self.counts[self.side]).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "cut style allocation refused"))?;
            let actual = styles.capacity() * std::mem::size_of::<Style>();
            *effect.actual() = Some(actual);
            self.receipt = [1, 0, actual, 0];
            if actual != demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::AllocationFailed, "cut style allocation differed from its quote")); }
            self.reserved = true;
            return Ok(false);
        }
        let builder = &mut self.builders[self.side];
        if builder.needs_triangle() {
            let triangle = model.triangle(self.starts[self.side] + self.cursor).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "cut source triangle was missing"))?;
            let accepted = builder.offer(triangle.points, effect);
            let receipt = builder.take_progress();
            self.receipt = [receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes];
            if accepted? {
                self.styles[self.side].push(Style { primitive: triangle.primitive, tint: triangle.tint });
                self.receipt[1] += std::mem::size_of::<Style>();
                self.cursor += 1;
            }
        } else {
            let result = builder.step(effect);
            let receipt = builder.take_progress();
            self.receipt = [receipt.copied_items, receipt.copied_bytes, receipt.retained_capacity_bytes, receipt.released_bytes];
            if let FundedSolidStep::Done(input) = result? {
                self.inputs[self.side] = Some(input);
                self.side += 1;
                self.cursor = 0;
                self.reserved = false;
            }
        }
        Ok(self.side == 2)
    }

    /// 📤️ Takes the styled difference once, leaving the topology indexes in this owner for retirement.
    pub fn take_cut(&mut self) -> Option<SolidCut> {
        if self.cancelled || self.side != 2 || self.inputs.iter().any(Option::is_none) { return None; }
        Some(SolidCut::new(self.inputs[0].take()?, self.inputs[1].take()?, std::mem::take(&mut self.styles)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use semio_renderer_projected_linework::topology::{FundedSolidStep, FundedSolidTopology};

    fn input(bounds: [[f32; 3]; 2], faces: &[Vec<u32>]) -> TrianglePolygonInput {
        let [[x,y,z],[a,b,c]] = bounds;
        let points = [[x,y,z],[a,y,z],[a,b,z],[x,b,z],[x,y,c],[a,y,c],[a,b,c],[x,b,c]];
        let triangles: Vec<[[f32;3];3]> = faces.iter().flat_map(|face| {
            (1..face.len()-1).map(|i| [points[face[0] as usize], points[face[i] as usize], points[face[i+1] as usize]]).collect::<Vec<_>>()
        }).collect();
        let mut input = FundedSolidTopology::new(triangles.len()).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 128 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut cursor = 0;
        loop {
            let demand = if input.needs_triangle() { FundedSolidTopology::offer_demand() } else { input.demand(256).unwrap() };
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            if input.needs_triangle() {
                assert!(wallet.run(grant, 32, |effect| input.offer(triangles[cursor], effect)).unwrap().unwrap().output.unwrap());
                cursor += 1;
                wallet.post(input.take_progress()).unwrap();
            } else {
                let step = wallet.run(grant, 32, |effect| input.step(effect)).unwrap().unwrap().output.unwrap();
                wallet.post(input.take_progress()).unwrap();
                if let FundedSolidStep::Done(output) = step { break output; }
            }
        }
    }

    #[test]
    fn planned_pair_flows_from_funded_model_to_staged_box_oracle() {
        use super::flow::SolidCutFlow;
        use super::super::cut_plan::{CutPlanStep, SolidCutPlan};
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json")).unwrap();
        let faces: Vec<Vec<usize>> = serde_json::from_value(law["faces"].clone()).unwrap();
        let bounds: [[[f32;3];2];2] = [serde_json::from_value(law["left"].clone()).unwrap(), serde_json::from_value(law["cases"][0]["right"].clone()).unwrap()];
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 256 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut pages = super::super::model::triangles::FundedTriangles::new(24).unwrap();
        for (side, [[x,y,z],[a,b,c]]) in bounds.into_iter().enumerate() {
            let vertices = [[x,y,z],[a,y,z],[a,b,z],[x,b,z],[x,y,c],[a,y,c],[a,b,c],[x,b,c]];
            for face in &faces { for i in 1..face.len()-1 {
                loop {
                    let demand = pages.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    let mut receipt = RetainedCloneProgress::default();
                    let ready = wallet.run(grant, 32, |effect| pages.prepare(effect, &mut receipt)).unwrap().unwrap().output.unwrap();
                    wallet.post(receipt).unwrap();
                    if ready { break; }
                }
                pages.push(Triangle { points: [vertices[face[0]],vertices[face[i]],vertices[face[i+1]]], primitive: side as u32, tint: [side as f32,0.,0.,1.] }).unwrap();
            }}
        }
        let sources = ["subject", "cutter"].into_iter().enumerate().map(|(i, role)| serde_json::from_value(serde_json::json!({"id":format!("s{i}"),"assetUrl":"/solid.glb","role":role})).unwrap()).collect();
        let model = super::super::model::IconSvgModel { origin: Some([0.;3]), sources, source_triangle_ranges: vec![0..12,12..24], funded_triangles: Some(pages), ..Default::default() };
        let mut plan = SolidCutPlan::new(&model).unwrap();
        let pair = loop {
            let demand = plan.demand().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
            let event = wallet.run(grant, 32, |effect| plan.step(&model, effect)).unwrap().unwrap().output.unwrap();
            wallet.post(plan.take_receipt()).unwrap();
            if let CutPlanStep::Pair(pair) = event { break pair; }
        };
        let mut cancelled = SolidCutFlow::new(&model, pair, 1024).unwrap();
        cancelled.cancel();
        assert!(cancelled.take().is_none());
        let _owners = cancelled.into_owners();
        let mut flow = SolidCutFlow::new(&model, pair, 1024).unwrap();
        assert!(flow.take().is_none());
        let short = RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
        assert!(!wallet.run(short, 32, |effect| flow.step(&model, effect)).unwrap().unwrap().output.unwrap());
        assert_eq!(flow.take_receipt(), RetainedCloneProgress::default());
        let mut done = false;
        for _ in 0..200_000 {
            let demand = flow.demand(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            done = wallet.run(grant, 32, |effect| flow.step(&model, effect)).unwrap().unwrap().output.unwrap();
            let receipt = flow.take_receipt(); assert!(receipt.fits(grant)); wallet.post(receipt).unwrap();
            if done { break; }
        }
        assert!(done);
        let (actual, output, _input, _cut) = flow.take().unwrap();
        assert_eq!(actual, pair);
        assert!(flow.take().is_none());
        let mut area = 0.0f64;
        let mut volume = 0.0f64;
        let mut seen = [false;2];
        for i in 0..output.len() {
            let triangle = output.get(i).unwrap();
            seen[triangle.primitive as usize] = true;
            let [a,b,c] = triangle.points.map(|point| point.map(f64::from));
            let cross = |x: [f64;3], y: [f64;3]| [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]];
            let sub = |x: [f64;3], y: [f64;3]| std::array::from_fn(|i| x[i]-y[i]);
            let normal = cross(sub(b,a), sub(c,a));
            area += normal.iter().map(|x| x*x).sum::<f64>().sqrt()/2.;
            volume += a.iter().zip(cross(b,c)).map(|(x,y)| x*y).sum::<f64>()/6.;
        }
        assert_eq!(seen, [true,true]);
        assert!((area-law["cases"][0]["area"].as_f64().unwrap()).abs() < 1e-5);
        assert!((volume.abs()-law["cases"][0]["volume"].as_f64().unwrap()).abs() < 1e-5);
    }

    #[test]
    fn funded_model_ranges_feed_cut_in_order_and_refuse_short_grants() {
        let tetra = [[0.,0.,0.], [1.,0.,0.], [0.,1.,0.], [0.,0.,1.]];
        let faces = [[0,2,1], [0,1,3], [0,3,2], [1,2,3]];
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 128 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut model = super::super::model::IconSvgModel::default();
        let mut funded = super::super::model::triangles::FundedTriangles::new(8).unwrap();
        for side in 0..2 {
            for face in faces {
                loop {
                    let demand = funded.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    let mut receipt = RetainedCloneProgress::default();
                    let ready = wallet.run(grant, 32, |effect| funded.prepare(effect, &mut receipt)).unwrap().unwrap().output.unwrap();
                    wallet.post(receipt).unwrap();
                    if ready { break; }
                }
                let points = face.map(|i| { let mut p = tetra[i]; p[0] += side as f32 * 0.25; p });
                funded.push(Triangle { points, primitive: side, tint: [side as f32, 0., 0., 1.] }).unwrap();
            }
        }
        model.funded_triangles = Some(funded);
        assert!(SolidCutInput::new(&model, [(0, 4), (3, 8)]).is_err());
        let mut input = SolidCutInput::new(&model, [(0, 4), (4, 8)]).unwrap();
        let short = RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() };
        assert!(!wallet.run(short, 32, |effect| input.step(&model, effect)).unwrap().unwrap().output.unwrap());
        assert_eq!(input.progress(), (0, 0, 4));
        assert_eq!(input.take_progress(), RetainedCloneProgress::default());
        let mut offer_refused = false;
        for _ in 0..100_000 {
            let demand = input.demand(256).unwrap();
            if input.reserved && input.builders[input.side].needs_triangle() && !offer_refused {
                let progress = input.progress();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes - 1, maximum_depth: demand.depth, ..Default::default() };
                assert!(!wallet.run(grant, 32, |effect| input.step(&model, effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(input.progress(), progress);
                assert_eq!(input.take_progress(), RetainedCloneProgress::default());
                offer_refused = true;
            }
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let done = wallet.run(grant, 32, |effect| input.step(&model, effect)).unwrap().unwrap().output.unwrap();
            let receipt = input.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            if done { break; }
        }
        assert_eq!(input.side, 2);
        assert!(offer_refused);
        assert!(input.styles[0].iter().all(|style| style.primitive == 0));
        assert!(input.styles[1].iter().all(|style| style.primitive == 1));
        assert!(input.take_cut().is_some());
        assert!(input.take_cut().is_none());
        let mut cancelled = SolidCutInput::new(&model, [(0, 4), (4, 8)]).unwrap();
        cancelled.cancel();
        assert!(wallet.run(short, 32, |effect| cancelled.step(&model, effect)).unwrap().unwrap().output.is_err());
        assert!(cancelled.take_cut().is_none());
    }

    #[test]
    fn staging_limit_refusal_retains_pending_and_retires_pages() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json")).unwrap();
        let faces: Vec<Vec<u32>> = serde_json::from_value(law["faces"].clone()).unwrap();
        let stock_input = input(serde_json::from_value(law["left"].clone()).unwrap(), &faces);
        let tool_input = input(serde_json::from_value(law["cases"][0]["right"].clone()).unwrap(), &faces);
        let mut cut = SolidCut::new(stock_input, tool_input, [Vec::new(), Vec::new()]);
        let mut staged = SolidCutStaging::new(1).unwrap();
        let triangle = Triangle { points: [[0.,0.,0.], [1.,0.,0.], [0.,1.,0.]], primitive: 4, tint: [1.,0.,0.,1.] };
        staged.pending = Some(triangle);
        let stock = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1<<20, maximum_capacity_bytes: 1<<20, maximum_release_bytes: 1<<20, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(stock, 1<<24);
        while staged.pending.is_some() {
            let demand = staged.demand(&cut, 256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            assert!(!wallet.run(grant, 32, |effect| staged.step(&mut cut, effect)).unwrap().unwrap().output.unwrap());
            let receipt = staged.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
        }
        assert_eq!(staged.len(), 1);
        staged.pending = Some(triangle);
        let demand = staged.demand(&cut, 256).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        assert!(wallet.run(grant, 32, |effect| staged.step(&mut cut, effect)).unwrap().unwrap().output.is_err());
        assert!(staged.pending.is_some());
        assert!(staged.take_pages().is_none());
        staged.cancel(&mut cut);
        loop {
            let demand = staged.retirement_demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth, ..Default::default() };
            let done = wallet.run(grant, 32, |effect| staged.retire_step(effect)).unwrap().unwrap().output.unwrap();
            let receipt = staged.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            if done { break; }
        }
        assert_eq!(staged.len(), 0);
        assert!(staged.take_pages().is_none());
    }

    #[test]
    fn cut_output_stages_funded_pages_with_box_oracle() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json")).unwrap();
        let faces: Vec<Vec<u32>> = serde_json::from_value(law["faces"].clone()).unwrap();
        let stock_input = input(serde_json::from_value(law["left"].clone()).unwrap(), &faces);
        let tool_input = input(serde_json::from_value(law["cases"][0]["right"].clone()).unwrap(), &faces);
        let styles = [vec![Style { primitive: 11, tint: [1.,0.,0.,1.] }; 12], vec![Style { primitive: 29, tint: [0.,1.,0.,1.] }; 12]];
        let mut cut = SolidCut::new(stock_input, tool_input, styles);
        let mut staged = SolidCutStaging::new(1024).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 256 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut refused = false;
        for _ in 0..100_000 {
            let demand = staged.demand(&cut, 256).unwrap();
            if staged.pending.is_some() && !refused {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_depth: demand.depth, ..Default::default() };
                let count = staged.len();
                assert!(!wallet.run(grant, 32, |effect| staged.step(&mut cut, effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(staged.len(), count);
                assert!(staged.take_pages().is_none());
                assert_eq!(staged.take_progress(), RetainedCloneProgress::default());
                refused = true;
            }
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let done = wallet.run(grant, 32, |effect| staged.step(&mut cut, effect)).unwrap().unwrap().output.unwrap();
            let receipt = staged.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            if done { break; }
        }
        assert!(staged.done && refused && staged.len() > 0);
        let mut pages = staged.take_pages().unwrap();
        assert!(staged.take_pages().is_none());
        let mut area = 0.0f64;
        let mut volume = 0.0f64;
        let mut seen = [false; 2];
        for index in 0..pages.len() {
            let face = pages.get(index).unwrap();
            let owner = match face.primitive { 11 => 0, 29 => 1, _ => panic!("unknown style") };
            assert_eq!(face.tint, if owner == 0 { [1.,0.,0.,1.] } else { [0.,1.,0.,1.] });
            seen[owner] = true;
            let [a,b,c] = face.points.map(|point| point.map(f64::from));
            let cross = |x: [f64;3], y: [f64;3]| [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]];
            let sub = |x: [f64;3], y: [f64;3]| -> [f64;3] { std::array::from_fn(|i| x[i]-y[i]) };
            let normal = cross(sub(b,a), sub(c,a));
            area += normal.iter().map(|x| x*x).sum::<f64>().sqrt()/2.;
            volume += a.iter().zip(cross(b,c)).map(|(x,y)| x*y).sum::<f64>()/6.;
        }
        assert_eq!(seen, [true, true]);
        assert!((area-law["cases"][0]["area"].as_f64().unwrap()).abs() < 1e-5);
        assert!((volume.abs()-law["cases"][0]["volume"].as_f64().unwrap()).abs() < 1e-5);
        loop {
            let demand = pages.retirement_demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let mut receipt = RetainedCloneProgress::default();
            let done = wallet.run(grant, 32, |effect| pages.retire(effect, &mut receipt)).unwrap().unwrap().output.unwrap();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            if done { break; }
        }
        assert_eq!(pages.len(), 0);
    }

    #[test]
    fn native_cut_maps_stock_and_tool_style_with_box_oracle() {
        let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../🔨️modules/🧊️3d/🥽️mesh/🧪️tests/🧫️fixtures/🛠️modeling/➖️convex-difference.json")).unwrap();
        let faces: Vec<Vec<u32>> = serde_json::from_value(law["faces"].clone()).unwrap();
        let stock = input(serde_json::from_value(law["left"].clone()).unwrap(), &faces);
        let tool = input(serde_json::from_value(law["cases"][0]["right"].clone()).unwrap(), &faces);
        let styles = [vec![Style { primitive: 11, tint: [1.,0.,0.,1.] }; 12], vec![Style { primitive: 29, tint: [0.,1.,0.,1.] }; 12]];
        let mut cut = SolidCut::new(stock, tool, styles);
        let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 256 };
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut area = 0.0f64;
        let mut volume = 0.0f64;
        let mut seen = [false; 2];
        let mut refused = false;
        for _ in 0..100_000 {
            if cut.output.is_some() && !refused {
                let progress = cut.progress();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: std::mem::size_of::<Triangle>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                let step = wallet.run(grant, 32, |effect| cut.step(effect)).unwrap().unwrap().output.unwrap();
                assert!(matches!(step, SolidCutStep::Working));
                assert_eq!(cut.progress(), progress);
                wallet.post(cut.take_progress()).unwrap();
                refused = true;
            }
            let demand = cut.demand(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let step = wallet.run(grant, 32, |effect| cut.step(effect)).unwrap().unwrap().output.unwrap();
            let receipt = cut.take_progress();
            assert!(receipt.fits(grant));
            wallet.post(receipt).unwrap();
            match step {
                SolidCutStep::Working => {},
                SolidCutStep::Done => break,
                SolidCutStep::Cancelled => panic!("cut cancelled"),
                SolidCutStep::Triangle(face) => {
                    let owner = match face.primitive { 11 => 0, 29 => 1, _ => panic!("unknown style") };
                    assert_eq!(face.tint, if owner == 0 { [1.,0.,0.,1.] } else { [0.,1.,0.,1.] });
                    seen[owner] = true;
                    let [a,b,c] = face.points.map(|point| point.map(f64::from));
                    let cross = |x: [f64;3], y: [f64;3]| [x[1]*y[2]-x[2]*y[1],x[2]*y[0]-x[0]*y[2],x[0]*y[1]-x[1]*y[0]];
                    let sub = |x: [f64;3], y: [f64;3]| -> [f64;3] { std::array::from_fn(|i| x[i]-y[i]) };
                    let normal = cross(sub(b,a), sub(c,a));
                    area += normal.iter().map(|x| x*x).sum::<f64>().sqrt()/2.;
                    volume += a.iter().zip(cross(b,c)).map(|(x,y)| x*y).sum::<f64>()/6.;
                }
            }
        }
        assert!(cut.done && refused && seen == [true, true]);
        assert!((area-law["cases"][0]["area"].as_f64().unwrap()).abs() < 1e-5);
        assert!((volume.abs()-law["cases"][0]["volume"].as_f64().unwrap()).abs() < 1e-5);
        cut.cancel();
        let grant = RetainedCloneGrant { maximum_items: 1, ..wallet.remaining() };
        assert!(matches!(wallet.run(grant, 1, |effect| cut.step(effect)).unwrap().unwrap().output.unwrap(), SolidCutStep::Cancelled));
    }
}
