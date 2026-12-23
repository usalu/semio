//! 🧱️ Kernel impl of the drawing kernel: the `DrawingKernel` implementation of the drawing store. See [`super`].

use super::*;
use super::affine_path_geometry::transform_segments;
use super::store_and_geometry::intersect_clips;
use semio_framework_2d::booleans::paths::PathBooleanOperand;

// #region 🔖️KernelImpl
impl DrawingKernel for DrawingStore {
    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Rect, DrawingNode::Rect { x, y, width, height })
    }

    fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Ellipse, DrawingNode::Ellipse { cx, cy, rx, ry })
    }

    fn circle(&mut self, cx: f64, cy: f64, r: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Circle, DrawingNode::Circle { cx, cy, r })
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Line, DrawingNode::Line { x1, y1, x2, y2 })
    }

    fn polygon(&mut self, points: &[semio_framework_2d::Vec2]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if points.len() < 3 {
            return Err(semio_framework_2d::DrawingError::InvalidInput("polygon needs at least 3 points".into()));
        }
        self.register(DrawingKind::Polygon, DrawingNode::Polygon { points: points.to_vec() })
    }

    fn polyline_path(&mut self, points: &[semio_framework_2d::Vec2]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if points.len() < 2 {
            return Err(semio_framework_2d::DrawingError::InvalidInput("polyline needs at least 2 points".into()));
        }
        self.register(DrawingKind::Path, DrawingNode::Path { segments: polyline_segments(points) })
    }

    fn rect_path(&mut self, x: f64, y: f64, width: f64, height: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Path, DrawingNode::Path { segments: rect_segments(x, y, width, height) })
    }

    fn path(&mut self, segments: &[semio_framework_2d::PathSegment]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        use semio_framework_2d::PathSegment;
        if segments.len() < 2 || !matches!(segments[0], PathSegment::Move { .. }) {
            return Err(semio_framework_2d::DrawingError::InvalidInput("path needs a move followed by at least one segment".into()));
        }
        let finite = segments.iter().all(|segment| match segment {
            PathSegment::Move { to } | PathSegment::Line { to } => to.iter().all(|value| value.is_finite()),
            PathSegment::Quad { ctrl, to } => ctrl.iter().chain(to).all(|value| value.is_finite()),
            PathSegment::Cubic { ctrl1, ctrl2, to } => ctrl1.iter().chain(ctrl2).chain(to).all(|value| value.is_finite()),
            PathSegment::Arc { rx, ry, rotation, to, .. } => [rx, ry, rotation].into_iter().chain(to).all(|value| value.is_finite()),
            PathSegment::Close => true,
        });
        if !finite {
            return Err(semio_framework_2d::DrawingError::InvalidInput("path requires finite coordinates".into()));
        }
        self.register(DrawingKind::Path, DrawingNode::Path { segments: segments.to_vec() })
    }

    fn set_fill(&mut self, handle: &DrawingHandle, fill: FillStyle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.fill = Some(fill))
    }

    fn set_stroke(&mut self, handle: &DrawingHandle, stroke: StrokeStyle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.stroke = Some(stroke))
    }

    fn set_opacity(&mut self, handle: &DrawingHandle, opacity: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if !(0.0..=1.0).contains(&opacity) {
            return Err(semio_framework_2d::DrawingError::InvalidInput("opacity must lie between 0 and 1".into()));
        }
        self.with_mutated(handle, |entry| entry.opacity = opacity)
    }

    fn linear_gradient_fill(&mut self, handle: &DrawingHandle, x1: f64, y1: f64, x2: f64, y2: f64, stops: &[GradientStop]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.set_fill(handle, FillStyle::LinearGradient { x1, y1, x2, y2, stops: stops.to_vec() })
    }

    fn translate(&mut self, handle: &DrawingHandle, dx: f64, dy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.transform = entry.transform.multiply(Affine2D::translate(dx, dy)))
    }

    fn rotate(&mut self, handle: &DrawingHandle, angle: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.transform = entry.transform.multiply(Affine2D::rotate(angle)))
    }

    fn scale(&mut self, handle: &DrawingHandle, sx: f64, sy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.transform = entry.transform.multiply(Affine2D::scale(sx, sy)))
    }

    fn transform(&mut self, handle: &DrawingHandle, transform: Affine2D) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if !transform.0.iter().all(|value| value.is_finite()) {
            return Err(semio_framework_2d::DrawingError::InvalidInput("transform requires finite coefficients".into()));
        }
        self.with_mutated(handle, |entry| entry.transform = transform.multiply(entry.transform))
    }

    fn group(&mut self, children: &[DrawingHandle]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if children.is_empty() {
            return Err(semio_framework_2d::DrawingError::InvalidInput("group needs children".into()));
        }
        children.iter().try_for_each(|child| self.entry(child).map(drop))?;
        let handles: Vec<String> = children.iter().map(|h| h.as_str().to_string()).collect();
        self.register(DrawingKind::Group, DrawingNode::Group { children: handles })
    }

    fn bool_union(&mut self, a: &DrawingHandle, b: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.bool_operation(a, b, "union")
    }

    fn bool_difference(&mut self, a: &DrawingHandle, b: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.bool_operation(a, b, "difference")
    }

    fn bool_intersection(&mut self, a: &DrawingHandle, b: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.bool_operation(a, b, "intersection")
    }

    fn bool_xor(&mut self, a: &DrawingHandle, b: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.bool_operation(a, b, "xor")
    }

    fn bool_op_many(&mut self, operation: &str, handles: &[DrawingHandle]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if handles.is_empty() {
            return Err(semio_framework_2d::DrawingError::InvalidInput("boolean operation needs at least one handle".into()));
        }
        if handles.len() == 1 {
            return self.fork(&handles[0]);
        }
        let operands = handles.iter().map(|handle| self.operand(handle)).collect::<Result<Vec<_>, _>>()?;
        let merged = boolean_operands(operands, operation)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: merged })
    }

    fn boolean_segments(&self, a: &[semio_framework_2d::PathSegment], b: &[semio_framework_2d::PathSegment], operation: &str) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
        boolean_operands([a, b].map(|segments| operand(segments.to_vec(), Affine2D::identity())).into(), operation)
    }



    fn text(&mut self, x: f64, y: f64, content: &str, size: f64, family: DrawingFontFamily) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if !x.is_finite() || !y.is_finite() || !size.is_finite() || size <= 0.0 { return Err(semio_framework_2d::DrawingError::InvalidInput("text requires finite coordinates and a positive size".into())); }
        if content.len() > 4096 { return Err(semio_framework_2d::DrawingError::InvalidInput("text exceeds the synchronous drawing limit".into())); }
        self.register(DrawingKind::Text, DrawingNode::Text { x, y, content: content.to_string(), size, family })
    }

    fn apply_clip(&mut self, target: &DrawingHandle, clip: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        let region = self.region(clip)?;
        let entry = self.entry(target)?;
        let local = entry.transform.inverse().map_or_else(Vec::new, |inverse| transform_segments(&region, inverse));
        let narrowed = intersect_clips(entry.clip, Some(local), entry.transform)?;
        self.with_mutated(target, |entry| entry.clip = narrowed)
    }

    fn flatten_scene(&self, handle: &DrawingHandle) -> Result<DrawingScene, semio_framework_2d::DrawingError> {
        self.flatten_scene_sync(handle)
    }

    fn export_svg(&self, handle: &DrawingHandle) -> Result<String, semio_framework_2d::DrawingError> {
        self.export_svg_sync(handle)
    }

    fn export_pdf(&self, handle: &DrawingHandle) -> Result<Vec<u8>, semio_framework_2d::DrawingError> {
        self.export_pdf_sync(handle)
    }


    fn kind(&self, handle: &DrawingHandle) -> Result<DrawingKind, semio_framework_2d::DrawingError> {
        Ok(self.entry(handle)?.kind)
    }

    fn dispose(&mut self, handle: &DrawingHandle) {
        self.dispose_sync(handle);
    }

    fn retain_sync(&mut self, live: &HashSet<String>) {
        DrawingStore::retain_sync(self, live);
    }
}

