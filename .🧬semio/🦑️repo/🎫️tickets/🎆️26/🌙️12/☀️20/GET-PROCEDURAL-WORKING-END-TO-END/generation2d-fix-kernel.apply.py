"""🩹️ Idempotently applies the drawing kernel gap fixes to whatever version of the kernel is on disk, all files or none.

Usage: python3 generation2d-fix-kernel.apply.py <🖍️drawing folder> [--check] [--diff=<patch file>]
"""
import difflib, os, sys

os.chdir(sys.argv[1])
CHECK = "--check" in sys.argv
DIFF = next((argument[7:] for argument in sys.argv if argument.startswith("--diff=")), None)
absent, results = [], {}


def read(path):
    with open(path, encoding="utf8") as file:
        return file.read()


def swap(path, text, done, old, new):
    if done in text:
        return text
    if text.count(old) != 1:
        absent.append((path, old.strip()[:100]))
        return text
    return text.replace(old, new)


def before(path, text, done, anchor, addition):
    return swap(path, text, done, anchor, addition + anchor)


def body(path, text, done, signature, lines):
    start = text.find(signature)
    if start < 0:
        absent.append((path, signature.strip()))
        return text
    open_line = text.index("\n", start) + 1
    end = text.find("\n    }\n", open_line)
    if done in text[open_line:end]:
        return text
    return text[:open_line] + lines + text[open_line:]


def between(path, text, done, first, following, replacement):
    if done in text:
        return text
    start, end = text.find(first), text.find(following)
    if start < 0 or end < start:
        absent.append((path, first.strip()[:100]))
        return text
    return text[:start] + replacement + text[end:]


for needed in ["🚨️refusal/🦀️.rs", "🔀️boolean/🦀️.rs", "🧪️tests/🔬️geometry/🦀️.rs", "🧪️tests/🧫️fixtures/geometry.json"]:
    if not os.path.exists(needed):
        absent.append((needed, "own file is gone"))

path = "🦀️.rs"
text = read(path)
text = before(path, text, "mod refusal;", '#[path = "🌉️json-bridge/🦀️.rs"]', '#[path = "🚨️refusal/🦀️.rs"]\nmod refusal;\npub use refusal::{DrawingLanguage, DrawingRefusal, MAX_DRAWING_COORDINATE};\n\n')
text = before(path, text, "mod boolean;", '#[path = "🌉️json-bridge/🦀️.rs"]', '#[path = "🔀️boolean/🦀️.rs"]\nmod boolean;\npub use boolean::{DrawingBoolean, DrawingBooleanProgress};\n\n')
text = swap(path, text, "mod geometry_tests;", "mod path_segment_json_tests;\n", 'mod path_segment_json_tests;\n#[cfg(test)]\n#[path = "🧪️tests/🔬️geometry/🦀️.rs"]\nmod geometry_tests;\n')
results[path] = text

path = "🧰️kernel-trait-and-engine/🦀️.rs"
text = read(path)
for name, emoji, extra in [("translate", "➡️", ""), ("rotate", "🔄️", " by `angle` radians about the origin"), ("scale", "🔍️", "")]:
    line = f"    /// {emoji} {name.capitalize()}s{extra} after every transform the drawing carries (`step · existing`), so node order is paint order.\n"
    text = before(path, text, line, f"    fn {name}(&mut self", line)
results[path] = text

path = "🗄️store-and-geometry/🦀️.rs"
text = read(path)
text = swap(path, text, "DrawingNode::Text { .. }).then(", "                out.push(SceneNode { transform, node, fill: style.fill,", "                let fill = style.fill.or_else(|| matches!(node, DrawingNode::Text { .. }).then(|| FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }));\n                out.push(SceneNode { transform, node, fill,")
results[path] = text

path = "🧪️tests/🔬️drawing-kernel/🦀️.rs"
text = read(path)
text = swap(path, text, "matrix(2 0 0 3 10 18)", "matrix(2 0 0 3 5 6)", "matrix(2 0 0 3 10 18)")
text = swap(path, text, 'r##"fill="#000000">plain"##', 'r#"fill="black">plain"#', 'r##"fill="#000000">plain"##')
results[path] = text

path = "🧱️kernel-impl/🦀️.rs"
text = read(path)
text = swap(path, text, "use super::boolean::", "use super::affine_path_geometry::transform_segments;", "use super::affine_path_geometry::{include_segments, transform_segments};\nuse super::boolean::{boolean_operands, MAX_OPERANDS};")
for signature, done, lines in [
    ("    fn rect(&mut self", "rectangle(", "        rectangle(x, y, width, height)?;\n"),
    ("    fn ellipse(", "refusal::", '        refusal::numbers(&[("cx", cx), ("cy", cy)])?;\n        refusal::non_negative("rx", rx)?;\n        refusal::non_negative("ry", ry)?;\n'),
    ("    fn circle(", "refusal::", '        refusal::numbers(&[("cx", cx), ("cy", cy)])?;\n        refusal::non_negative("r", r)?;\n'),
    ("    fn line(&mut self", "refusal::", '        refusal::numbers(&[("x1", x1), ("y1", y1), ("x2", x2), ("y2", y2)])?;\n'),
    ("    fn rect_path(", "rectangle(", "        rectangle(x, y, width, height)?;\n"),
    ("    fn set_fill(", "refusal::fill", "        refusal::fill(&fill)?;\n"),
    ("    fn set_stroke(", "refusal::stroke", "        refusal::stroke(&stroke)?;\n"),
]:
    text = body(path, text, done, signature, lines)
