//! ✅️ The independent exact check of a layout. It shares no geometry with the solver: its own
//! flattening (ten times finer), its own transforms, segment tests, containment and rule tests.
//! Pair tests use a conservative sweep of independently computed bounds.

use crate::compiled::Model;
use crate::layout::PlanarPlacement;
use crate::problem::{Contour, PlanarPart, PlanarProblem, Point, Rotation};
use semio_s_plugin_nest_foundation::violation_order::AuditOrdering;
use semio_s_plugin_nest_foundation::{trig, InstanceId, StockId, Violation, ViolationKind};
use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::f64::consts::{PI, TAU};

/// 🪟️ How far material may stick out of a sheet (a tenth of a micrometre).
const PLAY: f64 = 1e-4;

type Ring = Vec<Point>;
type Bounds = AuditBounds;
type Region = AuditRegion;

use semio_s_plugin_nest_geometry::audit::{AuditBorderTraversal, AuditRegionPreparation, ConflictTraversal};
pub use semio_s_plugin_nest_geometry::audit::{AuditBounds, AuditConflictCursor, AuditConflictResult, AuditGuillotineCursor, AuditGuillotineRetirement, AuditRegion, AuditSweepCursor, AuditSweepRetirement};

#[cfg(test)]
fn sweep_candidates(bounds: &[Bounds], gap: f64, mut visit: impl FnMut(usize, usize)) {
    let mut cursor = AuditSweepCursor::new(bounds.to_vec(), gap);
    while !cursor.advance(usize::MAX, &mut visit).1 {}
}

/// 🔶️ Material bounded by rings (even-odd).
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "🏗️preparation/🦀️.rs"]
mod preparation;
pub use preparation::{AuditorPreparation, AuditorPreparationRetirement};
#[path = "🧹️retirement/🦀️.rs"]
mod retirement;
pub use retirement::{AuditPairRetirement, AuditPreparationRetirement, AuditPreparedRetirement};

struct Sheet {
    outline: Ring,
    rectangle: Option<Bounds>,
    holes: Vec<Region>,
    defects: Vec<Region>,
    zones: Vec<(u32, Region)>,
}

struct Shape {
    rings: Vec<Ring>,
}

/// 📌️ A placement already checked and where its material is.
struct Seat {
    placement: PlanarPlacement,
    region: Region,
}

enum ProblemSource {
    Owned(PlanarProblem),
    Shared(Arc<Model>),
    Released,
}

impl std::ops::Deref for ProblemSource {
    type Target = PlanarProblem;
    fn deref(&self) -> &PlanarProblem {
        match self { Self::Owned(problem) => problem, Self::Shared(model) => &model.problem, Self::Released => panic!("retired auditor source") }
    }
}

impl ProblemSource {
    fn release_shared(&mut self) -> bool {
        if matches!(self, Self::Shared(_)) { *self = Self::Released; true } else { false }
    }
}

/// 🕵️ The check of one problem; [`Auditor::audit`] re-examines only what changed since its last call.
pub struct Auditor {
    problem: ProblemSource,
    shapes: Vec<Shape>,
    sheets: Vec<Sheet>,
    seats: BTreeMap<InstanceId, Seat>,
}

enum IndividualStage { Basic, Border, Holes, Defects, Zones, Done }

struct IndividualAudit {
    placement: PlanarPlacement,
    stage: IndividualStage,
    index: usize,
    border: Option<AuditBorderTraversal>,
    conflict: Option<ConflictTraversal>,
    findings: Vec<ViolationKind>,
}

impl IndividualAudit {
    fn new(placement: PlanarPlacement) -> Self {
        Self { placement, stage: IndividualStage::Basic, index: 0, border: None, conflict: None, findings: Vec::new() }
    }

