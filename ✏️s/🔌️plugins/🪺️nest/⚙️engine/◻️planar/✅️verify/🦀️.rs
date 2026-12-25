//! ✅️ The independent exact check of a layout. It shares no geometry with the solver: its own
//! flattening (ten times finer), its own transforms, segment tests, containment and rule tests, all
//! pairs behind a plain box test.

use crate::layout::PlanarPlacement;
use crate::problem::{Contour, Edge, PlanarPart, PlanarProblem, PlanarStock, Point, Rotation};
use semio_s_plugin_nest_foundation::{trig, InstanceId, StockId, Violation, ViolationKind};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

/// 🤏️ Rounding allowance on every distance.
const EPSILON: f64 = 2e-8;
/// 🪟️ How far material may stick out of a sheet (a tenth of a micrometre).
const PLAY: f64 = 1e-4;

type Ring = Vec<Point>;

#[derive(Clone, Copy)]
struct Bounds {
    low: Point,
    high: Point,
}

impl Bounds {
    fn of(rings: &[Ring]) -> Self {
        let mut bounds = Self { low: [f64::INFINITY; 2], high: [f64::NEG_INFINITY; 2] };
        for point in rings.iter().flatten() {
            for axis in 0..2 {
                bounds.low[axis] = bounds.low[axis].min(point[axis]);
                bounds.high[axis] = bounds.high[axis].max(point[axis]);
            }
        }
        bounds
    }

    fn apart(&self, other: &Self, gap: f64) -> bool {
        (0..2).any(|axis| self.low[axis] > other.high[axis] + gap || other.low[axis] > self.high[axis] + gap)
    }
}

/// 🔶️ Material bounded by rings (even-odd).
struct Region {
    rings: Vec<Ring>,
    bounds: Bounds,
    /// 📍️ Points strictly inside the material, used when boundaries merely touch.
    probes: Vec<Point>,
}

fn edges(rings: &[Ring]) -> impl Iterator<Item = (Point, Point)> + '_ {
    rings.iter().flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
}

fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let squared = along[0] * along[0] + along[1] * along[1];
    let t = if squared == 0.0 { 0.0 } else { (((p[0] - a[0]) * along[0] + (p[1] - a[1]) * along[1]) / squared).max(0.0).min(1.0) };
    (p[0] - (a[0] + t * along[0])).hypot(p[1] - (a[1] + t * along[1]))
}

fn orientation(a: Point, b: Point, c: Point) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let strictly = |x: f64, y: f64| (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0);
    let along = |p: Point, q: Point, r: Point| orientation(p, q, r).abs() <= EPSILON * (q[0] - p[0]).hypot(q[1] - p[1]);
    strictly(orientation(a, b, c), orientation(a, b, d)) && strictly(orientation(c, d, a), orientation(c, d, b)) && !along(a, b, c) && !along(a, b, d) && !along(c, d, a) && !along(c, d, b)
}

fn inside(rings: &[Ring], p: Point) -> bool {
    edges(rings).filter(|(a, b)| (a[1] <= p[1] && p[1] < b[1]) || (b[1] <= p[1] && p[1] < a[1])).filter(|(a, b)| a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0]).count() % 2 == 1
}

fn deep_inside(rings: &[Ring], p: Point) -> bool {
    inside(rings, p) && edges(rings).all(|(a, b)| distance_to_segment(p, a, b) > EPSILON)
}

impl Region {
    fn new(rings: Vec<Ring>) -> Self {
        let bounds = Bounds::of(&rings);
        let mut levels: Vec<f64> = rings.iter().flatten().map(|p| p[1]).collect();
        levels.sort_by(f64::total_cmp);
        levels.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
        let widest = levels.windows(2).max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
        let mut probes = Vec::new();
        if let Some(band) = widest {
            let y = (band[0] + band[1]) * 0.5;
            let mut hits: Vec<f64> = edges(&rings).filter(|(a, b)| (a[1] <= y && y < b[1]) || (b[1] <= y && y < a[1])).map(|(a, b)| a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1])).collect();
            hits.sort_by(f64::total_cmp);
            probes.extend(hits.chunks_exact(2).map(|pair| [(pair[0] + pair[1]) * 0.5, y]));
        }
        probes.extend(edges(&rings).flat_map(|(a, b)| [a, [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]]));
        Self { rings, bounds, probes }
    }

    /// 💥️ Whether the materials share area, or come closer than `gap` when it is positive.
    fn conflicts(&self, other: &Self, gap: f64) -> Option<ViolationKind> {
        if self.bounds.apart(&other.bounds, gap) {
            return None;
        }
        let overlap = edges(&self.rings).any(|(a, b)| edges(&other.rings).any(|(c, d)| crosses(a, b, c, d)))
            || self.probes.iter().any(|&p| deep_inside(&other.rings, p))
            || other.probes.iter().any(|&p| deep_inside(&self.rings, p));
        if overlap {
            return Some(ViolationKind::Overlap);
        }
        let near = gap > 0.0
            && edges(&self.rings).any(|(a, b)| {
                edges(&other.rings).any(|(c, d)| distance_to_segment(a, c, d).min(distance_to_segment(b, c, d)).min(distance_to_segment(c, a, b)).min(distance_to_segment(d, a, b)) < gap - EPSILON)
            });
        near.then_some(ViolationKind::Spacing)
    }
}

