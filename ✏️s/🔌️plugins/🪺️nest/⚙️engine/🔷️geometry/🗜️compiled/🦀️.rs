//! 🗜️ A validated problem compiled for solving: flattened part shapes, their allowed orientations per
//! stock, stock borders and obstacles, and the clearances between them.

use crate::problem::{Contour, PlanarPart, PlanarProblem, Point, Rotation};
use crate::shape::{Aabb, Circle, PolePreparation, Polygon};
use semio_s_plugin_nest_foundation::{trig, InstanceId, NestRefusal, ProblemMapping};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

#[path = "🪡️compiled-ring/🦀️.rs"]
mod compiled_ring;
#[path = "🏗️part-geometry/🦀️.rs"]
mod part_geometry;
#[path = "♻️stock-comparison/🦀️.rs"]
mod stock_comparison;
#[path = "🏗️stock-preparation/🦀️.rs"]
mod stock_preparation;
#[path = "🧭️part-orientations/🦀️.rs"]
mod part_orientations;

use compiled_ring::PartComparison;
use part_geometry::{PartBasePreparation, PartGeometry};
use part_orientations::PartPreparation;
use stock_comparison::StockComparison;
use stock_preparation::StockPreparation;

/// 🤏️ Separation demanded where the rules allow touching.
pub const CONTACT: f64 = 1e-7;
/// 🪟️ How far a part may stick out of a sheet: absorbs the contacts that add up along a full row.
pub const PLAY: f64 = 1e-4;
/// 🔢️ Most copies one problem may ask for.
pub const MAX_INSTANCES: usize = 100_000;
const FREE_SAMPLES: usize = 24;
const ANGLE_EPSILON: f64 = 1e-7;
const CONTOUR_WORK_BATCH: usize = 32;
const INSTANCE_WORK_BATCH: usize = 256;

/// 🧭️ A part under one rotation and mirroring, about the part origin.
#[derive(Debug)]
pub struct Oriented {
    pub angle: f64,
    pub mirrored: bool,
    pub polygon: Polygon,
    pub bounds: Aabb,
    pub poles: Vec<Circle>,
}

/// 🧱️ One compiled part.
#[derive(Debug)]
pub struct Part {
    /// ✂️ Outline counter-clockwise, then holes clockwise.
    pub rings: Arc<[Vec<Point>]>,
    pub area: f64,
    pub cut_length: f64,
    /// 📐️ Extra clearance covering the flattening error of curved boundaries.
    pub slack: f64,
    pub base: Arc<Oriented>,
    /// 🔄️ Allowed orientations per stock index; empty where the part may not go there.
    pub orientations: Vec<Vec<Arc<Oriented>>>,
    orientations_by_key: BTreeMap<(u64, bool), Arc<Oriented>>,
}

impl Part {
    /// 🔄️ The part under an arbitrary rotation and mirroring.
    pub fn orient(&self, angle: f64, mirrored: bool) -> Arc<Oriented> {
        orient(&self.base, angle, mirrored)
    }

}

/// 🚧️ A region of a sheet no part may enter, with the clearance around it.
#[derive(Debug)]
pub struct Obstacle {
    pub polygon: Polygon,
    pub clearance: f64,
    /// 💎️ Parts requiring more than this grade must avoid the region; `None` blocks every part.
    pub grade: Option<u32>,
}

/// 🗒️ One compiled sheet type.
#[derive(Debug)]
pub struct Stock {
    /// ▫️ Usable box: the sheet bounds, shrunk by the margins when the outline is a rectangle.
    pub inner: Aabb,
    /// 🔶️ Outline of a non rectangular sheet.
    pub border: Option<Polygon>,
    pub border_clearance: f64,
    pub obstacles: Vec<Obstacle>,
    pub area: f64,
    pub bounds: Aabb,
}

/// 🗜️ The compiled problem.
#[derive(Debug)]
pub struct Model {
    pub problem: PlanarProblem,
    pub parts: Vec<Part>,
    pub stock: Vec<Arc<Stock>>,
    pub instances: Vec<InstanceId>,
}

