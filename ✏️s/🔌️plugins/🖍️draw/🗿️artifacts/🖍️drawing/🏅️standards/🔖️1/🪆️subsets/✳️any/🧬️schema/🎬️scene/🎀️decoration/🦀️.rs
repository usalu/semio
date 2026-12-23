//! 🎀️ Resolves stroke alignment and arrowheads into filled outline geometry, so canvas, picking, PNG, PDF and SVG consume one identical shape.
//!
//! [`DecorationJob`] turns one path and its stroke into rings; [`DocumentDecorationJob`] applies it to every decorated node of a plan. Both are granted, cancellable and retained.
use crate::preparation::{DocumentSceneContent, DocumentSceneError, DocumentSceneNode, DocumentScenePlan};
use semio_framework_2d::{
    booleans::{BooleanFillRule, BooleanInput, BooleanJob, BooleanOperand, BooleanOperation, BooleanRetirement},
    flatten::{FlatContour, PathFlattenInput, PathFlattenJob, PathFlattenRetirement},
    retirement::{BlockingTurns, EffectTurns},
    stroke::{StrokeContour, StrokeGeometryCap, StrokeGeometryJoin, StrokeGeometryStyle, StrokeOutlineInput, StrokeOutlineJob, StrokeOutlineRetirement},
};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedWorkPoll, RetirementDemand};
use semio_framework_value_persistent::work::RetainedWorkLedger;
use semio_s_artifact_draw_drawing_model::{fill_rule::FillRule, stroke::{StrokeAlignment, StrokeArrowhead, StrokeCap, StrokeJoin}, FillStyle, PathSegment, StrokeStyle};

type Point = [f64; 2];
const CEILING: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
const MAXIMUM_WORK: u64 = 1_000_000_000;
/// 📏️ Largest distance between a curve and its flattened outline, in drawing units.
pub const DECORATION_TOLERANCE: f64 = 0.1;
/// ⭕️ Vertex count of a circular arrowhead.
pub const CIRCLE_HEAD_SIDES: usize = 32;

fn failed(message: &'static str) -> DocumentSceneError {
    DocumentSceneError::literal(message)
}

fn push<T>(values: &mut Vec<T>, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>, make: impl FnOnce() -> T) -> Result<bool, DocumentSceneError> {
    if values.len() == values.capacity() {
        let target = values.capacity().checked_mul(2).ok_or_else(|| failed("Stroke decoration capacity overflow"))?.max(1);
        if !work.reserve_vec(values, target, effect.actual()).map_err(failed)? {
            return Ok(false);
        }
    }
    if !work.vec_slot(values).map_err(failed)? {
        return Ok(false);
    }
    work.vec_push(values, make()).map_err(|(message, _)| failed(message))?;
    Ok(true)
}

/// 🏹️ The polygon of one arrowhead at the contour end `tip`, pointing along the unit vector `outward`, sized in stroke widths.
pub fn arrowhead(kind: StrokeArrowhead, tip: Point, outward: Point, width: f64) -> Vec<Point> {
    let local: Vec<Point> = match kind {
        StrokeArrowhead::Triangle => vec![[2.0, 0.0], [-2.0, 2.0], [-2.0, -2.0]],
        StrokeArrowhead::Arrow => vec![[1.5, 0.0], [-2.5, 2.0], [-2.5, 1.0], [-0.5, 0.0], [-2.5, -1.0], [-2.5, -2.0]],
        StrokeArrowhead::Circle => (0..CIRCLE_HEAD_SIDES).map(|at| { let angle = std::f64::consts::TAU * at as f64 / CIRCLE_HEAD_SIDES as f64; [1.5 * angle.cos(), 1.5 * angle.sin()] }).collect(),
        StrokeArrowhead::Square => vec![[1.5, 1.5], [-1.5, 1.5], [-1.5, -1.5], [1.5, -1.5]],
        StrokeArrowhead::Bar => vec![[0.5, 2.0], [-0.5, 2.0], [-0.5, -2.0], [0.5, -2.0]],
    };
    local.into_iter().map(|[x, y]| [tip[0] + (x * outward[0] - y * outward[1]) * width, tip[1] + (x * outward[1] + y * outward[0]) * width]).collect()
}