impl DrawingStore {
    fn bool_operation(&mut self, a: &DrawingHandle, b: &DrawingHandle, operation: &str) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        let operands = vec![self.operand(a)?, self.operand(b)?];
        let merged = boolean_operands(operands, operation)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: merged })
    }

    /// 🧩️ The filled outlines of a drawing's visible leaves, one operand per leaf, in the drawing's parent space.
    fn outlines(&self, handle: &DrawingHandle) -> Result<Vec<PathBooleanOperand>, semio_framework_2d::DrawingError> {
        self.leaves(handle)?
            .into_iter()
            .map(|leaf| {
                if matches!(leaf.node, DrawingNode::Text { .. }) {
                    return Err(semio_framework_2d::DrawingError::InvalidInput("text has no outline to combine or clip with".into()));
                }
                let shape = operand(DrawingStore::node_to_segments(&leaf.node), leaf.transform);
                match leaf.clip {
                    Some(clip) => Ok(operand(boolean_operands(vec![shape, operand(clip, leaf.transform)], "intersection")?, Affine2D::identity())),
                    None => Ok(shape),
                }
            })
            .collect()
    }

    /// 🫧️ One drawing as one boolean operand: its single outline as authored, or the union of its leaves.
    fn operand(&self, handle: &DrawingHandle) -> Result<PathBooleanOperand, semio_framework_2d::DrawingError> {
        let mut outlines = self.outlines(handle)?;
        while outlines.len() > 1 {
            let rest = outlines.split_off(outlines.len().min(MAX_OPERANDS));
            let merged = operand(boolean_operands(outlines, "union")?, Affine2D::identity());
            outlines = std::iter::once(merged).chain(rest).collect();
        }
        Ok(outlines.pop().unwrap_or_else(|| operand(Vec::new(), Affine2D::identity())))
    }

    /// 🔲️ The area a drawing covers, as one path in its parent space.
    fn region(&self, handle: &DrawingHandle) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
        let operand = self.operand(handle)?;
        Ok(transform_segments(&operand.segments, Affine2D(operand.transform)))
    }
}
// #endregion 🔖️KernelImpl