for register in ["        self.register(DrawingKind::Polygon,", "        self.register(DrawingKind::Path, DrawingNode::Path { segments: polyline_segments(points) })"]:
    text = before(path, text, "        refusal::points(points)?;\n" + register, register, "        refusal::points(points)?;\n")
text = between(path, text, "refusal::segments(segments)?;", "    fn path(&mut self", "    fn set_fill(", '''    fn path(&mut self, segments: &[semio_framework_2d::PathSegment]) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        if segments.len() < 2 || !matches!(segments[0], semio_framework_2d::PathSegment::Move { .. }) {
            return Err(DrawingRefusal::PathStart.into());
        }
        refusal::segments(segments)?;
        self.register(DrawingKind::Path, DrawingNode::Path { segments: segments.to_vec() })
    }

''')
text = swap(path, text, "refusal::opacity(opacity)?;", '        if !(0.0..=1.0).contains(&opacity) {\n            return Err(semio_framework_2d::DrawingError::InvalidInput("opacity must lie between 0 and 1".into()));\n        }\n', "        refusal::opacity(opacity)?;\n")
text = between(path, text, "let composed = transform.multiply(", "    fn translate(&mut self", "    fn group(&mut self", '''    fn translate(&mut self, handle: &DrawingHandle, dx: f64, dy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("dx", dx), ("dy", dy)])?;
        self.transform(handle, Affine2D::translate(dx, dy))
    }

    fn rotate(&mut self, handle: &DrawingHandle, angle: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::number("angle", angle)?;
        self.transform(handle, Affine2D::rotate(angle))
    }

    fn scale(&mut self, handle: &DrawingHandle, sx: f64, sy: f64) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        refusal::numbers(&[("sx", sx), ("sy", sy)])?;
        if sx == 0.0 || sy == 0.0 {
            return Err(DrawingRefusal::ZeroScale.into());
        }
        self.transform(handle, Affine2D::scale(sx, sy))
    }

    fn transform(&mut self, handle: &DrawingHandle, transform: Affine2D) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        transform.0.into_iter().try_for_each(|value| refusal::number("transform", value))?;
        let composed = transform.multiply(self.entry(handle)?.transform);
        refusal::transform(composed)?;
        self.with_mutated(handle, |entry| entry.transform = composed)
    }

''')
text = swap(path, text, 'refusal::positive("size", size)?;', 'if !x.is_finite() || !y.is_finite() || !size.is_finite() || size <= 0.0 { return Err(semio_framework_2d::DrawingError::InvalidInput("text requires finite coordinates and a positive size".into())); }', 'refusal::numbers(&[("x", x), ("y", y)])?;\n        refusal::positive("size", size)?;')
text = swap(path, text, "DrawingRefusal::TextOutline", 'return Err(semio_framework_2d::DrawingError::InvalidInput("text has no outline to combine or clip with".into()));', "return Err(DrawingRefusal::TextOutline.into());")
text = swap(path, text, "pub fn boolean_job(", "impl DrawingStore {\n    fn bool_operation(", '''impl DrawingStore {
    /// ⏱️ Prepares a cancellable boolean whose slices run without the drawing kernel.
    pub fn boolean_job(&self, handles: &[DrawingHandle], operation: &str) -> Result<DrawingBoolean, semio_framework_2d::DrawingError> {
        DrawingBoolean::new(handles.iter().map(|handle| self.operand(handle)).collect::<Result<Vec<_>, _>>()?, operation)
    }

    /// 🎁️ Stores the result of a finished [`DrawingBoolean`] as a path drawing.
    pub fn finish_boolean(&mut self, boolean: &DrawingBoolean) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.register(DrawingKind::Path, DrawingNode::Path { segments: boolean.segments()?.to_vec() })
    }

    fn bool_operation(''')
if "fn rectangle(x: f64" not in text:
    tail = text.find("/// 📏️ Most operands one boolean job accepts.")
    if tail < 0:
        absent.append((path, "the boolean helpers after the kernel impl moved"))
    else:
        text = text[:tail] + '''/// 📏️ Largest distance between a curve and the polyline a boolean replaces it with, in world units.
const BOOLEAN_TOLERANCE: f64 = 0.01;

/// 🧷️ A nonzero-filled operand whose flattening tolerance follows its placed size, at most [`BOOLEAN_TOLERANCE`].
fn operand(segments: Vec<semio_framework_2d::PathSegment>, transform: Affine2D) -> PathBooleanOperand {
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    include_segments(&mut bounds, &segments, transform);
    let diagonal = if bounds[0] <= bounds[2] { (bounds[2] - bounds[0]).hypot(bounds[3] - bounds[1]) } else { 0.0 };
    PathBooleanOperand { segments, transform: transform.0, tolerance: (diagonal * 5e-4).clamp(1e-6, BOOLEAN_TOLERANCE), fill_rule: semio_framework_2d::booleans::BooleanFillRule::Nonzero }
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
'''
results[path] = text

changed = [path for path, text in results.items() if text != read(path)]
if DIFF:
    with open(DIFF, "w", encoding="utf8") as file:
        for path in changed:
            file.writelines(difflib.unified_diff(read(path).splitlines(True), results[path].splitlines(True), "a/" + path, "b/" + path))
for path, what in absent:
    print(f"ABSENT {path}: {what}")
for path in changed:
    print(f"{'missing fix in' if CHECK or absent else 'applied to'} {path}")
    if not CHECK and not absent:
        with open(path, "w", encoding="utf8") as file:
            file.write(results[path])
if not changed and not absent:
    print("nothing missing")
sys.exit(1 if absent or (CHECK and changed) else 0)