fn end(points: &[Point], at_start: bool) -> Option<(Point, Point)> {
    let tip = *if at_start { points.first() } else { points.last() }?;
    let mut others: Box<dyn Iterator<Item = &Point> + '_> = if at_start { Box::new(points.iter()) } else { Box::new(points.iter().rev()) };
    let other = others.find(|point| (point[0] - tip[0]).hypot(point[1] - tip[1]) > 1e-9)?;
    let length = (tip[0] - other[0]).hypot(tip[1] - other[1]);
    Some((tip, [(tip[0] - other[0]) / length, (tip[1] - other[1]) / length]))
}

/// 🧵️ Resolves one stroke into its painted rings under grants; also accepts an undecorated stroke.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct DecorationJob {
    segments: Vec<PathSegment>,
    transform: [f64; 6],
    tolerance: f64,
    fill_rule: FillRule,
    stroke: StrokeStyle,
    kernel: Vec<semio_framework_2d::PathSegment>,
    flatten: Option<PathFlattenJob>,
    flatten_retirement: Option<PathFlattenRetirement>,
    flat: Vec<FlatContour>,
    closed: Vec<StrokeContour>,
    open: Vec<StrokeContour>,
    region: Vec<Vec<Point>>,
    outline: Option<StrokeOutlineJob>,
    outline_retirements: Vec<StrokeOutlineRetirement>,
    band: Vec<Vec<Point>>,
    operands: Vec<BooleanOperand>,
    boolean: Option<BooleanJob>,
    boolean_retirements: Vec<BooleanRetirement>,
    clip_operands: Vec<BooleanOperand>,
    union_operands: Vec<BooleanOperand>,
    combined: Vec<semio_framework_2d::PathSegment>,
    spent_combined: Vec<semio_framework_2d::PathSegment>,
    rings: Vec<Vec<Point>>,
    output: Vec<Vec<Point>>,
    phase: &'static str,
    at: usize,
    point: usize,
    magnitude: f64,
    work: u64,
    cancelled: bool,
    failure: Option<DocumentSceneError>,
    pending: RetirementDemand,
    last_turn_work: u64,
    last_turn_semantic_work: u64,
    child_work: u64,
    child_semantic: u64,
}

impl DecorationJob {
    /// 🚀️ A job over local path segments; `transform` only sets the flattening precision, the rings stay local.
    pub fn new(segments: Vec<PathSegment>, transform: [f64; 6], fill_rule: FillRule, stroke: StrokeStyle) -> Self {
        Self { segments, transform, tolerance: DECORATION_TOLERANCE, fill_rule, stroke, kernel: Vec::new(), flatten: None, flatten_retirement: None, flat: Vec::new(), closed: Vec::new(), open: Vec::new(), region: Vec::new(), outline: None, outline_retirements: Vec::new(), band: Vec::new(), operands: Vec::new(), boolean: None, boolean_retirements: Vec::new(), clip_operands: Vec::new(), union_operands: Vec::new(), combined: Vec::new(), spent_combined: Vec::new(), rings: Vec::new(), output: Vec::new(), phase: "admit", at: 0, point: 0, magnitude: 1.0, work: 0, cancelled: false, failure: None, pending: RetirementDemand { depth: 1, ..Default::default() }, last_turn_work: 0, last_turn_semantic_work: 0, child_work: 0, child_semantic: 0 }
    }

    /// 📏️ Flattens curves to `tolerance` drawing units instead of [`DECORATION_TOLERANCE`].
    pub fn with_tolerance(mut self, tolerance: f64) -> Self {
        self.tolerance = tolerance;
        self
    }

    fn style(&self, width: f64) -> StrokeGeometryStyle {
        StrokeGeometryStyle {
            width,
            cap: match self.stroke.cap { StrokeCap::Butt => StrokeGeometryCap::Butt, StrokeCap::Round => StrokeGeometryCap::Round, StrokeCap::Square => StrokeGeometryCap::Square },
            join: match self.stroke.join { StrokeJoin::Miter => StrokeGeometryJoin::Miter, StrokeJoin::Round => StrokeGeometryJoin::Round, StrokeJoin::Bevel => StrokeGeometryJoin::Bevel },
            miter_limit: self.stroke.miter_limit_or_default(),
            dash: self.stroke.dash.as_ref().map(|dash| dash.iter().copied().collect()).unwrap_or_default(),
            dash_offset: self.stroke.dash_offset.unwrap_or(0.0),
        }
    }

    fn boolean_input(&self, operation: BooleanOperation, operands: Vec<BooleanOperand>) -> BooleanInput {
        BooleanInput { operation, operands, epsilon: 1e-8_f64.max(self.magnitude * f64::EPSILON * 32.0), max_edges: 262144, max_parameters: 1048576, max_atomic_edges: 262144, max_segments: 327680, max_work: MAXIMUM_WORK }
    }

