//! 🧱️ Polygon regions (outer ring plus holes): booleans and mitered/bevelled/round offsets on top of the budgeted arrangement job.
//!
//! A [`Region`] has a counter-clockwise outer ring and clockwise holes. Every operation is a [`RegionJob`] advanced in work grants of [`GRANT`] steps. A host that must stay responsive advances the job itself; [`region_boolean`] and [`offset_regions`] drive it to the end and call `control` between grants with the current [`BooleanProgress`], where returning `false` cancels and yields [`BooleanError::Cancelled`] without a partial result.
//! An offset first merges the input regions (nonzero fill), so overlapping, touching and self-crossing input offsets as the area it fills. It is exact for straight edges: a band is built on the grown/shrunk side of every edge, corner wedges (miter, bevel or round) fill the gaps at corners that turn away from that side, and the union (grow) or difference (shrink) with that area removes all self-overlap. A request that cannot be met is an [`OffsetRefusal`] with an English and a German reason.

use semio_framework_2d_booleans::{BooleanError, BooleanFillRule, BooleanInput, BooleanJob, BooleanOperand, BooleanOperation, BooleanProgress};
use semio_framework_2d_engine::{PathSegment, Vec2};
use semio_framework_2d_retire::BlockingTurns;
use semio_framework_value::{work::RetainedWorkLedger, RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, ValueError, ValueRefusalKind};
use std::collections::BTreeMap;

pub use semio_framework_2d_retire::EffectTurns;

/// 🕐️ Work steps granted to the arrangement job between two `control` calls.
pub const GRANT: usize = 4096;
/// 🌗️ Most chords one round corner may take; a tolerance that needs more is refused.
pub const MAX_ARC_CHORDS: usize = 1 << 16;
/// 🍰️ Bytes one retirement turn may move: a scratch vector releases as many elements as fit instead of one per turn.
const RETIREMENT_CHUNK: usize = 1 << 16;
const CEILING: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };

/// 💠️ Polygon with holes; the outer ring is counter-clockwise, holes are clockwise.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub outer: Vec<Vec2>,
    pub holes: Vec<Vec<Vec2>>,
}

/// 📐️ Corner treatment of an offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OffsetJoin {
    /// 📌️ Sharp corner; beyond `limit * distance` from the original vertex the corner is bevelled (`limit >= 1`).
    Miter { limit: f64 },
    /// 🔪️ Straight cut between the two offset edge ends.
    Bevel,
    /// ⭕️ Circular arc around the vertex flattened within `tolerance`.
    Round { tolerance: f64 },
}

/// 🚫️ Why an offset was refused before any geometry was built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetRefusal {
    DistanceNotFinite,
    MiterLimitBelowOne,
    RoundToleranceNotPositive,
    RoundToleranceTooFine,
}

impl OffsetRefusal {
    /// 🔖️ Stable language-neutral identifier.
    pub const fn code(self) -> &'static str {
        match self {
            Self::DistanceNotFinite => "offset.distance-not-finite",
            Self::MiterLimitBelowOne => "offset.miter-limit-below-one",
            Self::RoundToleranceNotPositive => "offset.round-tolerance-not-positive",
            Self::RoundToleranceTooFine => "offset.round-tolerance-too-fine",
        }
    }

    /// 🌍️ The reason in English and German.
    pub const fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::DistanceNotFinite => ("The offset distance must be a finite number", "Der Versatzabstand muss eine endliche Zahl sein"),
            Self::MiterLimitBelowOne => ("The miter limit must be at least 1", "Die Gehrungsgrenze muss mindestens 1 sein"),
            Self::RoundToleranceNotPositive => ("The tolerance of round corners must be greater than zero", "Die Toleranz runder Ecken muss größer als null sein"),
            Self::RoundToleranceTooFine => ("The tolerance is too fine for this distance; increase the tolerance or reduce the distance", "Die Toleranz ist für diesen Abstand zu fein; die Toleranz erhöhen oder den Abstand verringern"),
        }
    }
}