    fn advance(&mut self, auditor: &Auditor, region: &Region, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        let part = &auditor.problem.parts[self.placement.instance.part as usize];
        let stock = &auditor.problem.stock[self.placement.stock.stock as usize];
        let sheet = &auditor.sheets[self.placement.stock.stock as usize];
        let margins = stock.margins;
        let widest = margins.left.max(margins.right).max(margins.bottom).max(margins.top);
        while spent < budget && !matches!(self.stage, IndividualStage::Done) {
            match self.stage {
                IndividualStage::Basic => {
                    self.findings.extend(auditor.alone_basics(&self.placement));
                    self.stage = IndividualStage::Border;
                }
                IndividualStage::Border => {
                    if let Some(bounds) = &sheet.rectangle {
                        let low = [bounds.low[0] + margins.left, bounds.low[1] + margins.bottom];
                        let high = [bounds.high[0] - margins.right, bounds.high[1] - margins.top];
                        if (0..2).any(|k| region.bounds().low[k] < low[k] - PLAY || region.bounds().high[k] > high[k] + PLAY) { self.findings.push(ViolationKind::OutsideStock); }
                        self.stage = IndividualStage::Holes;
                    } else if let Some(border) = &mut self.border {
                        let (_, result) = border.advance(region, &sheet.outline, 1);
                        if let Some(outside) = result {
                            if outside { self.findings.push(ViolationKind::OutsideStock); }
                            self.border = None;
                            self.stage = IndividualStage::Holes;
                        }
                    } else {
                        self.border = Some(AuditBorderTraversal::new(widest, PLAY));
                    }
                }
                IndividualStage::Holes | IndividualStage::Defects | IndividualStage::Zones => {
                    if matches!(self.stage, IndividualStage::Zones) && part.minimum_grade.is_none() {
                        self.stage = IndividualStage::Done;
                        spent += 1;
                        continue;
                    }
                    let (target, gap) = match self.stage {
                        IndividualStage::Holes => (sheet.holes.get(self.index), widest),
                        IndividualStage::Defects => (sheet.defects.get(self.index), 0.0),
                        IndividualStage::Zones => (sheet.zones.get(self.index).and_then(|(grade, zone)| part.minimum_grade.filter(|least| grade < least).map(|_| zone)), 0.0),
                        _ => unreachable!(),
                    };
                    let len = match self.stage { IndividualStage::Holes => sheet.holes.len(), IndividualStage::Defects => sheet.defects.len(), _ => sheet.zones.len() };
                    if self.index == len {
                        self.index = 0;
                        self.stage = match self.stage { IndividualStage::Holes => IndividualStage::Defects, IndividualStage::Defects => IndividualStage::Zones, _ => IndividualStage::Done };
                    } else if let Some(target) = target {
                        if let Some(conflict) = &mut self.conflict {
                            let (_, result) = conflict.advance(region, target, 1);
                            if result != AuditConflictResult::Pending {
                                self.conflict = None;
                                if matches!(result, AuditConflictResult::Conflict(_)) {
                                    self.findings.push(if matches!(self.stage, IndividualStage::Zones) { ViolationKind::QualityZone } else { ViolationKind::Defect });
                                    self.index = 0;
                                    self.stage = if matches!(self.stage, IndividualStage::Zones) { IndividualStage::Done } else { IndividualStage::Zones };
                                } else { self.index += 1; }
                            }
                        } else { self.conflict = Some(ConflictTraversal::new(gap)); }
                    } else { self.index += 1; }
                }
                IndividualStage::Done => unreachable!(),
            }
            spent += 1;
        }
        (spent, matches!(self.stage, IndividualStage::Done))
    }
}

pub(crate) struct PlacementAdmission {
    region: Option<Region>, preparation: Option<AuditRegionPreparation>, individual: IndividualAudit, checked: Option<InstanceId>, conflict: Option<ConflictTraversal>,
}

