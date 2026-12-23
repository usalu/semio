//! 🧱️ Kernel impl of the drawing kernel: the `DrawingKernel` implementation of the drawing store. See [`super`].

use super::*;
use super::affine_path_geometry::{include_segments, transform_segments};
use super::boolean::{boolean_operands, MAX_OPERANDS};
use super::store_and_geometry::intersect_clips;
use semio_framework_2d::booleans::paths::PathBooleanOperand;

// #region 🔖️KernelImpl
impl DrawingKernel for DrawingStore {
    fn rect(&mut self, x: f64, y: f64, width: f64, height: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        rectangle(x, y, width, height)?;
        self.register(DrawingKind::Rect, DrawingNode::Rect { x, y, width, height })
    }

    fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("cx", cx), ("cy", cy)])?;
        refusal::non_negative("rx", rx)?;
        refusal::non_negative("ry", ry)?;
        self.register(DrawingKind::Ellipse, DrawingNode::Ellipse { cx, cy, rx, ry })
    }

    fn circle(&mut self, cx: f64, cy: f64, r: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("cx", cx), ("cy", cy)])?;
        refusal::non_negative("r", r)?;
        self.register(DrawingKind::Circle, DrawingNode::Circle { cx, cy, r })
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)])?;
        self.register(DrawingKind::Line, DrawingNode::Line { x1, y1, x2, y2 })
    }

    fn polygon(&mut self, points: &[semio_framework_2d::Vec2]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if points.len() < 3 {
            return Err(semio_framework_2d::DrawingError::InvalidInput("polygon needs at least 3 points".into()));
        }
        refusal::points(points)?;
        self.register(DrawingKind::Polygon, DrawingNode::Polygon { points: points.to_vec() })
    }

    fn polyline_path(&mut self, points: &[semio_framework_2d::Vec2]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if points.len() < 2 {
            return Err(semio_framework_2d::DrawingError::InvalidInput("polyline needs at least 2 points".into()));
        }
        refusal::points(points)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: polyline_segments(points) })
    }

    fn rect_path(&mut self, x: f64, y: f64, width: f64, height: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        rectangle(x, y, width, height)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: rect_segments(x, y, width, height) })
    }

    fn path(&mut self, segments: &[semio_framework_2d::PathSegment]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if segments.len() < 2 || !matches!(segments[0], semio_framework_2d::PathSegment::Move { .. }) {
            return Err(DrawingRefusal::PathStart.into());
        }
        refusal::segments(segments)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: segments.to_vec() })
    }

    fn set_fill(&mut self, handle: &DrawingHandle, fill: FillStyle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::fill(&fill)?;
        self.with_mutated(handle, |entry| entry.fill = Some(fill))
    }

    fn set_stroke(&mut self, handle: &DrawingHandle, stroke: StrokeStyle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::stroke(&stroke)?;
        self.with_mutated(handle, |entry| entry.stroke = Some(stroke))
    }

    fn set_opacity(&mut self, handle: &DrawingHandle, opacity: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::opacity(opacity)?;
        self.with_mutated(handle, |entry| entry.opacity = opacity)
    }

    fn linear_gradient_fill(&mut self, handle: &DrawingHandle, x1: f64, y1: f64, x2: f64, y2: f64, stops: &[GradientStop]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.set_fill(handle, FillStyle::LinearGradient { x1, y1, x2, y2, stops: stops.to_vec() })
    }

    fn translate(&mut self, handle: &DrawingHandle, dx: f64, dy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("dx", dx), ("dy", dy)])?;
        self.transform(handle, Affine2D::translate(dx, dy))
    }

    fn rotate(&mut self, handle: &DrawingHandle, angle: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::number("angle", angle)?;
        self.transform(handle, Affine2D::rotate(angle))
    }

    fn scale(&mut self, handle: &DrawingHandle, sx: f64, sy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("sx", sx), ("sy", sy)])?;
        self.transform(handle, Affine2D::scale(sx, sy))
    }

    fn transform(&mut self, handle: &DrawingHandle, transform: Affine2D) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        transform.0.into_iter().try_for_each(|value| refusal::number("transform", value))?;
        let composed = transform.multiply(self.entry(handle)?.transform);
        refusal::transform(composed)?;
        self.with_mutated(handle, |entry| entry.transform = composed)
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
        refusal::numbers(&[("x", x), ("y", y)])?;
        refusal::positive("size", size)?;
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
    /// ⏱️ Prepares a cancellable boolean whose slices run without the drawing kernel.
    pub fn boolean_job(&self, handles: &[DrawingHandle], operation: &str) -> Result<DrawingBoolean, semio_framework_2d::DrawingError> {
        DrawingBoolean::new(handles.iter().map(|handle| self.operand(handle)).collect::<Result<Vec<_>, _>>()?, operation)
    }

    /// 🕳️ Sets which points of the outlines are inside, for painting, clipping and booleans.
    pub fn set_fill_rule(&mut self, handle: &DrawingHandle, rule: FillRule) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.with_mutated(handle, |entry| entry.fill_rule = Some(rule))
    }

    /// 📐️ Sets how long a miter join may grow in stroke widths before it is bevelled; `None` is the SVG default of 4.
    pub fn set_miter_limit(&mut self, handle: &DrawingHandle, limit: Option<f64>) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        limit.into_iter().try_for_each(|limit| refusal::positive("miterLimit", limit))?;
        self.with_mutated(handle, |entry| entry.miter_limit = limit)
    }

    /// 🧽️ The nonzero outlines of the area that segments paint under a fill rule.
    pub fn nonzero_outlines(&self, segments: &[semio_framework_2d::PathSegment], rule: FillRule) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
        boolean_operands(vec![ruled(operand(segments.to_vec(), Affine2D::identity()), Some(rule))], "union")
    }

    /// 🎁️ Stores the result of a finished [`DrawingBoolean`] as a path drawing.
    pub fn finish_boolean(&mut self, boolean: &DrawingBoolean) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Path, DrawingNode::Path { segments: boolean.segments()?.to_vec() })
    }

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
                    return Err(DrawingRefusal::TextOutline.into());
                }
                let shape = ruled(operand(DrawingStore::node_to_segments(&leaf.node), leaf.transform), leaf.fill_rule);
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
        let shape = self.operand(handle)?;
        let shape = match shape.fill_rule {
            semio_framework_2d::booleans::BooleanFillRule::Evenodd => operand(boolean_operands(vec![shape], "union")?, Affine2D::identity()),
            _ => shape,
        };
        Ok(transform_segments(&shape.segments, Affine2D(shape.transform)))
    }
}
// #endregion 🔖️KernelImpl