    fn split(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<(), DocumentSceneError> {
        let Some(contour) = self.flat.get(self.at) else {
            self.phase = "band";
            return Ok(());
        };
        let closed = contour.closed;
        let target = if closed { &mut self.closed } else { &mut self.open };
        if self.point == 0 {
            if push(target, work, effect, || StrokeContour { points: Vec::new(), closed })? {
                if closed && self.stroke.align.is_some() && !push(&mut self.region, work, effect, Vec::new)? {
                    target.pop();
                    return Ok(());
                }
                self.point = 1;
            }
        } else if let Some(&point) = contour.points.get(self.point - 1) {
            let points = &mut target.last_mut().ok_or_else(DocumentSceneError::held)?.points;
            if points.len() < self.point && !push(points, work, effect, || point)? {
                return Ok(());
            }
            if closed && self.stroke.align.is_some() {
                let ring = self.region.last_mut().ok_or_else(DocumentSceneError::held)?;
                if !push(ring, work, effect, || point)? {
                    return Ok(());
                }
            }
            self.magnitude = self.magnitude.max(point[0].abs()).max(point[1].abs());
            self.point += 1;
        } else {
            let kind = if self.phase == "split" { self.stroke.start_arrow.as_ref() } else { self.stroke.end_arrow.as_ref() };
            if let (false, Some(kind)) = (closed, kind) {
                if let Some((tip, outward)) = end(&contour.points, self.phase == "split") {
                    let ring = arrowhead(kind.clone(), tip, outward, self.stroke.width);
                    if !push(&mut self.operands, work, effect, || BooleanOperand { contours: vec![ring], fill_rule: BooleanFillRule::Nonzero })? {
                        return Ok(());
                    }
                }
            }
            if self.phase == "split" {
                self.phase = "splitEnd";
            } else {
                self.phase = "split";
                self.at += 1;
                self.point = 0;
            }
        }
        Ok(())
    }

    fn cursor(&self) -> (&'static str, usize, usize, usize, usize) {
        (self.phase, self.at, self.point, self.kernel.len(), self.operands.len())
    }

    fn step(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<(), DocumentSceneError> {
        match self.phase {
            "admit" => {
                if self.stroke.width <= 0.0 {
                    self.phase = "complete";
                } else if let Some(segment) = self.segments.get(self.kernel.len()) {
                    push(&mut self.kernel, work, effect, || semio_s_artifact_draw_drawing_geometry::to_kernel_segment(segment))?;
                } else {
                    self.flatten = Some(PathFlattenJob::new(PathFlattenInput { segments: std::mem::take(&mut self.kernel), transform: self.transform, tolerance: self.tolerance }));
                    self.phase = "flatten";
                }
            }
            "flatten" => {
                let child = self.flatten.as_mut().ok_or_else(DocumentSceneError::held)?;
                if child.result().is_ok() {
                    let (retirement, output) = self.flatten.take().ok_or_else(DocumentSceneError::held)?.into_retirement();
                    self.flatten_retirement = Some(retirement);
                    self.flat = output.ok_or_else(DocumentSceneError::held)?;
                    self.phase = "split";
                } else {
                    let result = child.advance(1, work, effect);
                    self.child_work = child.last_turn_work();
                    self.child_semantic = child.last_turn_semantic_work();
                    result?;
                }
            }
            "split" | "splitEnd" => self.split(work, effect)?,
            "band" | "openBand" => {
                let open = self.phase == "openBand";
                let source = if open { &self.open } else { &self.closed };
                if source.is_empty() {
                    self.phase = if open { "union" } else { "openBand" };
                    return Ok(());
                }
                let width = if !open && self.stroke.align.is_some() { self.stroke.width * 2.0 } else { self.stroke.width };
                let contours = std::mem::take(if open { &mut self.open } else { &mut self.closed });
                self.outline = Some(StrokeOutlineJob::new(StrokeOutlineInput { contours, transform: self.transform, tolerance: self.tolerance, style: self.style(width) }));
                self.phase = if open { "openBanding" } else { "banding" };
            }
            "banding" | "openBanding" => {
                let child = self.outline.as_mut().ok_or_else(DocumentSceneError::held)?;
                if child.result().is_ok() {
                    if !push(&mut self.outline_retirements, work, effect, || {
                        let (retirement, output) = self.outline.take().expect("completed stroke outline").into_retirement();
                        self.band = output.unwrap_or_default();
                        retirement
                    })? {
                        return Ok(());
                    }
                    self.phase = if self.phase == "openBanding" { "openOperand" } else if self.stroke.align.is_some() { "clip" } else { "closedOperand" };
                } else {
                    let result = child.advance(1, work, effect);
                    self.child_work = child.last_turn_work();
                    self.child_semantic = child.last_turn_semantic_work();
                    result?;
                }
            }
            "closedOperand" | "openOperand" => {
                let next = if self.phase == "openOperand" { "union" } else { "openBand" };
                if !self.band.is_empty() && !push(&mut self.operands, work, effect, || BooleanOperand { contours: std::mem::take(&mut self.band), fill_rule: BooleanFillRule::Nonzero })? {
                    return Ok(());
                }
                self.phase = next;
            }
            "clip" => {
                let operation = if self.stroke.align == Some(StrokeAlignment::Inside) { BooleanOperation::Intersection } else { BooleanOperation::Difference };
                let rule = if self.fill_rule == FillRule::Evenodd { BooleanFillRule::Evenodd } else { BooleanFillRule::Nonzero };
                let operands = vec![BooleanOperand { contours: std::mem::take(&mut self.band), fill_rule: BooleanFillRule::Nonzero }, BooleanOperand { contours: std::mem::take(&mut self.region), fill_rule: rule }];
                self.boolean = Some(BooleanJob::new(self.boolean_input(operation, operands)));
                self.phase = "clipping";
            }
            "union" => {
                if self.operands.is_empty() {
                    self.phase = "complete";
                } else {
                    let operands = std::mem::take(&mut self.operands);
                    self.boolean = Some(BooleanJob::new(self.boolean_input(BooleanOperation::Union, operands)));
                    self.phase = "uniting";
                }
            }
            "clipping" | "uniting" => {
                let child = self.boolean.as_mut().ok_or_else(DocumentSceneError::held)?;
                if child.result().is_ok() {
                    let clipping = self.phase == "clipping";
                    if !push(&mut self.boolean_retirements, work, effect, || {
                        let (retirement, operands, output) = self.boolean.take().expect("completed stroke boolean").into_retirement();
                        *if clipping { &mut self.clip_operands } else { &mut self.union_operands } = operands;
                        self.combined = output.unwrap_or_default();
                        retirement
                    })? {
                        return Ok(());
                    }
                    self.at = 0;
                    self.phase = if clipping { "clipRings" } else { "rings" };
                } else {
                    let result = child.advance(1, work, effect);
                    self.child_work = child.last_turn_work();
                    self.child_semantic = child.last_turn_semantic_work();
                    result?;
                }
            }
            "clipRings" | "rings" => match self.combined.get(self.at) {
                Some(&semio_framework_2d::PathSegment::Move { to }) => {
                    if push(&mut self.rings, work, effect, || vec![to])? {
                        self.at += 1;
                    }
                }
                Some(&semio_framework_2d::PathSegment::Line { to }) => {
                    let ring = self.rings.last_mut().ok_or_else(DocumentSceneError::held)?;
                    if push(ring, work, effect, || to)? {
                        self.at += 1;
                    }
                }
                Some(_) => self.at += 1,
                None => {
                    if self.phase == "rings" {
                        self.output = std::mem::take(&mut self.rings);
                        self.phase = "complete";
                    } else {
                        if !self.rings.is_empty() && !push(&mut self.operands, work, effect, || BooleanOperand { contours: std::mem::take(&mut self.rings), fill_rule: BooleanFillRule::Nonzero })? {
                            return Ok(());
                        }
                        self.spent_combined = std::mem::take(&mut self.combined);
                        self.phase = "openBand";
                    }
                }
            },
            _ => return Err(failed("Stroke decoration phase is invalid")),
        }
        Ok(())
    }

    /// ⏭️ Performs at most one funded step; `true` once the rings are complete.
    pub fn advance(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, DocumentSceneError> {
        self.last_turn_work = 0;
        self.last_turn_semantic_work = 0;
        if self.cancelled {
            return Err(DocumentSceneError::Cancelled);
        }
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.phase == "complete" {
            return Ok(true);
        }
        if !work.admits_absolute(self.pending) {
            work.require_absolute(self.pending);
            return Ok(false);
        }
        let Some(root) = work.enter() else {
            self.pending = work.next_demand();
            return Ok(false);
        };
        let before = work.receipt();
        let cursor = self.cursor();
        self.child_work = 0;
        self.child_semantic = 0;
        let result = if self.work >= MAXIMUM_WORK { Err(failed("Stroke decoration exceeds work limit")) } else { self.step(work, effect) };
        let advanced = work.receipt() != before || self.cursor() != cursor || result.is_err();
        let semantic = if self.child_semantic > 0 { self.child_semantic } else { u64::from(advanced) };
        let used = self.child_work.max(u64::from(advanced || semantic > 0));
        if used > 0 {
            work.note_source(root);
        }
        work.exit();
        self.pending = work.next_demand();
        self.last_turn_work = used;
        self.last_turn_semantic_work = semantic;
        self.work += semantic;
        if let Err(error) = result {
            self.failure = Some(error.clone());
            return Err(error);
        }
        Ok(self.phase == "complete")
    }

    pub fn next_work_demand(&self) -> RetirementDemand {
        self.pending
    }
    pub fn last_turn_work(&self) -> u64 {
        self.last_turn_work
    }
    pub fn last_turn_semantic_work(&self) -> u64 {
        self.last_turn_semantic_work
    }
    pub fn failure_pending(&self) -> bool {
        self.failure.is_some() || self.flatten.as_ref().is_some_and(PathFlattenJob::failure_pending) || self.outline.as_ref().is_some_and(StrokeOutlineJob::failure_pending) || self.boolean.as_ref().is_some_and(BooleanJob::failure_pending)
    }
    pub fn settlement_pending(&self) -> bool {
        self.phase == "complete" || self.flatten.as_ref().is_some_and(PathFlattenJob::settlement_pending) || self.outline.as_ref().is_some_and(StrokeOutlineJob::settlement_pending) || self.boolean.as_ref().is_some_and(BooleanJob::settlement_pending)
    }
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
    /// 📤️ The completed rings, under the nonzero rule and in local coordinates.
    pub fn result(&self) -> Result<&Vec<Vec<Point>>, DocumentSceneError> {
        if self.cancelled {
            return Err(DocumentSceneError::Cancelled);
        }
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.phase != "complete" {
            return Err(DocumentSceneError::Incomplete);
        }
        Ok(&self.output)
    }
    /// 🧹️ Moves completed rings out and retains every private owner for granted cleanup.
    pub fn into_retirement(mut self) -> (DecorationRetirement, Option<Vec<Vec<Point>>>) {
        let output = if self.phase == "complete" && !self.cancelled && self.failure.is_none() { Some(std::mem::take(&mut self.output)) } else { None };
        self.cancelled = true;
        (DecorationRetirement::new(self), output)
    }
}
semio_framework_2d::physical_work_retirement!(DecorationRetirement, DecorationJob);

/// 🚰️ Drives one job for at most `steps` funded steps and always retires it; `None` when the steps ran out.
fn drive(mut job: DecorationJob, steps: &mut usize) -> Result<Option<Vec<Vec<Point>>>, DocumentSceneError> {
    let mut turns = BlockingTurns::new(MAXIMUM_WORK);
    while *steps > 0 {
        *steps -= 1;
        if turns.turn(CEILING, |effect| job.advance(&mut RetainedWorkLedger::new(effect.grant()), effect)).map_err(DocumentSceneError::Refused)?? {
            break;
        }
        if job.last_turn_work() == 0 {
            return Err(failed("Stroke decoration made no progress"));
        }
    }
    let (mut retired, output) = job.into_retirement();
    while !retired.terminal_is_empty() {
        let mut body = 0;
        let mut quoted = None;
        for _ in 0..8 {
            let demand = retired.next_demand(body).map_err(DocumentSceneError::Refused)?;
            if demand.copy_bytes <= body {
                quoted = Some(demand);
                break;
            }
            body = demand.copy_bytes;
        }
        let demand = quoted.ok_or_else(|| failed("Stroke decoration retirement quote did not settle"))?;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        let RetainedWorkPoll::Complete(turn) = turns.turn(grant, |effect| retired.close_step(body, effect)).map_err(DocumentSceneError::Refused)? else {
            return Err(failed("Stroke decoration retirement stayed pending"));
        };
        if turn.work == 0 || turn.result.is_err() {
            return Err(failed("Stroke decoration retirement made no progress"));
        }
    }
    Ok(output)
}

/// 🖊️ The filled rings, under the nonzero rule and in local coordinates, that one stroke paints, resolved in one blocking call.
/// Inside and outside alignment apply to closed contours only; open contours stay centred and alone carry arrowheads.
pub fn decorated_outline(segments: &[PathSegment], transform: [f64; 6], fill_rule: &FillRule, stroke: &StrokeStyle) -> Result<Vec<Vec<Point>>, DocumentSceneError> {
    let mut steps = usize::MAX;
    drive(DecorationJob::new(segments.to_vec(), transform, fill_rule.clone(), stroke.clone()), &mut steps)?.ok_or_else(DocumentSceneError::held)
}

/// ⏳️ Decoration steps one drag preview frame may spend across all dragged layers.
pub const DECORATION_PREVIEW_STEPS: usize = 20_000;
const DECORATION_PREVIEW_SEGMENTS: usize = 512;

/// 🏹️ The arrowheads of every open contour, read from the control polygon without flattening; contours with arcs are skipped.
pub fn arrowheads(segments: &[PathSegment], stroke: &StrokeStyle) -> Vec<Vec<Point>> {
    let mut heads = Vec::new();
    let mut points: Vec<Point> = Vec::new();
    let mut skipped = false;
    for (at, segment) in segments.iter().enumerate() {
        match *segment {
            PathSegment::Move { to } => {
                points.clear();
                points.push(to);
                skipped = false;
            }
            PathSegment::Line { to } => points.push(to),
            PathSegment::Quad { ctrl, to } => points.extend([ctrl, to]),
            PathSegment::Cubic { ctrl1, ctrl2, to } => points.extend([ctrl1, ctrl2, to]),
            PathSegment::Arc { to, .. } => {
                points.push(to);
                skipped = true;
            }
            PathSegment::Close => {
                points.clear();
                continue;
            }
        }
        if !skipped && matches!(segments.get(at + 1), None | Some(PathSegment::Move { .. })) {
            for (kind, at_start) in [(&stroke.start_arrow, true), (&stroke.end_arrow, false)] {
                if let (Some(kind), Some((tip, outward))) = (kind, end(&points, at_start)) {
                    heads.push(arrowhead(kind.clone(), tip, outward, stroke.width));
                }
            }
        }
    }
    heads
}

fn ring_segments(rings: Vec<Vec<Point>>) -> Vec<PathSegment> {
    rings.into_iter().flat_map(|ring| ring.into_iter().enumerate().map(|(at, to)| if at == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }).chain([PathSegment::Close])).collect()
}

/// 👀️ A frame-bounded preview of one decorated stroke: whether the plain centred stroke must still be drawn, and the filled outline to draw over it.
pub fn preview_decoration(segments: &[PathSegment], transform: [f64; 6], fill_rule: &FillRule, stroke: &StrokeStyle, steps: &mut usize) -> Result<(bool, Vec<PathSegment>), DocumentSceneError> {
    if stroke.align.is_some() && segments.len() <= DECORATION_PREVIEW_SEGMENTS {
        if let Some(rings) = drive(DecorationJob::new(segments.to_vec(), transform, fill_rule.clone(), stroke.clone()), steps)? {
            return Ok((false, ring_segments(rings)));
        }
    }
    Ok((true, ring_segments(arrowheads(segments, stroke))))
}

/// 📊️ Position of the plan-wide decoration.
#[derive(Clone, Copy, Debug)]
pub struct DocumentDecorationProgress {
    pub phase: &'static str,
    pub nodes: usize,
    pub total: usize,
    pub work: u64,
    pub done: bool,
}

/// 🪧️ Whether any node of the plan carries alignment or arrowheads and therefore needs resolving.
pub fn needs_decoration(plan: &DocumentScenePlan) -> bool {
    plan.nodes.iter().any(decorated)
}

fn decorated(node: &DocumentSceneNode) -> bool {
    matches!(&node.content, DocumentSceneContent::Path { stroke: Some(stroke), .. } | DocumentSceneContent::Glyphs { stroke: Some(stroke), .. } if stroke.decorated())
}

/// 🪄️ Replaces every decorated stroke of a completed plan: the layer keeps its geometry and fill, and a second node under the same identity paints the resolved outline.
#[derive(semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct DocumentDecorationJob {
    plan: DocumentScenePlan,
    nodes: Vec<DocumentSceneNode>,
    current: Option<DocumentSceneNode>,
    segments: Vec<PathSegment>,
    child: Option<DecorationJob>,
    retired: Vec<DecorationRetirement>,
    rings: Vec<Vec<Point>>,
    spent_rings: Vec<Vec<Vec<Point>>>,
    outline: Vec<PathSegment>,
    paint: Option<FillStyle>,
    phase: &'static str,
    at: usize,
    point: usize,
    total: usize,
    done: usize,
    work: u64,
    cancelled: bool,
    failure: Option<DocumentSceneError>,
    pending: RetirementDemand,
    last_turn_work: u64,
    last_turn_semantic_work: u64,
    child_work: u64,
    child_semantic: u64,
}

impl DocumentDecorationJob {
    pub fn new(plan: DocumentScenePlan) -> Self {
        let total = plan.nodes.len();
        Self { plan, nodes: Vec::new(), current: None, segments: Vec::new(), child: None, retired: Vec::new(), rings: Vec::new(), spent_rings: Vec::new(), outline: Vec::new(), paint: None, phase: "reverse", at: 0, point: 0, total, done: 0, work: 0, cancelled: false, failure: None, pending: RetirementDemand { depth: 1, ..Default::default() }, last_turn_work: 0, last_turn_semantic_work: 0, child_work: 0, child_semantic: 0 }
    }