impl PlacementAdmission {
    pub(crate) fn advance(&mut self, auditor: &mut Auditor) -> Option<bool> {
        use std::ops::Bound::{Excluded, Unbounded};
        if let Some(preparation) = &mut self.preparation {
            if preparation.advance(1).1 { self.region = self.preparation.take().unwrap().into_region().ok(); }
            return None;
        }
        let region = self.region.as_mut().unwrap();
        let placement = self.individual.placement;
        if !placement.hold.fixed() {
            if !self.individual.findings.is_empty() { return (!region.retire_one()).then_some(false); }
            if !matches!(self.individual.stage, IndividualStage::Done) {
                self.individual.advance(auditor, region, 1);
                return None;
            }
            if let Some((&id, seat)) = auditor.seats.range((self.checked.map_or(Unbounded, Excluded), Unbounded)).next() {
                if seat.placement.stock == placement.stock {
                    let traversal = self.conflict.get_or_insert_with(|| ConflictTraversal::new(auditor.gap(placement.instance.part as usize, id.part as usize)));
                    match traversal.advance(region, &seat.region, 1).1 {
                        AuditConflictResult::Pending => return None,
                        AuditConflictResult::Conflict(kind) => { self.individual.findings.push(kind); return None; }
                        AuditConflictResult::Clear => self.conflict = None,
                    }
                }
                self.checked = Some(id);
                return None;
            }
        }
        auditor.seats.insert(placement.instance, Seat { placement, region: self.region.take().unwrap() });
        Some(true)
    }

    pub(crate) fn retire_one(&mut self) -> bool { self.preparation.as_mut().is_some_and(AuditRegionPreparation::retire_one) || self.region.as_mut().is_some_and(Region::retire_one) }
}

/// 🌱️ Retained preparation of individual placements for a full layout check.
pub struct AuditPreparation<A, I: Iterator<Item = PlanarPlacement>> {
    auditor: A,
    layout: I,
    seats: BTreeMap<InstanceId, Seat>,
    current: Option<(Region, IndividualAudit)>,
    violations: Vec<Violation>,
    processed: usize,
    done: bool,
}

/// 📋️ Individual checks and seats prepared for the remaining whole-layout audit.
pub struct AuditPrepared<A> {
    auditor: A,
    seats: BTreeMap<InstanceId, Seat>,
    violations: Vec<Violation>,
}

struct AuditSheet {
    stock: StockId,
    rows: Vec<usize>,
    bounds: Vec<Bounds>,
    cursor: Option<AuditSweepCursor>,
    swept: bool,
    cut_bounds: Vec<Bounds>,
    cut_instances: Vec<InstanceId>,
    cut: Option<AuditGuillotineCursor>,
    cut_done: bool,
}

struct AuditGroup {
    sheets: BTreeSet<StockId>,
    count: usize,
    instances: Vec<InstanceId>,
}

/// 🌐️ Retained stock partition, broad-phase sweep and exact pair checks for prepared seats.
pub struct AuditPairPreparation<A> {
    auditor: A,
    pending: BTreeMap<InstanceId, Seat>,
    seats: Vec<Seat>,
    groups: BTreeMap<u32, (BTreeSet<StockId>, Vec<InstanceId>)>,
    group: Option<AuditGroup>,
    sheets: BTreeMap<StockId, Vec<usize>>,
    sheet: Option<AuditSheet>,
    pair: Option<(usize, usize, ConflictTraversal)>,
    violations: Vec<Violation>,
    gap: f64,
    ordering: Option<AuditOrdering>,
    done: bool,
    result_taken: bool,
}

impl<A: Borrow<Auditor>, I: Iterator<Item = PlanarPlacement>> AuditPreparation<A, I> {
    fn new(auditor: A, layout: I) -> Self {
        Self { auditor, layout, seats: BTreeMap::new(), current: None, violations: Vec::new(), processed: 0, done: false }
    }

    /// 📊️ Number of input placements examined, including refused or duplicate rows.
    pub fn processed(&self) -> usize { self.processed }