fn retire_part(parts: &mut Vec<Part>) -> bool {
    let Some(part) = parts.last_mut() else { return false; };
    if let Some(orientations) = part.orientations.last_mut() {
        if orientations.pop().is_some() { return true; }
        part.orientations.pop();
        return true;
    }
    if part.orientations_by_key.pop_first().is_some() { return true; }
    parts.pop();
    true
}

fn retire_stock(stock: &mut Vec<Arc<Stock>>) -> bool {
    let Some(sheet) = stock.last_mut() else { return false; };
    if let Some(sheet) = Arc::get_mut(sheet) {
        if sheet.obstacles.pop().is_some() { return true; }
    }
    stock.pop();
    true
}

fn retire_edges(contour: &mut Contour) -> bool {
    let len = contour.edges.len();
    contour.edges.truncate(len.saturating_sub(64));
    len != 0
}

fn retire_contours(contours: &mut Vec<Contour>) -> bool {
    if contours.last_mut().is_some_and(retire_edges) { return true; }
    contours.pop().is_some()
}

fn retire_problem(problem: &mut PlanarProblem) -> bool {
    if let Some(part) = problem.parts.last_mut() {
        if retire_edges(&mut part.outline) || retire_contours(&mut part.holes) { return true; }
        problem.parts.pop();
        return true;
    }
    let Some(stock) = problem.stock.last_mut() else { return false; };
    if retire_edges(&mut stock.outline) || retire_contours(&mut stock.holes) || retire_contours(&mut stock.defects) {
        return true;
    }
    if stock.zones.last_mut().is_some_and(|zone| retire_edges(&mut zone.contour)) || stock.zones.pop().is_some() {
        return true;
    }
    problem.stock.pop();
    true
}

/// 🧹️ An exclusive model being retired; it must not be used for solving after this begins.
pub struct ModelRetirement<'a> {
    model: &'a mut Model,
}

impl ModelRetirement<'_> {
    /// ⏱️ Retires up to `budget` logical entries; nested drops and allocations are not time bounded.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget {
            if !retire_part(&mut self.model.parts) && !retire_stock(&mut self.model.stock) && !retire_problem(&mut self.model.problem) && self.model.instances.pop().is_none() { break; }
            spent += 1;
        }
        (spent, self.model.parts.is_empty() && self.model.stock.is_empty() && self.model.problem.parts.is_empty() && self.model.problem.stock.is_empty() && self.model.instances.is_empty())
    }
}

/// 🔄️ Mirrors (x to -x), then rotates.
#[inline]
pub fn transform(p: Point, sin: f64, cos: f64, mirrored: bool) -> Point {
    let x = if mirrored { -p[0] } else { p[0] };
    [x * cos - p[1] * sin, x * sin + p[1] * cos]
}

fn orient(base: &Oriented, angle: f64, mirrored: bool) -> Arc<Oriented> {
    let (sin, cos) = trig::sin_cos(angle);
    let map = |p: Point| transform(p, sin, cos, mirrored);
    let polygon = base.polygon.mapped(map);
    Arc::new(Oriented { angle, mirrored, bounds: polygon.aabb(), poles: base.poles.iter().map(|c| Circle { centre: map(c.centre), radius: c.radius }).collect(), polygon })
}

fn same_angle(a: f64, b: f64) -> bool {
    let difference = (a - b).rem_euclid(TAU);
    difference < ANGLE_EPSILON || TAU - difference < ANGLE_EPSILON
}

fn finite_point(p: Point) -> bool {
    p[0].is_finite() && p[1].is_finite() && p[0].abs() < 1e9 && p[1].abs() < 1e9
}

fn finite_edge(edge: crate::problem::Edge) -> bool {
    match edge {
        crate::problem::Edge::Line { to } => finite_point(to),
        crate::problem::Edge::Arc { to, bulge } => finite_point(to) && bulge.is_finite() && bulge.abs() < 1e4,
        crate::problem::Edge::Quadratic { control, to } => finite_point(control) && finite_point(to),
        crate::problem::Edge::Cubic { first, second, to } => finite_point(first) && finite_point(second) && finite_point(to),
    }
}