fn flatten(contour: &Contour, tolerance: f64) -> Ring {
    let fine = tolerance / 10.0;
    let mut ring = vec![contour.start];
    let mut from = contour.start;
    let pieces = |length: f64| ((length / fine.sqrt()).ceil() as usize).clamp(8, 2048);
    for edge in &contour.edges {
        match *edge {
            Edge::Line { to } => ring.push(to),
            Edge::Arc { to, bulge } if bulge != 0.0 => {
                let chord = [to[0] - from[0], to[1] - from[1]];
                let length = chord[0].hypot(chord[1]);
                let half = 2.0 * trig::atan2(bulge, 1.0);
                let (sine, cosine) = trig::sin_cos(half);
                let radius = length / (2.0 * sine);
                let centre = [(from[0] + to[0]) * 0.5 - chord[1] / length * radius * cosine, (from[1] + to[1]) * 0.5 + chord[0] / length * radius * cosine];
                let count = pieces((radius * half).abs() * 2.0);
                for i in 1..count {
                    let (s, c) = trig::sin_cos(2.0 * half * i as f64 / count as f64);
                    let spoke = [from[0] - centre[0], from[1] - centre[1]];
                    ring.push([centre[0] + spoke[0] * c - spoke[1] * s, centre[1] + spoke[0] * s + spoke[1] * c]);
                }
                ring.push(to);
            }
            Edge::Arc { to, .. } => ring.push(to),
            Edge::Quadratic { control, to } => {
                let count = pieces((control[0] - from[0]).hypot(control[1] - from[1]) + (to[0] - control[0]).hypot(to[1] - control[1]));
                for i in 1..=count {
                    let t = i as f64 / count as f64;
                    ring.push([0, 1].map(|k| (1.0 - t) * ((1.0 - t) * from[k] + t * control[k]) + t * ((1.0 - t) * control[k] + t * to[k])));
                }
            }
            Edge::Cubic { first, second, to } => {
                let count = pieces((first[0] - from[0]).hypot(first[1] - from[1]) + (second[0] - first[0]).hypot(second[1] - first[1]) + (to[0] - second[0]).hypot(to[1] - second[1]));
                for i in 1..=count {
                    let t = i as f64 / count as f64;
                    let u = 1.0 - t;
                    ring.push([0, 1].map(|k| u * u * u * from[k] + 3.0 * u * u * t * first[k] + 3.0 * u * t * t * second[k] + t * t * t * to[k]));
                }
            }
        }
        from = edge.to();
    }
    ring.dedup_by(|a, b| (a[0] - b[0]).abs() <= 1e-9 && (a[1] - b[1]).abs() <= 1e-9);
    if ring.len() > 1 && (ring[0][0] - ring[ring.len() - 1][0]).abs() <= 1e-9 && (ring[0][1] - ring[ring.len() - 1][1]).abs() <= 1e-9 {
        ring.pop();
    }
    ring
}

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

/// 🕵️ The check of one problem; [`Auditor::audit`] re-examines only what changed since its last call.
pub struct Auditor {
    problem: PlanarProblem,
    shapes: Vec<Shape>,
    sheets: Vec<Sheet>,
    seats: BTreeMap<InstanceId, Seat>,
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
    /// 🏗️ Prepares the outlines; assumes a problem the engine accepted.
    pub fn new(problem: &PlanarProblem) -> Self {
        let tolerance = problem.rules.tolerance.max(1e-4);
        let ring = |contour: &Contour| flatten(contour, tolerance);
        let shapes = problem
            .parts
            .iter()
            .map(|part| {
                let holes: &[Contour] = if problem.rules.part_in_hole { &part.holes } else { &[] };
                Shape { rings: std::iter::once(&part.outline).chain(holes).map(ring).collect() }
            })
            .collect();
        let sheets = problem
            .stock
            .iter()
            .map(|stock: &PlanarStock| {
                let outline = ring(&stock.outline);
                let bounds = Bounds::of(std::slice::from_ref(&outline));
                let boxed = outline.len() == 4 && outline.iter().all(|p| (p[0] == bounds.low[0] || p[0] == bounds.high[0]) && (p[1] == bounds.low[1] || p[1] == bounds.high[1]));
                let region = |contour: &Contour| Region::new(vec![ring(contour)]);
                Sheet { rectangle: boxed.then_some(bounds), holes: stock.holes.iter().map(region).collect(), defects: stock.defects.iter().map(region).collect(), zones: stock.zones.iter().map(|z| (z.grade, region(&z.contour))).collect(), outline }
            })
            .collect();
        Self { problem: problem.clone(), shapes, sheets, seats: BTreeMap::new() }
    }