    /// 🚨️ Completed individual violations; the current seat and global checks may still be pending.
    pub fn violations(&self) -> &[Violation] { &self.violations }

    /// ⏱️ Advances at most `budget` seat, border or obstacle units. Seat geometry creation is synchronous.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            if let Some((region, individual)) = &mut self.current {
                let (_, done) = individual.advance(self.auditor.borrow(), region, 1);
                if done {
                    let (region, individual) = self.current.take().unwrap();
                    self.violations.extend(individual.findings.into_iter().map(|kind| Auditor::violation(kind, &individual.placement)));
                    self.seats.insert(individual.placement.instance, Seat { placement: individual.placement, region });
                }
                spent += 1;
                continue;
            }
            let Some(placement) = self.layout.next() else { self.done = true; break; };
            spent += 1;
            self.processed += 1;
            if let Some(kind) = self.auditor.borrow().known(&placement) {
                self.violations.push(Auditor::violation(kind, &placement));
                continue;
            }
            if self.seats.contains_key(&placement.instance) {
                self.violations.push(Auditor::violation(ViolationKind::Duplicate, &placement));
                continue;
            }
            let region = self.auditor.borrow().place(&placement);
            self.current = Some((region, IndividualAudit::new(placement)));
        }
        (spent, self.done)
    }

    /// 📤️ Transfers completed seats to the remaining check, or returns this preparation if unfinished.
    pub fn into_prepared(self) -> Result<AuditPrepared<A>, Self> {
        if !self.done { return Err(self); }
        Ok(AuditPrepared { auditor: self.auditor, seats: self.seats, violations: self.violations })
    }
}

impl<A: Borrow<Auditor>> AuditPrepared<A> {
    /// 🌱️ Starts retained stock partitioning and pair traversal.
    pub fn into_pairs(self) -> AuditPairPreparation<A> {
        let gap = self.auditor.borrow().maximum_gap();
        AuditPairPreparation { auditor: self.auditor, pending: self.seats, seats: Vec::new(), groups: BTreeMap::new(), group: None, sheets: BTreeMap::new(), sheet: None, pair: None, violations: self.violations, gap, ordering: None, done: false, result_taken: false }
    }

    /// ✅️ Runs the remaining pair and global checks and orders the complete violations synchronously.
    pub fn finish(self) -> Vec<Violation> {
        let mut pairs = self.into_pairs();
        while !pairs.advance(usize::MAX).1 {}
        pairs.into_violations().ok().unwrap()
    }
}

impl<A: Borrow<Auditor>> AuditPairPreparation<A> {
    /// 🚨️ Violations found so far; a partial traversal is not a complete audit.
    pub fn violations(&self) -> &[Violation] { &self.violations }