/// 📏️ Most operands one boolean job accepts.
const MAX_OPERANDS: usize = 1024;
/// 📏️ Largest distance between a curve and the polyline a boolean replaces it with, in world units.
const BOOLEAN_TOLERANCE: f64 = 0.01;

/// 🧷️ A nonzero-filled operand flattened to [`BOOLEAN_TOLERANCE`] after its transform.
fn operand(segments: Vec<semio_framework_2d::PathSegment>, transform: Affine2D) -> PathBooleanOperand {
    PathBooleanOperand { segments, transform: transform.0, tolerance: BOOLEAN_TOLERANCE, fill_rule: semio_framework_2d::booleans::BooleanFillRule::Nonzero }
}

/// 🤝️ The overlap of two paths of one local space, flattened finely enough for a placement stretching by `stretch`.
pub(super) fn intersect_paths(a: Vec<semio_framework_2d::PathSegment>, b: Vec<semio_framework_2d::PathSegment>, stretch: f64) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
    let tolerance = (BOOLEAN_TOLERANCE / stretch).clamp(1e-6, 16.0);
    let operands = [a, b].map(|segments| PathBooleanOperand { tolerance, ..operand(segments, Affine2D::identity()) });
    boolean_operands(operands.into(), "intersection")
}

/// 🔢️ The largest coordinate an operand reaches after its transform, scaling the boolean's numeric epsilon.
fn magnitude(operand: &PathBooleanOperand) -> f64 {
    use semio_framework_2d::PathSegment;
    let transform = Affine2D(operand.transform);
    let reach = |m: f64, point: &semio_framework_2d::Vec2| {
        let [x, y] = transform.transform_point(*point);
        m.max(x.abs()).max(y.abs())
    };
    operand.segments.iter().fold(0.0, |m, segment| match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Arc { to, .. } => reach(m, to),
        PathSegment::Quad { ctrl, to } => reach(reach(m, ctrl), to),
        PathSegment::Cubic { ctrl1, ctrl2, to } => reach(reach(reach(m, ctrl1), ctrl2), to),
        PathSegment::Close => m,
    })
}