fn non_negative(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

/// ✅️ Whether `angle` (mirrored or not) is one the rules permit for the part, grain aside.
pub fn rotation_allowed(part: &PlanarPart, angle: f64) -> bool {
    match &part.rotation {
        Rotation::Fixed => same_angle(angle, 0.0),
        Rotation::Step(step) => {
            let k = (angle / step).round();
            same_angle(angle, k * step)
        }
        Rotation::List(angles) => angles.iter().any(|&a| same_angle(angle, a)),
        Rotation::Free => true,
    }
}

/// 🌾️ Whether the part grain lies along the sheet grain.
pub fn grain_aligned(part: &PlanarPart, sheet: Option<f64>, angle: f64, mirrored: bool) -> bool {
    match (part.grain, sheet) {
        (Some(grain), Some(sheet)) => {
            let turned = if mirrored { PI - grain } else { grain } + angle;
            let difference = (turned - sheet).rem_euclid(PI);
            difference < 1e-6 || PI - difference < 1e-6
        }
        _ => true,
    }
}

fn candidate_angles(part: &PlanarPart, sheet_grain: Option<f64>) -> Vec<f64> {
    match &part.rotation {
        Rotation::Fixed => vec![0.0],
        Rotation::Step(step) => {
            let count = ((TAU / step).round() as usize).clamp(1, 360);
            (0..count).map(|k| k as f64 * step).collect()
        }
        Rotation::List(angles) => angles.clone(),
        Rotation::Free => match (part.grain, sheet_grain) {
            (Some(grain), Some(sheet)) => vec![sheet - grain, sheet - grain + PI, sheet + grain - PI, sheet + grain],
            _ => (0..FREE_SAMPLES).map(|k| k as f64 * (TAU / FREE_SAMPLES as f64)).collect(),
        },
    }
}

/// 🤝️ Whether material, thickness and the allowed list let the part use the stock.
pub fn stock_usable(problem: &PlanarProblem, part: usize, stock: usize) -> bool {
    let (part, sheet) = (&problem.parts[part], &problem.stock[stock]);
    let material = part.material.is_none() || sheet.material.is_none() || part.material == sheet.material;
    let thickness = match (part.thickness, sheet.thickness) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-6,
        _ => true,
    };
    let listed = part.allows_stock(stock as u32);
    material && thickness && listed
}

impl Obstacle {
    /// 🚫️ Whether a part with this requirement must stay off the region.
    #[inline]
    pub fn blocks(&self, minimum_grade: Option<u32>) -> bool {
        self.grade.is_none_or(|grade| minimum_grade.is_some_and(|least| least > grade))
    }
}

fn prior_indices(mapping: &[Option<u32>], len: usize) -> Vec<Option<usize>> {
    let mut previous = vec![None; len];
    for (old, new) in mapping.iter().enumerate() {
        if let Some(position) = new.and_then(|index| previous.get_mut(index as usize)) {
            *position = Some(old);
        }
    }
    previous
}

#[derive(Clone)]
enum PreviousModel<'a> { Borrowed(&'a Model), Shared(Arc<Model>) }

impl std::ops::Deref for PreviousModel<'_> {
    type Target = Model;
    fn deref(&self) -> &Model { match self { Self::Borrowed(model) => model, Self::Shared(model) => model } }
}

/// ⏳️ Incremental compilation of stock geometry and part orientations.
pub struct ModelPreparation<'a> {
    problem: Option<Arc<PlanarProblem>>,
    stock_comparison: Option<StockComparison>,
    stock_preparation: Option<StockPreparation>,
    part_comparison: Option<(usize, PartComparison)>,
    part_base: Option<PartBasePreparation>,
    part_preparation: Option<PartPreparation>,
    previous_stock: Option<(PreviousModel<'a>, Vec<Option<usize>>)>,
    previous_parts: Option<(PreviousModel<'a>, Vec<Option<usize>>)>,
    stock: Vec<Arc<Stock>>,
    parts: Vec<Part>,
    instances: Vec<InstanceId>,
    instance_part: usize,
    instance_copy: u32,
}

/// 🧹️ Retains a stopped compilation while its completed rows and input are retired.
pub struct ModelPreparationRetirement<'a> {
    preparation: ModelPreparation<'a>,
}