    /// ⏱️ Advances stock partitioning, sweep or pair checks by at most `budget` logical units.
    /// Sweep sorting, indexed-edge searches and individual geometry predicates remain synchronous.
    pub fn advance(&mut self, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            if let Some((a, b, traversal)) = &mut self.pair {
                let first = &self.seats[*a];
                let second = &self.seats[*b];
                let (used, result) = traversal.advance(&first.region, &second.region, 1);
                if result != AuditConflictResult::Pending {
                    if let AuditConflictResult::Conflict(kind) = result {
                        let mut instances = vec![first.placement.instance, second.placement.instance];
                        instances.sort_unstable();
                        self.violations.push(Violation { kind, instances, stock: Some(first.placement.stock) });
                    }
                    self.pair = None;
                }
                if used == 0 { continue; }
            } else if let Some((id, seat)) = self.pending.pop_first() {
                self.sheets.entry(seat.placement.stock).or_default().push(self.seats.len());
                if let Some(group) = self.auditor.borrow().problem.parts[id.part as usize].group {
                    let entry = self.groups.entry(group).or_default();
                    entry.0.insert(seat.placement.stock);
                    entry.1.push(id);
                }
                self.seats.push(seat);
            } else if let Some(group) = &mut self.group {
                if group.sheets.pop_first().is_some() {
                    group.count += 1;
                } else {
                    let group = self.group.take().unwrap();
                    if group.count > 1 { self.violations.push(Violation { kind: ViolationKind::Group, instances: group.instances, stock: None }); }
                }
            } else if let Some((_, (sheets, instances))) = self.groups.pop_first() {
                self.group = Some(AuditGroup { sheets, count: 0, instances });
            } else if let Some(sheet) = self.sheet.as_mut() {
                if sheet.cursor.is_none() && sheet.bounds.len() < sheet.rows.len() {
                    sheet.bounds.push(self.seats[sheet.rows[sheet.bounds.len()]].region.bounds());
                } else if sheet.cursor.is_none() {
                    sheet.cursor = Some(AuditSweepCursor::new(std::mem::take(&mut sheet.bounds), self.gap));
                } else if !sheet.swept {
                    let rows = &sheet.rows;
                    let mut candidate = None;
                    let (used, done) = sheet.cursor.as_mut().unwrap().advance(1, |a, b| candidate = Some((rows[a], rows[b])));
                    sheet.swept = done;
                    if let Some((a, b)) = candidate {
                        let gap = self.auditor.borrow().gap(self.seats[a].placement.instance.part as usize, self.seats[b].placement.instance.part as usize);
                        self.pair = Some((a, b, ConflictTraversal::new(gap)));
                    }
                    if used == 0 { continue; }
                } else if self.auditor.borrow().problem.rules.guillotine && !sheet.cut_done {
                    if sheet.cut_bounds.len() < sheet.rows.len() && sheet.cut.is_none() {
                        let seat = &self.seats[sheet.rows[sheet.cut_bounds.len()]];
                        sheet.cut_bounds.push(seat.region.bounds());
                        sheet.cut_instances.push(seat.placement.instance);
                    } else if sheet.cut.is_none() {
                        sheet.cut = Some(AuditGuillotineCursor::new(std::mem::take(&mut sheet.cut_bounds)));
                    } else {
                        let (used, result) = sheet.cut.as_mut().unwrap().advance(1);
                        if let Some(cuttable) = result {
                            if !cuttable { self.violations.push(Violation { kind: ViolationKind::Guillotine, instances: std::mem::take(&mut sheet.cut_instances), stock: Some(sheet.stock) }); }
                            sheet.cut_done = true;
                        }
                        if used == 0 { continue; }
                    }
                } else {
                    self.sheet = None;
                }
            } else if let Some((stock, rows)) = self.sheets.pop_first() {
                self.sheet = Some(AuditSheet { stock, rows, bounds: Vec::new(), cursor: None, swept: false, cut_bounds: Vec::new(), cut_instances: Vec::new(), cut: None, cut_done: false });
            } else if let Some(ordering) = &mut self.ordering {
                self.done = ordering.step(&mut self.violations);
            } else {
                self.ordering = Some(AuditOrdering::new());
            }
            spent += 1;
        }
        (spent, self.done)
    }

    /// 📤️ Returns complete ordered violations, or the unfinished or already handed-off traversal intact.
    pub fn into_violations(self) -> Result<Vec<Violation>, Self> {
        if !self.done || self.result_taken { return Err(self); }
        Ok(self.violations)
    }
}

fn same_angle(a: f64, b: f64, period: f64) -> bool {
    let off = (a - b).rem_euclid(period);
    off < 1e-6 || period - off < 1e-6
}

fn turns(part: &PlanarPart, angle: f64) -> bool {
    match &part.rotation {
        Rotation::Fixed => same_angle(angle, 0.0, TAU),
        Rotation::Step(step) => same_angle(angle, (angle / step).round() * step, TAU),
        Rotation::List(angles) => angles.iter().any(|&a| same_angle(angle, a, TAU)),
        Rotation::Free => true,
    }
}