/// 📏️ Largest distance between a curve and the polyline a boolean replaces it with, in world units.
const BOOLEAN_TOLERANCE: f64 = 0.01;

/// 🧷️ A nonzero-filled operand whose flattening tolerance follows its placed size, at most [`BOOLEAN_TOLERANCE`].
fn operand(segments: Vec<semio_framework_2d::PathSegment>, transform: Affine2D) -> PathBooleanOperand {
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    include_segments(&mut bounds, &segments, transform);
    let diagonal = if bounds[0] <= bounds[2] { (bounds[2] - bounds[0]).hypot(bounds[3] - bounds[1]) } else { 0.0 };
    PathBooleanOperand { segments, transform: transform.0, tolerance: (diagonal * 5e-4).clamp(1e-6, BOOLEAN_TOLERANCE), fill_rule: semio_framework_2d::booleans::BooleanFillRule::Nonzero }
}

/// 🕳️ An operand under the fill rule of its drawing.
fn ruled(operand: PathBooleanOperand, rule: Option<FillRule>) -> PathBooleanOperand {
    use semio_framework_2d::booleans::BooleanFillRule;
    match rule {
        Some(FillRule::Evenodd) => PathBooleanOperand { fill_rule: BooleanFillRule::Evenodd, ..operand },
        _ => operand,
    }
}

/// 🤝️ The overlap of two paths of one local space, flattened finely enough for a placement stretching by `stretch`.
pub(super) fn intersect_paths(a: Vec<semio_framework_2d::PathSegment>, b: Vec<semio_framework_2d::PathSegment>, stretch: f64) -> Result<Vec<semio_framework_2d::PathSegment>, semio_framework_2d::DrawingError> {
    let operands = [a, b].map(|segments| {
        let operand = operand(segments, Affine2D::identity());
        PathBooleanOperand { tolerance: operand.tolerance.min(BOOLEAN_TOLERANCE / stretch).clamp(1e-6, 16.0), ..operand }
    });
    boolean_operands(operands.into(), "intersection")
}

/// ▭️ Refuses a rectangle with a negative or non-finite extent.
fn rectangle(x: f64, y: f64, width: f64, height: f64) -> Result<(), DrawingRefusal> {
    refusal::numbers(&[("x", x), ("y", y)])?;
    refusal::non_negative("width", width)?;
    refusal::non_negative("height", height)
}