impl ModelPreparationRetirement<'_> {
    /// ⏱️ Retires at most `budget` logical entries, returning the count and whether they are exhausted.
    /// An entry may release nested allocations or the last reference to shared geometry.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && self.preparation.retire_one() { spent += 1; }
        (spent, self.preparation.retired())
    }
}

impl<'a> ModelPreparation<'a> {
    /// 🧹️ Stops compilation and retains its ownership for incremental retirement.
    pub fn into_retirement(self) -> ModelPreparationRetirement<'a> {
        ModelPreparationRetirement { preparation: self }
    }

    fn retired(&self) -> bool {
        self.stock.is_empty() && self.parts.is_empty() && self.instances.is_empty() && self.problem.is_none() && self.previous_stock.is_none() && self.previous_parts.is_none() && self.stock_preparation.is_none() && self.stock_comparison.is_none() && self.part_comparison.is_none() && self.part_base.is_none() && self.part_preparation.is_none()
    }

    fn retire_one(&mut self) -> bool {
        if self.part_comparison.take().is_some() { return true; }
        if self.instances.pop().is_some() { return true; }
        if let Some(preparation) = &mut self.part_base {
            if preparation.retire_one() { return true; }
            self.part_base = None;
            return true;
        }
        if let Some(preparation) = &mut self.part_preparation {
            if preparation.retire_one() { return true; }
            self.part_preparation = None;
            return true;
        }
        if let Some(preparation) = &mut self.stock_preparation {
            if preparation.retire_one() { return true; }
            self.stock_preparation = None;
            return true;
        }
        if self.stock_comparison.take().is_some() { return true; }
        if retire_part(&mut self.parts) || retire_stock(&mut self.stock) { return true; }
        if let Some(problem) = &mut self.problem {
            if retire_problem(Arc::get_mut(problem).expect("stock preparation retires first")) { return true; }
            self.problem = None;
            return true;
        }
        for indices in [&mut self.previous_stock, &mut self.previous_parts] {
            if let Some((_, mapping)) = indices {
                if mapping.pop().is_some() { return true; }
                *indices = None;
                return true;
            }
        }
        false
    }

    /// 🌱️ Validates the problem-wide rules and prepares compilation.
    pub fn new(problem: PlanarProblem, previous: Option<(&'a Model, &'a ProblemMapping)>) -> Result<Self, NestRefusal> {
        Self::from_previous(problem, previous.map(|(model, mapping)| (PreviousModel::Borrowed(model), mapping)))
    }

    fn from_previous(problem: PlanarProblem, previous: Option<(PreviousModel<'a>, &ProblemMapping)>) -> Result<Self, NestRefusal> {
        let rules = &problem.rules;
        if problem.parts.is_empty() || problem.stock.is_empty() { return Err(NestRefusal::EmptyProblem); }
        if !non_negative(rules.spacing) || !non_negative(rules.kerf) || !rules.tolerance.is_finite() || rules.tolerance <= 0.0 {
            return Err(NestRefusal::InvalidRules { reason: "spacing-kerf-tolerance" });
        }
        let total: u64 = problem.parts.iter().map(|p| u64::from(p.quantity)).sum();
        if total > MAX_INSTANCES as u64 { return Err(NestRefusal::TooManyInstances); }
        let previous_stock = previous.as_ref().filter(|(model, _)| model.problem.rules.tolerance == rules.tolerance && model.problem.rules.guillotine == rules.guillotine)
            .map(|(model, mapping)| (model.clone(), prior_indices(&mapping.stock, problem.stock.len())));
        let previous_parts = previous.as_ref().filter(|(model, _)| model.problem.rules.tolerance == rules.tolerance && model.problem.rules.part_in_hole == rules.part_in_hole)
            .map(|(model, mapping)| (model.clone(), prior_indices(&mapping.parts, problem.parts.len())));
        Ok(Self { stock: Vec::with_capacity(problem.stock.len()), parts: Vec::with_capacity(problem.parts.len()), instances: Vec::with_capacity(total as usize), instance_part: 0, instance_copy: 0, problem: Some(Arc::new(problem)), stock_comparison: None, stock_preparation: None, part_comparison: None, part_base: None, part_preparation: None, previous_stock, previous_parts })
    }

    fn stock_step(&mut self) -> Result<(), NestRefusal> {
        let problem = self.problem.as_ref().unwrap();
        let index = self.stock.len();
        let refuse = |reason| NestRefusal::InvalidStock { stock: index as u32, reason };
        if let Some(preparation) = &mut self.stock_preparation {
            if let Some(stock) = preparation.advance().map_err(refuse)? {
                self.stock_preparation = None;
                self.stock.push(Arc::new(stock));
            }
            return Ok(());
        }
        let sheet = &problem.stock[index];
        let margins = sheet.margins;
        if ![margins.left, margins.right, margins.bottom, margins.top, sheet.cost].into_iter().all(non_negative) {
            return Err(refuse("margins-cost"));
        }
        let prior = self.previous_stock.as_ref().and_then(|(model, indices)| {
            let old = indices[index]?;
            Some((model.problem.stock.get(old)?, &model.stock[old]))
        });
        if let Some((old, stock)) = prior {
            let comparison = self.stock_comparison.get_or_insert_with(StockComparison::default);
            match comparison.advance(old, sheet) {
                None => return Ok(()),
                Some(true) => {
                    self.stock_comparison = None;
                    self.stock.push(stock.clone());
                    return Ok(());
                }
                Some(false) => self.stock_comparison = None,
            }
        }
        self.stock_preparation = Some(StockPreparation::new(problem.clone(), index));
        Ok(())
    }

    fn start_part(&mut self) -> Result<(), NestRefusal> {
        let problem = self.problem.as_ref().unwrap();
        let index = self.parts.len();
        let source = &problem.parts[index];
        let refuse = |reason| NestRefusal::InvalidPart { part: index as u32, reason };
        if !non_negative(source.spacing) || !source.value.is_finite() {
            return Err(refuse("spacing-value"));
        }
        match &source.rotation {
            Rotation::Step(step) if !(step.is_finite() && *step > 1e-3) => return Err(refuse("rotation-step")),
            Rotation::List(angles) if angles.is_empty() || angles.iter().any(|a| !a.is_finite()) => return Err(refuse("rotation-list")),
            _ => {}
        }
        let prior = self.previous_parts.as_ref().and_then(|(model, indices)| {
            let old = indices[index]?;
            model.parts.get(old).map(|_| old)
        });
        if let Some(old) = prior {
            self.part_comparison = Some((old, PartComparison::default()));
        } else {
            self.part_base = Some(PartBasePreparation::new(index));
        }
        Ok(())
    }

    fn orient_part(&self, geometry: PartGeometry, prior: Option<usize>) -> PartPreparation {
        let problem = self.problem.as_ref().unwrap();
        let part = Part {
            rings: geometry.rings, area: geometry.area, cut_length: geometry.cut_length,
            slack: geometry.slack, base: geometry.base, orientations: Vec::with_capacity(problem.stock.len()), orientations_by_key: BTreeMap::new(),
        };
        let poles = prior.is_none().then(|| PolePreparation::new(&part.base.polygon, 24));
        PartPreparation::new(part, prior, poles)
    }

    fn part_step(&mut self) -> Result<(), NestRefusal> {
        let problem = self.problem.as_ref().unwrap();
        if let Some((old, comparison)) = &mut self.part_comparison {
            let old = *old;
            let part = self.parts.len();
            let previous = &self.previous_parts.as_ref().unwrap().0;
            let prior = &previous.parts[old];
            let outcome = (0..CONTOUR_WORK_BATCH).find_map(|_| comparison.advance(&previous.problem.parts[old], &problem.parts[part]));
            if let Some(equal) = outcome {
                self.part_comparison = None;
                if equal {
                    let geometry = PartGeometry {
                        rings: prior.rings.clone(), area: prior.area, cut_length: prior.cut_length, slack: prior.slack, base: prior.base.clone(),
                    };
                    self.part_preparation = Some(self.orient_part(geometry, Some(old)));
                } else {
                    self.part_base = Some(PartBasePreparation::new(part));
                }
            }
            return Ok(());
        }
        if let Some(base) = &mut self.part_base {
            let part = self.parts.len() as u32;
            for _ in 0..CONTOUR_WORK_BATCH {
                if let Some(geometry) = base.advance(problem).map_err(|reason| NestRefusal::InvalidPart { part, reason })? {
                    self.part_base = None;
                    self.part_preparation = Some(self.orient_part(geometry, None));
                    break;
                }
            }
            return Ok(());
        }
        let Some(preparation) = &mut self.part_preparation else { return self.start_part(); };
        let prior = preparation.prior_part.and_then(|index| self.previous_parts.as_ref()?.0.parts.get(index));
        if preparation.advance(problem, self.parts.len(), prior) {
            self.parts.push(self.part_preparation.take().unwrap().part);
        }
        Ok(())
    }

    /// ⏱️ Advances stock preparation and part orientation until the caller yields or the model is ready.
    pub fn advance(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Result<Option<Model>, NestRefusal> {
        loop {
            let Some(problem) = &self.problem else { return Ok(None); };
            if self.stock.len() < problem.stock.len() {
                let index = self.stock.len();
                for _ in 0..CONTOUR_WORK_BATCH {
                    self.stock_step()?;
                    if self.stock.len() != index { break; }
                }
            } else if self.parts.len() < problem.parts.len() {
                self.part_step()?;
            } else if self.instance_part < problem.parts.len() {
                for _ in 0..INSTANCE_WORK_BATCH {
                    let Some(part) = problem.parts.get(self.instance_part) else { break; };
                    if self.instance_copy == part.quantity {
                        self.instance_part += 1;
                        self.instance_copy = 0;
                    } else {
                        self.instances.push(InstanceId::new(self.instance_part as u32, self.instance_copy));
                        self.instance_copy += 1;
                    }
                }
            } else {
                let problem = Arc::into_inner(self.problem.take().unwrap()).expect("geometry preparation releases its input");
                return Ok(Some(Model {
                    problem, parts: std::mem::take(&mut self.parts), stock: std::mem::take(&mut self.stock), instances: std::mem::take(&mut self.instances),
                }));
            }
            if should_yield() { return Ok(None); }
        }
    }
}

impl ModelPreparation<'static> {
    /// ♻️ Starts compilation while retaining a shared prior model and owned mapping indices.
    pub fn with_shared_previous(problem: PlanarProblem, previous: Arc<Model>, mapping: &ProblemMapping) -> Result<Self, NestRefusal> {
        Self::from_previous(problem, Some((PreviousModel::Shared(previous), mapping)))
    }
}