/// 🎯️ Drives one bounded planar boolean over closed operands to completion and drains its physical owners.
fn boolean_operands(operands: Vec<PathBooleanOperand>, operation: &str) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
    use semio_framework_2d::booleans::paths::{PathBooleanInput, PathBooleanJob};
    use semio_framework_2d::booleans::BooleanOperation;
    use semio_framework_2d::{DrawingError, PathSegment};
    use semio_framework_value::{work::RetainedWorkLedger, RetainedCloneGrant};
    const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 22, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 25, maximum_release_bytes: 1 << 26, maximum_depth: 256 };
    let operation = BooleanOperation::parse(operation).map_err(|error| DrawingError::InvalidInput(error.to_string()))?;
    if operands.is_empty() || operands.len() > MAX_OPERANDS {
        return Err(DrawingError::InvalidInput("Boolean needs one to 1024 operands".into()));
    }
    let magnitude = operands.iter().map(magnitude).fold(0.0f64, f64::max);
    let mut job = PathBooleanJob::new(PathBooleanInput { operation, operands, epsilon: 1e-8f64.max(magnitude * f64::EPSILON * 32.0), max_edges: 65536, max_parameters: 262144, max_atomic_edges: 65536, max_segments: 65536, max_work: 100000000 });
    let mut wallet = semio_framework_value::AuthoringWallet::new(STOCK, 1 << 48);
    let outcome = (|| loop {
        let advanced = wallet.run_settled(STOCK, 1 << 24, |effect| {
            let result = job.advance(4096, &mut RetainedWorkLedger::new(STOCK), effect);
            semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() })
        });
        let advanced = advanced.map_err(|error| DrawingError::Operation(error.to_string()))?.ok_or_else(|| DrawingError::Operation("Boolean work was not admitted".into()))?.0;
        let progress = advanced.result.map_err(|error| DrawingError::Operation(error.to_string()))?;
        if progress.done {
            return job.result().map(<[PathSegment]>::to_vec).map_err(|error| DrawingError::Operation(error.to_string()));
        }
        if job.last_turn_work() == 0 {
            return Err(DrawingError::Operation("Boolean made no progress under its ledger".into()));
        }
    })();
    let (mut retired, _) = job.into_retirement();
    fn refused<E>(_: E) -> DrawingError {
        DrawingError::Operation("Boolean retirement refused its physical grant".into())
    }
    let drained = (|| -> Result<(), DrawingError> {
        while !retired.terminal_is_empty() {
            let mut body = 0;
            let mut quoted = None;
            for _ in 0..8 {
                let demand = retired.next_demand(body).map_err(refused)?;
                if demand.copy_bytes <= body {
                    quoted = Some(demand);
                    break;
                }
                body = demand.copy_bytes;
            }
            let Some(demand) = quoted else {
                return Err(DrawingError::Operation("Boolean retirement quote did not settle".into()));
            };
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let step = wallet.run_settled(grant, 1 << 24, |effect| retired.close_step(body, effect)).map_err(refused)?.ok_or_else(|| DrawingError::Operation("Boolean retirement work was not admitted".into()))?.0;
            let work = step.work;
            let step = step.result.map_err(refused)?;
            wallet.post(step.progress()).map_err(refused)?;
            if work == 0 {
                return Err(DrawingError::Operation("Boolean retirement made no progress".into()));
            }
        }
        Ok(())
    })();
    if !retired.terminal_is_empty() {
        std::mem::forget(retired);
    }
    let output = outcome?;
    drained?;
    Ok(output)
}