impl Auditor {
    /// 🌱️ Starts retained individual checks without copying the input iterator.
    pub fn prepare_check<I: Iterator<Item = PlanarPlacement>>(&self, layout: I) -> AuditPreparation<&Self, I> {
        AuditPreparation::new(self, layout)
    }

    /// 🧳️ Retains the exact auditor with the work, independently of the caller's lifetime.
    pub fn prepare_owned_check<I: Iterator<Item = PlanarPlacement>>(self: Arc<Self>, layout: I) -> AuditPreparation<Arc<Self>, I> {
        AuditPreparation::new(self, layout)
    }

    /// 🏗️ Prepares the outlines; assumes a problem the engine accepted.
    pub fn new(problem: &PlanarProblem) -> Self {
        let mut preparation = AuditorPreparation::new(problem.clone());
        while !preparation.advance(usize::MAX).1 {}
        preparation.into_auditor().ok().unwrap()
    }

    fn placed_rings(&self, placement: &PlanarPlacement) -> Vec<Ring> {
        let pose = placement.pose;
        let (sine, cosine) = trig::sin_cos(pose.angle);
        let flip = if pose.mirrored { -1.0 } else { 1.0 };
        self.shapes[placement.instance.part as usize].rings.iter().map(|ring| ring.iter().map(|p| [flip * p[0] * cosine - p[1] * sine + pose.x, flip * p[0] * sine + p[1] * cosine + pose.y]).collect()).collect()
    }

    fn place(&self, placement: &PlanarPlacement) -> Region { Region::new(self.placed_rings(placement)) }

    fn known(&self, placement: &PlanarPlacement) -> Option<ViolationKind> {
        let InstanceId { part, copy } = placement.instance;
        if self.problem.parts.get(part as usize).is_none_or(|p| copy >= p.quantity) {
            return Some(ViolationKind::UnknownInstance);
        }
        let StockId { stock, copy } = placement.stock;
        if self.problem.stock.get(stock as usize).is_none_or(|s| s.quantity.is_some_and(|q| copy >= q)) {
            return Some(ViolationKind::UnknownStock);
        }
        if !placement.pose.x.is_finite() || !placement.pose.y.is_finite() {
            return Some(ViolationKind::OutsideStock);
        }
        (!placement.pose.angle.is_finite()).then_some(ViolationKind::Rotation)
    }

    /// 📏️ Least distance between two parts.
    fn gap(&self, a: usize, b: usize) -> f64 {
        let rules = &self.problem.rules;
        let spacing = if rules.common_line { 0.0 } else { rules.spacing.max(self.problem.parts[a].spacing).max(self.problem.parts[b].spacing) };
        rules.kerf + spacing
    }

    fn maximum_gap(&self) -> f64 {
        let rules = &self.problem.rules;
        let spacing = if rules.common_line { 0.0 } else { self.problem.parts.iter().map(|part| part.spacing).fold(rules.spacing, f64::max) };
        rules.kerf + spacing
    }

    fn alone_basics(&self, placement: &PlanarPlacement) -> Vec<ViolationKind> {
        let mut found = Vec::new();
        let part = &self.problem.parts[placement.instance.part as usize];
        let stock = &self.problem.stock[placement.stock.stock as usize];
        let pose = placement.pose;
        if !part.allows_stock(placement.stock.stock) {
            found.push(ViolationKind::StockNotAllowed);
        }
        let material = part.material.is_some() && stock.material.is_some() && part.material != stock.material;
        let thickness = part.thickness.zip(stock.thickness).is_some_and(|(a, b)| (a - b).abs() >= 1e-6);
        if material || thickness {
            found.push(ViolationKind::Material);
        }
        if pose.mirrored && !part.mirrorable {
            found.push(ViolationKind::Mirroring);
        }
        if !turns(part, pose.angle) {
            found.push(ViolationKind::Rotation);
        }
        if let (Some(grain), Some(direction)) = (part.grain, stock.grain) {
            if !same_angle(if pose.mirrored { PI - grain } else { grain } + pose.angle, direction, PI) {
                found.push(ViolationKind::Grain);
            }
        }
        found
    }

