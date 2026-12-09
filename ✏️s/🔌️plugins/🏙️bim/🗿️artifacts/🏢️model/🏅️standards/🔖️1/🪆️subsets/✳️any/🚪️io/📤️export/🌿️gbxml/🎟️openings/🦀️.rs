//! 🪟️ Plans original openings in the retained host frame, including paired-room deduplication.

use super::{Frame, ModelInference, ModelSnapshot, OriginalSurfaces, SurfaceAddress, SurfaceKind, turned};
use super::original_surfaces::surface;
use semio_framework_job::StepContext;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_os_kernel::{InferenceValues, InferenceWorkFailure};
use semio_s_artifact_bim_model_curtain_walls::standards::v1::subsets::any::io::export::gbxml::geometry::OpeningProjection;

const POINTS: usize = 32;

/// 🪟️ An original opening or the synthesized glazing of an opaque curtain host.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct OriginalOpeningRow {
    pub address: SurfaceAddress,
    pub glazing: bool,
    pub offset: [f64; 2],
    pub width: f64,
    pub height: f64,
}

/// 🔢️ A consecutive range in the original opening output table.
#[derive(Clone, Copy, semio_framework_value::RetireOwned)]
pub struct OpeningRange { pub first: usize, pub count: usize }

#[derive(Default)]
enum Stage {
    #[default]
    Start,
    Scan { side: usize, next: usize },
    Deduplicate { candidate: SurfaceAddress, next: usize },
    Geometry { candidate: SurfaceAddress, side: usize, geometry: OpeningProjection },
    Publish { next: Option<(usize, usize)>, row: Option<OriginalOpeningRow> },
    Range { range: Option<OpeningRange> },
}

fn address_for_room(side: usize, first: SurfaceAddress, other: Option<SurfaceAddress>) -> Option<usize> {
    if side == 0 { Some(first.room) } else { other.map(|address| address.room) }
}

const CHILD_BUCKETS: usize = 256;

fn child_bucket(room: usize, parent: &str) -> usize {
    let bytes = parent.as_bytes();
    let mut hash = (room ^ bytes.len()) & (CHILD_BUCKETS - 1);
    for byte in bytes.iter().take(16).chain(bytes.iter().skip(bytes.len().saturating_sub(16))) {
        hash = ((hash ^ usize::from(*byte)).wrapping_mul(16_777_619)) & (CHILD_BUCKETS - 1);
    }
    hash
}

struct ChildIndex {
    rows: InferenceValues<usize>,
    heads: [usize; CHILD_BUCKETS],
    scanned: usize,
    bucket: Option<usize>,
    pending: Option<usize>,
    published: bool,
}

impl Default for ChildIndex {
    fn default() -> Self {
        Self { rows: Default::default(), heads: [0; CHILD_BUCKETS], scanned: 0, bucket: None, pending: None, published: false }
    }
}

impl ChildIndex {
    fn advance(&mut self, model: &ModelSnapshot, inferred: &ModelInference, sides: &OriginalSurfaces, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        let extent = sides.extent();
        if !self.rows.admit_source_step(cx)? || !self.rows.initialize_step(extent, cx)? { return Ok(false); }
        if self.scanned == extent { return Ok(true); }
        let ordinal = extent - self.scanned - 1;
        if self.published {
            if cx.charge_work_unit() {
                let bucket = self.bucket.take().ok_or_else(|| ValueError::invariant("gbXML child bucket disappeared"))?;
                self.heads[bucket] = ordinal.checked_add(1).ok_or_else(|| ValueError::invariant("gbXML child ordinal overflow"))?;
                self.published = false;
                self.scanned += 1;
            }
        } else if self.pending.is_some() {
            self.published = self.rows.publish_step(ordinal, &mut self.pending, cx)?;
        } else if cx.charge_work_unit() {
            let address = sides.source_at(ordinal).ok_or_else(|| ValueError::invariant("gbXML child address disappeared"))?;
            let side = surface(model, inferred, address).ok_or_else(|| ValueError::invariant("gbXML child index source disappeared"))?;
            if side.parent.is_empty() { self.scanned += 1; }
            else {
                let bucket = child_bucket(address.room, &side.parent);
                self.bucket = Some(bucket);
                self.pending = Some(self.heads[bucket]);
            }
        }
        Ok(false)
    }

    fn first(&self, room: usize, parent: &str) -> usize { self.heads[child_bucket(room, parent)] }