    fn keep(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>, next: &'static str) -> Result<(), DocumentSceneError> {
        if self.nodes.len() == self.nodes.capacity() {
            let target = self.nodes.capacity().max(self.total).saturating_mul(2).max(1);
            if !work.reserve_vec(&mut self.nodes, target, effect.actual()).map_err(failed)? {
                return Ok(());
            }
        }
        if work.vec_slot(&mut self.nodes).map_err(failed)? {
            let node = self.current.take().ok_or_else(DocumentSceneError::held)?;
            work.vec_push(&mut self.nodes, node).map_err(|(message, node)| {
                self.current = Some(node);
                failed(message)
            })?;
            self.phase = next;
        }
        Ok(())
    }

    fn cursor(&self) -> (&'static str, usize, usize, usize, usize) {
        (self.phase, self.at, self.point, self.segments.len(), self.outline.len())
    }

    fn step(&mut self, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<(), DocumentSceneError> {
        match self.phase {
            "reverse" => {
                if self.at < self.total / 2 {
                    self.plan.nodes.swap(self.at, self.total - 1 - self.at);
                    self.at += 1;
                } else {
                    self.phase = "next";
                }
            }
            "next" => {
                self.current = self.plan.nodes.pop();
                self.phase = match &self.current {
                    None => "finish",
                    Some(node) if decorated(node) => "copy",
                    Some(_) => "keep",
                };
                self.point = 0;
            }
            "keep" => {
                self.keep(work, effect, "next")?;
                self.done = self.total - self.plan.nodes.len();
            }
            "copy" => {
                let node = self.current.as_mut().ok_or_else(DocumentSceneError::held)?;
                let (DocumentSceneContent::Path { segments, fill_rule, stroke, .. } | DocumentSceneContent::Glyphs { segments, fill_rule, stroke, .. }) = &mut node.content else {
                    return Err(DocumentSceneError::held());
                };
                if let Some(segment) = segments.get(self.segments.len()) {
                    push(&mut self.segments, work, effect, || segment.clone())?;
                } else {
                    let mut stroke = stroke.take().ok_or_else(DocumentSceneError::held)?;
                    self.paint = Some(stroke.paint.take().unwrap_or(FillStyle::Solid { color: stroke.color }));
                    self.child = Some(DecorationJob::new(std::mem::take(&mut self.segments), node.transform, fill_rule.clone(), stroke));
                    self.phase = "outline";
                }
            }
            "outline" => {
                let child = self.child.as_mut().ok_or_else(DocumentSceneError::held)?;
                if child.result().is_ok() {
                    if push(&mut self.retired, work, effect, || {
                        let (retirement, output) = self.child.take().expect("completed stroke decoration").into_retirement();
                        self.rings = output.unwrap_or_default();
                        retirement
                    })? {
                        self.at = 0;
                        self.point = 0;
                        self.phase = "path";
                    }
                } else {
                    let result = child.advance(work, effect);
                    self.child_work = child.last_turn_work();
                    self.child_semantic = child.last_turn_semantic_work();
                    result?;
                }
            }
            "path" => match self.rings.get(self.at) {
                Some(ring) => {
                    let next = ring.get(self.point).map(|&to| if self.point == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } });
                    let closing = next.is_none();
                    if push(&mut self.outline, work, effect, || next.unwrap_or(PathSegment::Close))? {
                        if closing {
                            self.at += 1;
                            self.point = 0;
                        } else {
                            self.point += 1;
                        }
                    }
                }
                None => {
                    if push(&mut self.spent_rings, work, effect, || std::mem::take(&mut self.rings))? {
                        self.phase = "base";
                    }
                }
            },
            "base" => self.keep(work, effect, "paint")?,
            "paint" => {
                let base = self.nodes.last().ok_or_else(DocumentSceneError::held)?;
                self.current = Some(DocumentSceneNode {
                    source_path: base.source_path.clone(),
                    locked_ancestors: base.locked_ancestors,
                    id: base.id.clone(),
                    groups: base.groups.clone(),
                    transform: base.transform,
                    opacity: base.opacity,
                    blend_mode: base.blend_mode.clone(),
                    visible: base.visible,
                    content: DocumentSceneContent::Path { segments: std::mem::take(&mut self.outline), fill_rule: FillRule::Nonzero, fill: self.paint.take(), stroke: None },
                });
                self.phase = "keep";
            }
            "finish" => {
                std::mem::swap(&mut self.plan.nodes, &mut self.nodes);
                self.done = self.total;
                self.phase = "complete";
            }
            _ => return Err(failed("Stroke decoration phase is invalid")),
        }
        Ok(())
    }