/// 🚨️ Why an offset produced no result: refused up front, or failed in the arrangement job (including cancellation).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OffsetError {
    Refused(OffsetRefusal),
    Boolean(BooleanError),
}

impl std::fmt::Display for OffsetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(refusal) => write!(f, "{}: {} / {}", refusal.code(), refusal.text().0, refusal.text().1),
            Self::Boolean(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for OffsetError {}

impl From<OffsetRefusal> for OffsetError {
    fn from(refusal: OffsetRefusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<BooleanError> for OffsetError {
    fn from(error: BooleanError) -> Self {
        Self::Boolean(error)
    }
}

fn signed_area(ring: &[Vec2]) -> f64 {
    let n = ring.len();
    (0..n).map(|i| ring[i][0] * ring[(i + 1) % n][1] - ring[(i + 1) % n][0] * ring[i][1]).sum::<f64>() / 2.0
}

fn oriented(ring: &[Vec2], ccw: bool) -> Vec<Vec2> {
    let mut out = ring.to_vec();
    if (signed_area(ring) > 0.0) != ccw {
        out.reverse();
    }
    out
}

fn inside(ring: &[Vec2], p: Vec2) -> bool {
    let n = ring.len();
    let mut crossings = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            crossings = !crossings;
        }
    }
    crossings
}

impl Region {
    /// 🍩️ Region from rings of any orientation (normalised).
    pub fn new(outer: &[Vec2], holes: &[Vec<Vec2>]) -> Self {
        Self { outer: oriented(outer, true), holes: holes.iter().map(|h| oriented(h, false)).collect() }
    }

    /// ➖️ Area of the outer ring minus the holes.
    pub fn area(&self) -> f64 {
        signed_area(&self.outer) + self.holes.iter().map(|h| signed_area(h)).sum::<f64>()
    }

    fn rings(&self) -> impl Iterator<Item = &Vec<Vec2>> {
        std::iter::once(&self.outer).chain(self.holes.iter())
    }
}

fn operand(regions: &[Region]) -> BooleanOperand {
    BooleanOperand { contours: regions.iter().flat_map(|r| r.rings().cloned()).collect(), fill_rule: BooleanFillRule::Nonzero }
}

fn cancel_opposite_edges(contours: &[Vec<Vec2>]) -> Option<Vec<Vec<Vec2>>> {
    type Key = [u64; 2];
    if contours.len() > 65536 || contours.iter().any(|ring| ring.len() < 3 || ring.iter().flatten().any(|coordinate| !coordinate.is_finite() || coordinate.abs() > 1e12))
        || contours.iter().try_fold(0usize, |total, ring| total.checked_add(ring.len())).is_none_or(|total| total > 262144) {
        return None;
    }
    let key = |point: Vec2| point.map(|value| if value == 0.0 { 0 } else { value.to_bits() });
    let mut edges = BTreeMap::<(Key, Key), usize>::new();
    let mut cancelled = false;
    for ring in contours {
        for index in 0..ring.len() {
            let (a, b) = (key(ring[index]), key(ring[(index + 1) % ring.len()]));
            if a == b { continue; }
            if let Some(count) = edges.get_mut(&(b, a)) {
                cancelled = true;
                *count -= 1;
                if *count == 0 { edges.remove(&(b, a)); }
            } else {
                *edges.entry((a, b)).or_default() += 1;
            }
        }
    }
    if !cancelled { return None; }
    let mut outgoing = BTreeMap::<Key, BTreeMap<Key, usize>>::new();
    for ((a, b), count) in edges { outgoing.entry(a).or_default().insert(b, count); }
    let mut result = Vec::new();
    while let Some((&start, _)) = outgoing.first_key_value() {
        let mut current = start;
        let mut ring = Vec::new();
        loop {
            ring.push(current.map(f64::from_bits));
            let destinations = outgoing.get_mut(&current)?;
            let next = *destinations.first_key_value()?.0;
            let count = destinations.get_mut(&next)?;
            *count -= 1;
            if *count == 0 { destinations.remove(&next); }
            if destinations.is_empty() { outgoing.remove(&current); }
            current = next;
            if current == start { break; }
        }
        if ring.len() < 3 { return None; }
        result.push(ring);
        if result.len() > 65536 { return None; }
    }
    Some(result)
}

/// 👣️ What one turn of a [`RegionJob`] left behind.
#[derive(Debug)]
pub enum RegionStep {
    /// 🔁️ Work remains; the progress is that of the arrangement the job is in.
    Working(BooleanProgress),
    /// ✅️ The finished regions; the job holds nothing any more.
    Done(Vec<Region>),
}

/// ⏱️ One region boolean or offset that a host advances one bounded turn of [`GRANT`] steps at a time; dropping it cancels it and releases everything.
pub struct RegionJob {
    job: Option<BooleanJob>,
    bands: Option<(f64, OffsetJoin)>,
    ready: Option<Vec<Region>>,
}

fn arrangement(operation: BooleanOperation, mut operands: Vec<BooleanOperand>, eligible: &[bool]) -> BooleanJob {
    let magnitude = operands.iter().flat_map(|o| o.contours.iter().flatten()).fold(0.0f64, |m, p| m.max(p[0].abs()).max(p[1].abs()));
    for (operand, &eligible) in operands.iter_mut().zip(eligible) {
        if eligible {
            if let Some(contours) = cancel_opposite_edges(&operand.contours) { operand.contours = contours; }
        }
    }
    BooleanJob::new(BooleanInput { operation, operands, epsilon: 1e-8f64.max(magnitude * f64::EPSILON * 32.0), max_edges: 262144, max_parameters: 1048576, max_atomic_edges: 262144, max_segments: 327680, max_work: 1_000_000_000 })
}

impl RegionJob {
    /// 🔀️ The boolean of two region sets, as [`region_boolean`] computes it.
    pub fn boolean(operation: BooleanOperation, subject: &[Region], clip: &[Region]) -> Self {
        Self { job: Some(arrangement(operation, vec![operand(subject), operand(clip)], &[subject.len() > 1, clip.len() > 1])), bands: None, ready: None }
    }

    /// ↔️ The offset of a region set, as [`offset_regions`] computes it.
    pub fn offset(regions: &[Region], distance: f64, join: OffsetJoin) -> Result<Self, OffsetError> {
        validate(distance, join)?;
        if distance == 0.0 {
            return Ok(Self { job: None, bands: None, ready: Some(regions.to_vec()) });
        }
        let mut job = Self::boolean(BooleanOperation::Union, regions, &[]);
        job.bands = Some((distance, join));
        Ok(job)
    }

    /// 👣️ Runs one turn inside an effect of `turns`.
    pub fn advance(&mut self, turns: &mut impl EffectTurns) -> Result<RegionStep, BooleanError> {
        if let Some(regions) = self.ready.take() {
            return Ok(RegionStep::Done(regions));
        }
        let job = self.job.as_mut().ok_or(BooleanError::Cancelled)?;
        let mut progress = turns.turn(CEILING, |effect| job.advance(GRANT, &mut RetainedWorkLedger::new(effect.grant()), effect)).map_err(BooleanError::Refused)??;
        if !progress.done {
            return if job.last_turn_work() == 0 { Err(BooleanError::Incomplete) } else { Ok(RegionStep::Working(progress)) };
        }
        let regions = job.result().map(regions_from_path);
        self.retire(turns)?;
        let regions = regions?;
        let Some((distance, join)) = self.bands.take() else { return Ok(RegionStep::Done(regions)) };
        let strips = BooleanOperand { contours: regions.iter().flat_map(|r| bands(r, distance, join)).collect(), fill_rule: BooleanFillRule::Nonzero };
        let operation = if distance > 0.0 { BooleanOperation::Union } else { BooleanOperation::Difference };
        self.job = Some(arrangement(operation, vec![operand(&regions), strips], &[false, false]));
        progress.done = false;
        Ok(RegionStep::Working(progress))
    }

    /// 🧹️ Releases the arrangement in turns of `turns`; afterwards the job answers as cancelled.
    pub fn retire(&mut self, turns: &mut impl EffectTurns) -> Result<(), BooleanError> {
        let Some(job) = self.job.take() else { return Ok(()) };
        let (mut retired, _, _) = job.into_retirement();
        let refused = BooleanError::Refused;
        while !retired.terminal_is_empty() {
            let mut body = RETIREMENT_CHUNK;
            let mut quoted = None;
            for _ in 0..8 {
                let demand = retired.next_demand(body).map_err(refused)?;
                if demand.copy_bytes <= body { quoted = Some(demand); break; }
                body = demand.copy_bytes;
            }
            let Some(demand) = quoted else { return Err(BooleanError::Invalid("Region boolean retirement quote did not settle")); };
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let RetainedWorkPoll::Complete(turn) = turns.turn(grant, |effect| retired.close_step(body, effect)).map_err(refused)? else {
                return Err(BooleanError::Invalid("Region boolean retirement stayed pending"));
            };
            let work = turn.work;
            turn.result.map_err(|failure| refused(failure.primary().cloned().unwrap_or_else(|| ValueError::new(ValueRefusalKind::InvariantViolated, failure.to_string()))))?;
            if work == 0 {
                return Err(BooleanError::Invalid("Region boolean retirement made no progress"));
            }
        }
        Ok(())
    }
}

impl Drop for RegionJob {
    fn drop(&mut self) {
        let _ = self.retire(&mut BlockingTurns::new(1 << 24));
    }
}

fn drive(mut job: RegionJob, control: &mut dyn FnMut(&BooleanProgress) -> bool, turns: &mut impl EffectTurns) -> Result<Vec<Region>, BooleanError> {
    let outcome = loop {
        match job.advance(turns) {
            Ok(RegionStep::Done(regions)) => break Ok(regions),
            Ok(RegionStep::Working(progress)) => {
                if !control(&progress) {
                    break Err(BooleanError::Cancelled);
                }
            }
            Err(error) => break Err(error),
        }
    };
    job.retire(turns)?;
    outcome
}

/// 🛤️ Groups the closed contours of a boolean result into regions (positive rings are outers, negative rings are holes of the smallest enclosing outer).
pub fn regions_from_path(path: &[PathSegment]) -> Vec<Region> {
    let mut rings: Vec<Vec<Vec2>> = Vec::new();
    let mut current: Vec<Vec2> = Vec::new();
    for segment in path {
        match segment {
            PathSegment::Move { to } => current = vec![*to],
            PathSegment::Line { to } => current.push(*to),
            PathSegment::Close => {
                if current.len() >= 3 {
                    rings.push(std::mem::take(&mut current));
                }
            }
            _ => {}
        }
    }
    let mut regions: Vec<Region> = rings.iter().filter(|r| signed_area(r) > 0.0).map(|r| Region { outer: r.clone(), holes: Vec::new() }).collect();
    for hole in rings.iter().filter(|r| signed_area(r) < 0.0) {
        let probe = [(hole[0][0] + hole[1][0]) / 2.0, (hole[0][1] + hole[1][1]) / 2.0];
        let owner = regions.iter_mut().filter(|r| inside(&r.outer, probe) || r.outer.contains(&hole[0])).min_by(|a, b| signed_area(&a.outer).total_cmp(&signed_area(&b.outer)));
        if let Some(region) = owner {
            region.holes.push(hole.clone());
        }
    }
    regions
}

/// 🔀️ Boolean of two region sets (nonzero fill inside each set, so overlapping regions of one set are merged first).
pub fn region_boolean(operation: BooleanOperation, subject: &[Region], clip: &[Region], control: &mut dyn FnMut(&BooleanProgress) -> bool, turns: &mut impl EffectTurns) -> Result<Vec<Region>, BooleanError> {
    drive(RegionJob::boolean(operation, subject, clip), control, turns)
}

fn arc_step(distance: f64, tolerance: f64) -> f64 {
    4.0 * (tolerance / distance / 2.0).min(1.0).sqrt().asin()
}

fn validate(distance: f64, join: OffsetJoin) -> Result<(), OffsetRefusal> {
    if !distance.is_finite() {
        return Err(OffsetRefusal::DistanceNotFinite);
    }
    match join {
        OffsetJoin::Miter { limit } if !(limit.is_finite() && limit >= 1.0) => Err(OffsetRefusal::MiterLimitBelowOne),
        OffsetJoin::Round { tolerance } if !(tolerance.is_finite() && tolerance > 0.0) => Err(OffsetRefusal::RoundToleranceNotPositive),
        OffsetJoin::Round { tolerance } if distance != 0.0 && std::f64::consts::PI / arc_step(distance.abs(), tolerance) > MAX_ARC_CHORDS as f64 => Err(OffsetRefusal::RoundToleranceTooFine),
        _ => Ok(()),
    }
}

fn wedge(vertex: Vec2, from: Vec2, to: Vec2, distance: f64, join: OffsetJoin) -> Vec<Vec2> {
    let at = |n: Vec2| [vertex[0] + n[0] * distance, vertex[1] + n[1] * distance];
    let mut polygon = vec![vertex, at(from)];
    match join {
        OffsetJoin::Bevel => {}
        OffsetJoin::Miter { limit } => {
            let dot = from[0] * to[0] + from[1] * to[1];
            if 1.0 + dot > 1e-9 {
                let k = distance / (1.0 + dot);
                let tip = [vertex[0] + (from[0] + to[0]) * k, vertex[1] + (from[1] + to[1]) * k];
                if (tip[0] - vertex[0]).hypot(tip[1] - vertex[1]) <= limit * distance {
                    polygon.push(tip);
                }
            }
        }
        OffsetJoin::Round { tolerance } => {
            let sweep = (from[0] * to[1] - from[1] * to[0]).atan2(from[0] * to[0] + from[1] * to[1]);
            let n = ((sweep.abs() / arc_step(distance, tolerance)).ceil() as usize).clamp(1, MAX_ARC_CHORDS);
            let base = from[1].atan2(from[0]);
            for i in 1..n {
                let a = base + sweep * i as f64 / n as f64;
                polygon.push([vertex[0] + a.cos() * distance, vertex[1] + a.sin() * distance]);
            }
        }
    }
    polygon.push(at(to));
    polygon
}

fn bands(region: &Region, distance: f64, join: OffsetJoin) -> Vec<Vec<Vec2>> {
    let grow = distance > 0.0;
    let d = distance.abs();
    let mut out = Vec::new();
    for ring in region.rings() {
        let n = ring.len();
        let edges: Vec<(Vec2, Vec2, Vec2)> = (0..n)
            .filter_map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let length = (b[0] - a[0]).hypot(b[1] - a[1]);
                (length > 0.0).then(|| {
                    let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
                    let side = if grow { [u[1], -u[0]] } else { [-u[1], u[0]] };
                    (a, b, side)
                })
            })
            .collect();
        for (a, b, side) in &edges {
            out.push(oriented(&[*a, *b, [b[0] + side[0] * d, b[1] + side[1] * d], [a[0] + side[0] * d, a[1] + side[1] * d]], true));
        }
        let m = edges.len();
        for i in 0..m {
            let (prev, next) = (&edges[(i + m - 1) % m], &edges[i]);
            let (u0, u1) = ([prev.1[0] - prev.0[0], prev.1[1] - prev.0[1]], [next.1[0] - next.0[0], next.1[1] - next.0[1]]);
            let turn = u0[0] * u1[1] - u0[1] * u1[0];
            if (grow && turn > 0.0) || (!grow && turn < 0.0) {
                out.push(oriented(&wedge(next.0, prev.2, next.2, d, join), true));
            }
        }
    }
    out
}

/// ↔️ Offsets every region by `distance` (positive grows, negative shrinks) with the given corner join.
pub fn offset_regions(regions: &[Region], distance: f64, join: OffsetJoin, control: &mut dyn FnMut(&BooleanProgress) -> bool, turns: &mut impl EffectTurns) -> Result<Vec<Region>, OffsetError> {
    Ok(drive(RegionJob::offset(regions, distance, join)?, control, turns)?)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/⏱️benchmark/🦀️.rs"]
mod benchmark;