impl Model {
    /// 🧹️ Borrows this model exclusively for retirement, after its users have stopped solving.
    pub fn retirement(&mut self) -> ModelRetirement<'_> {
        ModelRetirement { model: self }
    }

    /// 🏗️ Validates and compiles.
    pub fn new(problem: PlanarProblem) -> Result<Self, NestRefusal> {
        Self::compile(problem, None)
    }

    /// ♻️ Compiles while sharing unchanged stock and part geometry across mapped identities.
    pub fn compile(problem: PlanarProblem, previous: Option<(&Self, &ProblemMapping)>) -> Result<Self, NestRefusal> {
        Ok(ModelPreparation::new(problem, previous)?.advance(&mut || false)?.expect("uncapped compilation finishes"))
    }

    /// 📏️ Least distance allowed between copies of two parts.
    #[inline]
    pub fn gap(&self, a: usize, b: usize) -> f64 {
        let rules = &self.problem.rules;
        let spacing = if rules.common_line { 0.0 } else { rules.spacing.max(self.problem.parts[a].spacing).max(self.problem.parts[b].spacing) };
        let gap = rules.kerf + spacing + self.parts[a].slack + self.parts[b].slack;
        if gap > 0.0 {
            gap - 1e-8
        } else {
            CONTACT
        }
    }

    /// 🗂️ Index into `instances` of an instance.
    pub fn index_of(&self, instance: InstanceId) -> Option<usize> {
        self.instances.binary_search(&instance).ok()
    }
}