    /// 🔍️ Rules that concern one placement and its sheet.
    fn alone(&self, placement: &PlanarPlacement, region: &Region) -> Vec<ViolationKind> {
        let mut individual = IndividualAudit::new(*placement);
        while !individual.advance(self, region, usize::MAX).1 {}
        individual.findings
    }

    fn violation(kind: ViolationKind, placement: &PlanarPlacement) -> Violation {
        Violation { kind, instances: vec![placement.instance], stock: Some(placement.stock) }
    }

    fn conflicts_with_seat(&self, a: &PlanarPlacement, region: &Region, b: &Seat) -> bool {
        a.stock == b.placement.stock && region.conflicts(&b.region, self.gap(a.instance.part as usize, b.placement.instance.part as usize)).is_some()
    }

    /// ✅️ Every rule the whole layout breaks; empty means it may be cut.
    pub fn check(&self, layout: &[PlanarPlacement]) -> Vec<Violation> {
        let mut preparation = self.prepare_check(layout.iter().copied());
        while !preparation.advance(usize::MAX).1 {}
        preparation.into_prepared().ok().unwrap().finish()
    }

    /// 🚨️ Free placements of `layout` that break a rule, checking only those new or moved since the last
    /// call. Held placements are the user's and are never reported.
    pub fn audit(&mut self, layout: &[PlanarPlacement]) -> BTreeSet<InstanceId> {
        let present: BTreeMap<InstanceId, &PlanarPlacement> = layout.iter().map(|p| (p.instance, p)).collect();
        self.seats.retain(|id, seat| present.get(id).is_some_and(|p| **p == seat.placement));
        let mut rejected = BTreeSet::new();
        let fresh: Vec<&PlanarPlacement> = layout.iter().filter(|p| !self.seats.contains_key(&p.instance)).collect();
        for placement in fresh.iter().filter(|p| p.hold.fixed()).chain(fresh.iter().filter(|p| !p.hold.fixed())) {
            if !self.admit(placement) { rejected.insert(placement.instance); }
        }
        rejected
    }

    pub(crate) fn admitted(&self, instance: InstanceId) -> bool { self.seats.contains_key(&instance) }

    pub(crate) fn prepare_admission(&self, placement: PlanarPlacement) -> Option<PlacementAdmission> {
        if self.known(&placement).is_some() { return None; }
        let rings = self.placed_rings(&placement);
        let bounds = AuditBounds::of(&rings);
        Some(PlacementAdmission { region: None, preparation: Some(AuditRegionPreparation::new(rings, bounds)), individual: IndividualAudit::new(placement), checked: None, conflict: None })
    }

    pub(crate) fn admit(&mut self, placement: &PlanarPlacement) -> bool {
        if self.known(placement).is_some() { return false; }
        let region = self.place(placement);
        if !placement.hold.fixed() && (!self.alone(placement, &region).is_empty() || self.seats.values().any(|seat| self.conflicts_with_seat(placement, &region, seat))) { return false; }
        self.seats.insert(placement.instance, Seat { placement: *placement, region });
        true
    }
}

/// ✅️ Every rule the layout breaks; a problem the engine refuses has no valid layout.
pub fn verify(problem: &PlanarProblem, layout: &[PlanarPlacement]) -> Vec<Violation> {
    if crate::compiled::Model::new(problem.clone()).is_err() {
        return layout.iter().map(|p| Violation { kind: ViolationKind::UnknownInstance, instances: vec![p.instance], stock: Some(p.stock) }).collect();
    }
    Auditor::new(problem).check(layout)
}
