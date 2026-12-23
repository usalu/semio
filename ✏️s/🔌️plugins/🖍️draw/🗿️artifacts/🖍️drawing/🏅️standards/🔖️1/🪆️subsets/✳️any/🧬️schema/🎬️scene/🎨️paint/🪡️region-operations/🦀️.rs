//! 🪡️ Granted region operations: stroke outline, path offset and Boolean flattening reuse the paint and Boolean kernels.
use semio_framework_2d::booleans::paths::{PathBooleanInput, PathBooleanJob, PathBooleanOperand};
pub use semio_framework_2d::booleans::BooleanOperation;
use semio_framework_2d::booleans::{BooleanFillRule, BooleanInput, BooleanJob, BooleanOperand};
use semio_framework_value::RetainedAllocationEffect;
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_s_artifact_draw_drawing_geometry::brush::{BrushOptions, BrushStroke};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::stroke::StrokeJoin;
use semio_s_artifact_draw_drawing_model::{PathSegment, StrokeStyle};
use semio_s_artifact_draw_drawing_scene::decoration::DecorationJob;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneError;

#[path = "↔️offset/🦀️.rs"]
mod offset;
use offset::OffsetBuilder;

pub type RegionRings = Vec<Vec<[f64; 2]>>;

/// 🧩️ One input of a Boolean node: authored geometry placed by `transform`, or the result of an earlier node.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub enum RegionOperand {
    Path { segments: Vec<PathSegment>, transform: [f64; 6], fill_rule: FillRule },
    Node(usize),
}

/// 🌳️ One Boolean operation in post-order; the last node is the root.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct RegionNode {
    pub operation: BooleanOperation,
    pub operands: Vec<RegionOperand>,
}

/// 🎯️ The requested region.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub enum RegionRequest {
    Outline { segments: Vec<PathSegment>, transform: [f64; 6], fill_rule: FillRule, stroke: StrokeStyle, flatness: f64 },
    Offset { segments: Vec<PathSegment>, fill_rule: FillRule, closed: bool, distance: f64, join: StrokeJoin, flatness: f64 },
    Resolve { nodes: Vec<RegionNode>, flatness: f64 },
}

/// 🧽️ The closed area a round eraser of `radius` sweeps along `trail`.
pub fn eraser_outline(trail: &[[f64; 2]], radius: f64) -> Vec<PathSegment> {
    let mut stroke = BrushStroke::new(BrushOptions { size: radius * 2.0, smoothing: 0.0, thinning: 0.0 }, 0.0);
    for &point in trail { stroke.push(point, None); }
    let mut segments = stroke.outline().into_iter().enumerate().map(|(index, to)| if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).collect::<Vec<_>>();
    segments.push(PathSegment::Close);
    segments
}

impl RegionRequest {
    /// ✂️ What remains of a filled region placed by `transform` after the eraser's `trail`, given in world coordinates.
    pub fn erase(segments: Vec<PathSegment>, transform: [f64; 6], fill_rule: FillRule, trail: &[[f64; 2]], radius: f64, flatness: f64) -> Self {
        let operands = vec![
            RegionOperand::Path { segments, transform, fill_rule },
            RegionOperand::Path { segments: eraser_outline(trail, radius), transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], fill_rule: FillRule::Nonzero },
        ];
        Self::Resolve { nodes: vec![RegionNode { operation: BooleanOperation::Difference, operands }], flatness }
    }
}

const EPSILON: f64 = 1e-8;
const EMPTY_OUTSET: &str = "The outward offset came out empty and was not applied / Der Versatz nach aussen ergab nichts und wurde nicht angewendet";
const MAX_WORK: u64 = 1_000_000_000;

fn kernel_rule(rule: &FillRule) -> BooleanFillRule {
    if *rule == FillRule::Evenodd { BooleanFillRule::Evenodd } else { BooleanFillRule::Nonzero }
}

fn rings_of<'a>(segments: impl IntoIterator<Item = &'a semio_framework_2d::PathSegment>) -> RegionRings {
    let mut rings: RegionRings = Vec::new();
    for segment in segments {
        match segment {
            semio_framework_2d::PathSegment::Move { to } => rings.push(vec![*to]),
            semio_framework_2d::PathSegment::Line { to } => {
                if let Some(ring) = rings.last_mut() { ring.push(*to); }
            }
            _ => {}
        }
    }
    rings
}

fn boolean(operation: BooleanOperation, operands: Vec<BooleanOperand>) -> BooleanJob {
    BooleanJob::new(BooleanInput { operation, operands, epsilon: EPSILON, max_edges: 262_144, max_parameters: 1_048_576, max_atomic_edges: 262_144, max_segments: 327_680, max_work: MAX_WORK })
}

/// ⏱️ Keeps every kernel child resident until the caller retires the whole job.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct RegionJob {
    request: RegionRequest,
    offset: Option<OffsetBuilder>,
    normalize: Option<BooleanJob>,
    decorate: Option<DecorationJob>,
    combine: Option<BooleanJob>,
    resolve: Vec<PathBooleanJob>,
    rings: RegionRings,
    done: bool,
    last_turn_work: u64,
    last_turn_semantic_work: u64,
}

impl RegionJob {
    pub fn new(request: RegionRequest) -> Self {
        Self { request, offset: None, normalize: None, decorate: None, combine: None, resolve: Vec::new(), rings: Vec::new(), done: false, last_turn_work: 0, last_turn_semantic_work: 0 }
    }

    pub fn last_turn_work(&self) -> u64 { self.last_turn_work }
    pub fn last_turn_semantic_work(&self) -> u64 { self.last_turn_semantic_work }