    fn place(&self, placement: &PlanarPlacement) -> Region {
        let pose = placement.pose;
        let (sine, cosine) = trig::sin_cos(pose.angle);
        let flip = if pose.mirrored { -1.0 } else { 1.0 };
        let rings = self.shapes[placement.instance.part as usize].rings.iter().map(|ring| ring.iter().map(|p| [flip * p[0] * cosine - p[1] * sine + pose.x, flip * p[0] * sine + p[1] * cosine + pose.y]).collect()).collect();
        Region::new(rings)
    }

    fn known(&self, placement: &PlanarPlacement) -> Option<ViolationKind> {
        let InstanceId { part, copy } = placement.instance;
        if self.problem.parts.get(part as usize).is_none_or(|p| copy >= p.quantity) {
            return Some(ViolationKind::UnknownInstance);
        }
        let StockId { stock, copy } = placement.stock;
        self.problem.stock.get(stock as usize).is_none_or(|s| s.quantity.is_some_and(|q| copy >= q)).then_some(ViolationKind::UnknownStock)
    }

    /// 📏️ Least distance between two parts.
    fn gap(&self, a: usize, b: usize) -> f64 {
        let rules = &self.problem.rules;
        let spacing = if rules.common_line { 0.0 } else { rules.spacing.max(self.problem.parts[a].spacing).max(self.problem.parts[b].spacing) };
        rules.kerf + spacing
    }