    /// ⏭️ Performs at most `budget` funded steps.
    pub fn advance(&mut self, budget: usize, work: &mut RetainedWorkLedger, effect: &mut RetainedAllocationEffect<'_>) -> Result<DocumentDecorationProgress, DocumentSceneError> {
        self.last_turn_work = 0;
        self.last_turn_semantic_work = 0;
        if self.cancelled {
            return Err(DocumentSceneError::Cancelled);
        }
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if !work.admits_absolute(self.pending) {
            work.require_absolute(self.pending);
            return Ok(self.progress());
        }
        for _ in 0..budget {
            if self.phase == "complete" {
                break;
            }
            let Some(root) = work.enter() else {
                break;
            };
            let before = work.receipt();
            let cursor = self.cursor();
            self.child_work = 0;
            self.child_semantic = 0;
            let result = self.step(work, effect);
            let advanced = work.receipt() != before || self.cursor() != cursor || result.is_err();
            let semantic = if self.child_semantic > 0 { self.child_semantic } else { u64::from(advanced) };
            let used = self.child_work.max(u64::from(advanced || semantic > 0));
            if used > 0 {
                work.note_source(root);
            }
            work.exit();
            self.pending = work.next_demand();
            self.last_turn_work += used;
            self.last_turn_semantic_work += semantic;
            self.work += semantic;
            if let Err(error) = result {
                self.failure = Some(error.clone());
                return Err(error);
            }
            if work.blocked() || used == 0 || effect.actual().is_some() {
                break;
            }
        }
        Ok(self.progress())
    }