    /// 💍️ Closed result contours, available once the job is done.
    pub fn result(&self) -> Result<&RegionRings, DocumentSceneError> {
        if self.done { Ok(&self.rings) } else { Err(DocumentSceneError::Incomplete) }
    }

    fn node_input(&self, index: usize, nodes: &[RegionNode], flatness: f64) -> Result<PathBooleanInput, DocumentSceneError> {
        let node = &nodes[index];
        let mut operands = Vec::with_capacity(node.operands.len());
        for operand in &node.operands {
            operands.push(match operand {
                RegionOperand::Path { segments, transform, fill_rule } => PathBooleanOperand { segments: segments.iter().map(semio_s_artifact_draw_drawing_geometry::to_kernel_segment).collect(), transform: *transform, tolerance: flatness, fill_rule: kernel_rule(fill_rule) },
                RegionOperand::Node(child) => {
                    let segments = self.resolve.get(*child).ok_or_else(DocumentSceneError::held)?.result().map_err(DocumentSceneError::from)?.to_vec();
                    PathBooleanOperand { segments, transform: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], tolerance: flatness, fill_rule: BooleanFillRule::Evenodd }
                }
            });
        }
        Ok(PathBooleanInput { operation: node.operation, operands, epsilon: EPSILON, max_edges: 65_536, max_parameters: 262_144, max_atomic_edges: 65_536, max_segments: 65_536, max_work: MAX_WORK })
    }

    fn finish(&mut self, rings: RegionRings) -> bool {
        self.rings = rings;
        self.done = true;
        self.last_turn_work = self.last_turn_work.max(1);
        true
    }

    /// ▶️ Advances exactly one kernel unit under the caller's ledger.
    pub fn advance(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, DocumentSceneError> {
        self.last_turn_work = 0;
        self.last_turn_semantic_work = 0;
        if self.done { return Ok(true); }
        if let RegionRequest::Resolve { nodes, flatness } = &self.request {
            let count = nodes.len();
            if count == 0 { return Ok(self.finish(Vec::new())); }
            let pending = self.resolve.last().is_none_or(|child| child.result().is_ok());
            if pending && self.resolve.len() < count {
                let input = self.node_input(self.resolve.len(), nodes, *flatness)?;
                self.resolve.push(PathBooleanJob::new(input));
                self.last_turn_work = 1;
                return Ok(false);
            }
            let child = self.resolve.last_mut().ok_or_else(DocumentSceneError::held)?;
            if child.result().is_err() {
                let progress = child.advance(1, work, effect);
                self.last_turn_work = child.last_turn_work();
                self.last_turn_semantic_work = child.last_turn_semantic_work();
                progress.map_err(DocumentSceneError::from)?;
                return Ok(false);
            }
            let rings = rings_of(child.result().map_err(DocumentSceneError::from)?);
            return Ok(self.finish(rings));
        }
        if let RegionRequest::Outline { segments, transform, fill_rule, stroke, flatness } = &self.request {
            let Some(child) = self.decorate.as_mut() else {
                self.decorate = Some(DecorationJob::new(segments.clone(), *transform, fill_rule.clone(), stroke.clone()).with_tolerance(*flatness));
                self.last_turn_work = 1;
                return Ok(false);
            };
            if child.result().is_err() {
                let progress = child.advance(work, effect);
                self.last_turn_work = child.last_turn_work();
                self.last_turn_semantic_work = child.last_turn_semantic_work();
                progress?;
                return Ok(false);
            }
            let rings = child.result()?.clone();
            return Ok(self.finish(rings));
        }
        if let Some(child) = self.combine.as_mut() {
            if child.result().is_err() {
                let progress = child.advance(1, work, effect);
                self.last_turn_work = child.last_turn_work();
                self.last_turn_semantic_work = child.last_turn_semantic_work();
                progress.map_err(DocumentSceneError::from)?;
                return Ok(false);
            }
            let rings = rings_of(child.result().map_err(DocumentSceneError::from)?);
            let rings = match &self.offset { Some(offset) => offset.trim(rings), None => rings };
            if rings.is_empty() && self.offset.as_ref().is_some_and(OffsetBuilder::keeps_area) { return Err(DocumentSceneError::literal(EMPTY_OUTSET)); }
            return Ok(self.finish(rings));
        }
        let RegionRequest::Offset { segments, fill_rule, closed, distance, join, flatness } = &self.request else { return Err(DocumentSceneError::held()) };
        let Some(builder) = self.offset.as_mut() else {
            self.offset = Some(OffsetBuilder::new(segments, *fill_rule == FillRule::Evenodd, *closed, *distance, *join, *flatness));
            self.last_turn_work = 1;
            return Ok(false);
        };
        self.last_turn_work = 1;
        if let Some((operation, operands)) = builder.resolution() {
            let Some(child) = self.normalize.as_mut() else {
                self.normalize = Some(boolean(operation, operands));
                return Ok(false);
            };
            if child.result().is_err() {
                let progress = child.advance(1, work, effect);
                self.last_turn_work = child.last_turn_work();
                self.last_turn_semantic_work = child.last_turn_semantic_work();
                progress.map_err(DocumentSceneError::from)?;
                return Ok(false);
            }
            builder.accept(&rings_of(child.result().map_err(DocumentSceneError::from)?));
            return Ok(false);
        }
        if !builder.advance() { return Ok(false); }
        let (operation, operands) = builder.plan();
        self.combine = Some(boolean(operation, operands));
        Ok(false)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