    /// 🔍️ Rules that concern one placement and its sheet.
    fn alone(&self, placement: &PlanarPlacement, region: &Region) -> Vec<ViolationKind> {
        let mut found = Vec::new();
        let part = &self.problem.parts[placement.instance.part as usize];
        let stock = &self.problem.stock[placement.stock.stock as usize];
        let sheet = &self.sheets[placement.stock.stock as usize];
        let pose = placement.pose;
        if !part.allowed_stock.is_empty() && !part.allowed_stock.contains(&placement.stock.stock) {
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
        let margins = stock.margins;
        let widest = margins.left.max(margins.right).max(margins.bottom).max(margins.top);
        let outside = match &sheet.rectangle {
            Some(bounds) => {
                let low = [bounds.low[0] + margins.left, bounds.low[1] + margins.bottom];
                let high = [bounds.high[0] - margins.right, bounds.high[1] - margins.top];
                (0..2).any(|k| region.bounds.low[k] < low[k] - PLAY || region.bounds.high[k] > high[k] + PLAY)
            }
            None => {
                let border = std::slice::from_ref(&sheet.outline);
                edges(&region.rings).any(|(a, b)| edges(border).any(|(c, d)| crosses(a, b, c, d)))
                    || region.probes.iter().any(|&p| !inside(border, p) && edges(border).all(|(a, b)| distance_to_segment(p, a, b) > PLAY))
                    || (widest > 0.0 && edges(&region.rings).any(|(a, b)| edges(border).any(|(c, d)| distance_to_segment(a, c, d).min(distance_to_segment(c, a, b)) < widest - PLAY)))
            }
        };
        if outside {
            found.push(ViolationKind::OutsideStock);
        }
        if sheet.holes.iter().any(|hole| region.conflicts(hole, widest).is_some()) || sheet.defects.iter().any(|defect| region.conflicts(defect, 0.0).is_some()) {
            found.push(ViolationKind::Defect);
        }
        if part.minimum_grade.is_some_and(|least| sheet.zones.iter().any(|(grade, zone)| *grade < least && region.conflicts(zone, 0.0).is_some())) {
            found.push(ViolationKind::QualityZone);
        }
        found
    }

    fn violation(kind: ViolationKind, placement: &PlanarPlacement) -> Violation {
        Violation { kind, instances: vec![placement.instance], stock: Some(placement.stock) }
    }

    fn pair(&self, a: &PlanarPlacement, region: &Region, b: &Seat) -> Option<Violation> {
        if a.stock != b.placement.stock {
            return None;
        }
        let kind = region.conflicts(&b.region, self.gap(a.instance.part as usize, b.placement.instance.part as usize))?;
        let mut instances = vec![a.instance, b.placement.instance];
        instances.sort_unstable();
        Some(Violation { kind, instances, stock: Some(a.stock) })
    }

    /// ✅️ Every rule the whole layout breaks; empty means it may be cut.
    pub fn check(&self, layout: &[PlanarPlacement]) -> Vec<Violation> {
        let mut out = Vec::new();
        let mut seats: BTreeMap<InstanceId, Seat> = BTreeMap::new();
        for placement in layout {
            if let Some(kind) = self.known(placement) {
                out.push(Self::violation(kind, placement));
                continue;
            }
            if seats.contains_key(&placement.instance) {
                out.push(Self::violation(ViolationKind::Duplicate, placement));
                continue;
            }
            let region = self.place(placement);
            out.extend(self.alone(placement, &region).into_iter().map(|kind| Self::violation(kind, placement)));
            out.extend(seats.values().filter_map(|seat| self.pair(placement, &region, seat)));
            seats.insert(placement.instance, Seat { placement: *placement, region });
        }
        let mut groups: BTreeMap<u32, (BTreeSet<StockId>, Vec<InstanceId>)> = BTreeMap::new();
        for seat in seats.values() {
            if let Some(group) = self.problem.parts[seat.placement.instance.part as usize].group {
                let entry = groups.entry(group).or_default();
                entry.0.insert(seat.placement.stock);
                entry.1.push(seat.placement.instance);
            }
        }
        out.extend(groups.into_values().filter(|(sheets, _)| sheets.len() > 1).map(|(_, instances)| Violation { kind: ViolationKind::Group, instances, stock: None }));
        if self.problem.rules.guillotine {
            let mut sheets: BTreeMap<StockId, Vec<(InstanceId, Bounds)>> = BTreeMap::new();
            for seat in seats.values() {
                sheets.entry(seat.placement.stock).or_default().push((seat.placement.instance, seat.region.bounds));
            }
            for (stock, boxes) in sheets {
                if !cuttable(&boxes.iter().map(|(_, b)| *b).collect::<Vec<_>>()) {
                    out.push(Violation { kind: ViolationKind::Guillotine, instances: boxes.iter().map(|(i, _)| *i).collect(), stock: Some(stock) });
                }
            }
        }
        out.sort_by(|a, b| a.kind.cmp(&b.kind).then_with(|| a.instances.cmp(&b.instances)));
        out
    }

    /// 🚨️ Free placements of `layout` that break a rule, checking only those new or moved since the last
    /// call. Held placements are the user's and are never reported.
    pub fn audit(&mut self, layout: &[PlanarPlacement]) -> BTreeSet<InstanceId> {
        let present: BTreeMap<InstanceId, &PlanarPlacement> = layout.iter().map(|p| (p.instance, p)).collect();
        self.seats.retain(|id, seat| present.get(id).is_some_and(|p| **p == seat.placement));
        let mut rejected = BTreeSet::new();
        let fresh: Vec<&PlanarPlacement> = layout.iter().filter(|p| !self.seats.contains_key(&p.instance)).collect();
        for placement in fresh.iter().filter(|p| p.hold.fixed()).chain(fresh.iter().filter(|p| !p.hold.fixed())) {
            if self.known(placement).is_some() {
                rejected.insert(placement.instance);
                continue;
            }
            let region = self.place(placement);
            let broken = !self.alone(placement, &region).is_empty() || self.seats.values().any(|seat| self.pair(placement, &region, seat).is_some());
            if broken && !placement.hold.fixed() {
                rejected.insert(placement.instance);
            } else {
                self.seats.insert(placement.instance, Seat { placement: **placement, region });
            }
        }
        rejected
    }
}

/// 🪚️ Whether full straight cuts can separate the boxes: some cut line along a box edge must cross no
/// box and leave fewer on each side.
fn cuttable(boxes: &[Bounds]) -> bool {
    if boxes.len() < 2 {
        return true;
    }
    for axis in 0..2 {
        for cut in boxes.iter().map(|b| b.high[axis]) {
            let before: Vec<Bounds> = boxes.iter().filter(|b| b.high[axis] <= cut + 1e-6).copied().collect();
            let after: Vec<Bounds> = boxes.iter().filter(|b| b.low[axis] >= cut - 1e-6).copied().collect();
            if !before.is_empty() && !after.is_empty() && before.len() + after.len() == boxes.len() {
                return cuttable(&before) && cuttable(&after);
            }
        }
    }
    false
}

/// ✅️ Every rule the layout breaks; a problem the engine refuses has no valid layout.
pub fn verify(problem: &PlanarProblem, layout: &[PlanarPlacement]) -> Vec<Violation> {
    if crate::compiled::Model::new(problem.clone()).is_err() {
        return layout.iter().map(|p| Violation { kind: ViolationKind::UnknownInstance, instances: vec![p.instance], stock: Some(p.stock) }).collect();
    }
    Auditor::new(problem).check(layout)
}