    pub fn progress(&self) -> DocumentDecorationProgress {
        DocumentDecorationProgress { phase: self.phase, nodes: self.done, total: self.total, work: self.work, done: self.phase == "complete" }
    }
    pub fn last_turn_work(&self) -> u64 {
        self.last_turn_work
    }
    pub fn last_turn_semantic_work(&self) -> u64 {
        self.last_turn_semantic_work
    }
    pub fn failure_pending(&self) -> bool {
        self.failure.is_some() || self.child.as_ref().is_some_and(DecorationJob::failure_pending)
    }
    pub fn settlement_pending(&self) -> bool {
        self.phase == "complete" || self.phase == "finish" || self.child.as_ref().is_some_and(DecorationJob::settlement_pending)
    }
    pub fn cancel(&mut self) {
        self.cancelled = true;
    }
    pub fn result(&self) -> Result<(), DocumentSceneError> {
        if self.cancelled {
            return Err(DocumentSceneError::Cancelled);
        }
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        if self.phase != "complete" {
            return Err(DocumentSceneError::Incomplete);
        }
        Ok(())
    }
    /// 🧹️ Moves the decorated plan out and retains every private owner for granted cleanup.
    pub fn into_retirement(mut self) -> (DocumentDecorationRetirement, Option<DocumentScenePlan>) {
        let output = if self.phase == "complete" && !self.cancelled && self.failure.is_none() { Some(std::mem::take(&mut self.plan)) } else { None };
        self.cancelled = true;
        (DocumentDecorationRetirement::new(self), output)
    }
}
semio_framework_2d::physical_work_retirement!(DocumentDecorationRetirement, DocumentDecorationJob);

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