    fn address(&self, sides: &OriginalSurfaces, next: usize) -> Option<SurfaceAddress> {
        next.checked_sub(1).and_then(|ordinal| sides.source_at(ordinal))
    }

    fn after(&self, sides: &OriginalSurfaces, address: SurfaceAddress) -> Result<usize, InferenceWorkFailure> {
        let ordinal = sides.ordinal(address).ok_or_else(|| ValueError::invariant("gbXML child ordinal disappeared"))?;
        self.rows.get(ordinal).copied().ok_or_else(|| ValueError::invariant("gbXML child link disappeared").into())
    }
}

/// 📇️ Original host-to-opening ranges and the ordered scalar geometry of each opening.
#[derive(Default)]
pub struct OriginalOpenings {
    source: Option<(usize, usize, usize)>,
    ranges: InferenceValues<OpeningRange>,
    rows: InferenceValues<OriginalOpeningRow>,
    children: ChildIndex,
    current: usize,
    count: usize,
    first: usize,
    stage: Stage,
}

impl OriginalOpenings {
    /// 🛠️ Advances one original child scan, duplicate comparison, vertex slice or row.
    pub fn advance(&mut self, model: &ModelSnapshot, inferred: &ModelInference, sides: &OriginalSurfaces, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "gbXML opening planning was cancelled").into()); }
        let source = (std::ptr::from_ref(model) as usize, std::ptr::from_ref(inferred) as usize, std::ptr::from_ref(sides) as usize);
        if self.source.is_none() {
            cx.original_source_parent()?.validate_borrowed_context(cx)?;
            if cx.charge_work_unit() { self.source = Some(source); }
            return Ok(false);
        }
        if self.source != Some(source) { return Err(ValueError::invariant("gbXML opening source changed").into()); }
        let extent = sides.extent();
        if !self.children.advance(model, inferred, sides, cx)? { return Ok(false); }
        if !self.ranges.admit_source_step(cx)? || !self.ranges.initialize_step(extent, cx)? { return Ok(false); }
        if !self.rows.admit_source_step(cx)? || !self.rows.initialize_step(extent, cx)? { return Ok(false); }
        if self.current == extent { return Ok(true); }
        match &mut self.stage {
            Stage::Publish { next, row } => {
                if self.count == extent { return Err(ValueError::invariant("gbXML opening extent exceeded its envelope").into()); }
                if self.rows.publish_step(self.count, row, cx)? {
                    self.count += 1;
                    self.stage = next.map_or_else(|| Stage::Range { range: Some(OpeningRange { first: self.first, count: self.count - self.first }) },
                        |(side, next)| Stage::Scan { side, next });
                }
                return Ok(false);
            }
            Stage::Range { range } => {
                if self.ranges.publish_step(self.current, range, cx)? {
                    self.current += 1;
                    self.stage = Stage::Start;
                }
                return Ok(false);
            }
            _ => (),
        }
        if !cx.charge_work_unit() { return Ok(false); }
        let Some(host) = sides.get(self.current) else {
            self.current += 1;
            return Ok(false);
        };
        let first = surface(model, inferred, host.surface).ok_or_else(|| ValueError::invariant("gbXML opening host disappeared"))?;
        match &mut self.stage {
            Stage::Start => {
                self.first = self.count;
                self.stage = Stage::Scan { side: 0, next: self.children.first(host.surface.room, &first.id) };
            }
            Stage::Scan { side, next } => {
                let candidate = self.children.address(sides, *next);
                if let Some((address, child)) = candidate.and_then(|address| surface(model, inferred, address).map(|child| (address, child))) {
                    let parent = if *side == 0 { first } else {
                        host.other.and_then(|other| surface(model, inferred, other)).ok_or_else(|| ValueError::invariant("gbXML opposite host disappeared"))?
                    };
                    if Some(address.room) != address_for_room(*side, host.surface, host.other) || child.parent != parent.id || child.polygon.len() < 3 {
                        *next = self.children.after(sides, address)?;
                    } else if *side == 1 {
                        self.stage = Stage::Deduplicate { candidate: address, next: self.children.first(host.surface.room, &first.id) };
                    } else {
                        let frame = Frame { normal: host.normal, right: host.right, up: host.up };
                        let geometry = OpeningProjection::new(frame, host.corner, turned(&child.polygon[0], host.bearing), child.polygon.len());
                        self.stage = Stage::Geometry { candidate: address, side: 0, geometry };
                    }
                } else if *side == 0 && host.other.is_some() {
                    let other = host.other.ok_or_else(|| ValueError::invariant("gbXML opposite host disappeared"))?;
                    let parent = surface(model, inferred, other).ok_or_else(|| ValueError::invariant("gbXML opposite host disappeared"))?;
                    self.stage = Stage::Scan { side: 1, next: self.children.first(other.room, &parent.id) };
                } else if first.kind == SurfaceKind::CurtainWall && model.curtain_wall_types.contains_key(&first.construction) {
                    let row = OriginalOpeningRow { address: host.surface, glazing: true, offset: [0.0; 2], width: host.width, height: host.height };
                    self.stage = Stage::Publish { next: None, row: Some(row) };
                } else {
                    self.stage = Stage::Range { range: Some(OpeningRange { first: self.first, count: self.count - self.first }) };
                }
            }
            Stage::Deduplicate { candidate, next } => {
                let child = surface(model, inferred, *candidate).ok_or_else(|| ValueError::invariant("gbXML paired child disappeared"))?;
                let next_child = self.children.address(sides, *next);
                if let Some((address, other)) = next_child.and_then(|address| surface(model, inferred, address).map(|child| (address, child))) {
                    if address.room == host.surface.room && other.parent == first.id && other.element == child.element {
                        self.stage = Stage::Scan { side: 1, next: self.children.after(sides, *candidate)? };
                    } else {
                        *next = self.children.after(sides, address)?;
                    }
                } else {
                    let frame = Frame { normal: host.normal, right: host.right, up: host.up };
                    let geometry = OpeningProjection::new(frame, host.corner, turned(&child.polygon[0], host.bearing), child.polygon.len());
                    self.stage = Stage::Geometry { candidate: *candidate, side: 1, geometry };
                }
            }
            Stage::Geometry { candidate, side, geometry } => {
                let child = surface(model, inferred, *candidate).ok_or_else(|| ValueError::invariant("gbXML opening geometry disappeared"))?;
                if let Some((offset, rect)) = geometry.advance(POINTS, |index| turned(&child.polygon[index], host.bearing)) {
                    let row = OriginalOpeningRow { address: *candidate, glazing: false, offset, width: rect.width, height: rect.height };
                    self.stage = Stage::Publish { next: Some((*side, self.children.after(sides, *candidate)?)), row: Some(row) };
                }
            }
            Stage::Publish { .. } | Stage::Range { .. } => unreachable!(),
        }
        Ok(false)
    }

    /// 📏️ The number of original opening rows.
    pub fn len(&self) -> usize { self.count }

    /// 🧮️ Whether no valid openings were planned.
    pub fn is_empty(&self) -> bool { self.count == 0 }

    /// 🔢️ Reads the ordered openings of one canonical host's source ordinal.
    pub fn range(&self, host: usize) -> Option<OpeningRange> { self.ranges.get(host).copied() }

    /// 📖️ Reads one opening's original address and rectangle.
    pub fn row(&self, index: usize) -> Option<OriginalOpeningRow> { self.rows.get(index).copied() }

    /// ♻️ Quotes the next original opening row or range owner.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.children.rows.terminal_is_empty() { self.children.rows.retirement_demands(body) }
        else if !self.rows.terminal_is_empty() { self.rows.retirement_demands(body) } else if !self.ranges.terminal_is_empty() {
            self.ranges.retirement_demands(body)
        } else {
            Ok(Default::default())
        }
    }

    /// 🧺️ Whether both original opening owners have retired.
    pub fn terminal_is_empty(&self) -> bool { self.children.rows.terminal_is_empty() && self.rows.terminal_is_empty() && self.ranges.terminal_is_empty() }

    /// 🔚️ Retires one original opening or source loan.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, InferenceWorkFailure> {
        if !self.children.rows.terminal_is_empty() { self.children.rows.close_step(cx)?; }
        else if !self.rows.terminal_is_empty() { self.rows.close_step(cx)?; } else if !self.ranges.terminal_is_empty() {
            self.ranges.close_step(cx)?;
        }
        Ok(self.terminal_is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::child_bucket;

    #[test]
    fn bounded_bucket_preserves_the_collision_fixture() {
        assert_eq!(child_bucket(0, "16"), child_bucket(0, "21"));
        assert_ne!(child_bucket(0, "16"), child_bucket(1, "16"));
        let prefix = "a".repeat(16);
        let suffix = "z".repeat(16);
        assert_eq!(child_bucket(0, &format!("{prefix}x{suffix}")), child_bucket(0, &format!("{prefix}y{suffix}")));
    }
}
