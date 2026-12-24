//! 🖊️ Flow draw module: 2D vector-graphics operators backed by [`flow_extension_sdk::DrawingStore`].

use flow_extension_sdk::{FlowControl, FlowControlKind};
use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, FieldSpec, Operator, OperatorImpl, OperatorInfo, Registry, Schema, Value};
use semio_framework_value::ValueType;

#[path = "📐️geometry/🦀️.rs"]
mod geometry;
#[path = "🧰️values/🦀️.rs"]
mod values;
#[path = "⏳️staged/🦀️.rs"]
mod staged;
#[path = "☝️direct/🦀️.rs"]
mod direct;
#[path = "🔷️shapes/🦀️.rs"]
mod shapes;
#[path = "🛤️paths/🦀️.rs"]
mod paths;
#[path = "🎨️style/🦀️.rs"]
mod style;
#[path = "🔀️arrange/🦀️.rs"]
mod arrange;
#[path = "🔤️label/🦀️.rs"]
mod label;
#[path = "🔍️inspect/🦀️.rs"]
mod inspect;
#[path = "📥️import/🦀️.rs"]
mod import;

use arrange::*;
use import::*;
use inspect::*;
use label::*;
use paths::*;
use shapes::*;
use style::*;

// #region 🔖️Channels
fn channel(name: &str) -> ChannelSpec {
    let (code, abbreviation, full_name) = match name {
        "x" => ("X", "X", "PositionX"),
        "y" => ("Y", "Y", "PositionY"),
        "width" => ("W", "Wid", "Width"),
        "height" => ("H", "Hgt", "Height"),
        "cx" => ("CX", "CX", "CenterX"),
        "cy" => ("CY", "CY", "CenterY"),
        "rx" => ("RX", "RX", "RadiusX"),
        "ry" => ("RY", "RY", "RadiusY"),
        "r" => ("R", "Rad", "Radius"),
        "x1" => ("X1", "X1", "StartX"),
        "y1" => ("Y1", "Y1", "StartY"),
        "x2" => ("X2", "X2", "EndX"),
        "y2" => ("Y2", "Y2", "EndY"),
        "c1x" => ("AX", "C1X", "FirstControlX"),
        "c1y" => ("AY", "C1Y", "FirstControlY"),
        "c2x" => ("BX", "C2X", "SecondControlX"),
        "c2y" => ("BY", "C2Y", "SecondControlY"),
        "points" => ("PS", "Pts", "Points"),
        "data" => ("DA", "Data", "PathData"),
        "closed" => ("CL", "Clsd", "Closed"),
        "drawing" => ("D", "Drw", "Drawing"),
        "drawings" => ("DS", "Drws", "Drawings"),
        "a" => ("A", "A", "FirstDrawing"),
        "b" => ("B", "B", "SecondDrawing"),
        "target" => ("T", "Tgt", "Target"),
        "clip" => ("C", "Clip", "ClipShape"),
        "distance" => ("DI", "Dist", "Distance"),
        "tolerance" => ("TL", "Tol", "Tolerance"),
        "t" => ("T", "T", "Parameter"),
        "count" => ("N", "Cnt", "Count"),
        "start" => ("S0", "Strt", "StartAngle"),
        "sweep" => ("SW", "Swp", "SweepAngle"),
        "outer" => ("RO", "Out", "OuterRadius"),
        "inner" => ("RI", "Inn", "InnerRadius"),
        "radius" => ("CR", "Rnd", "CornerRadius"),
        "sides" => ("SD", "Sds", "Sides"),
        "columns" => ("CN", "Cols", "Columns"),
        "rows" => ("RN", "Rows", "Rows"),
        "head" => ("HD", "Head", "HeadLength"),
        "offset" => ("OF", "Off", "LineOffset"),
        "size" => ("SZ", "Size", "Size"),
        "text" => ("TX", "Text", "Text"),
        "label" => ("LB", "Lbl", "Label"),
        "decimals" => ("DC", "Dec", "Decimals"),
        "family" => ("FF", "Font", "FontFamily"),
        "align" => ("AL", "Algn", "Alignment"),
        "angle" => ("AN", "Ang", "Angle"),
        "color" => ("CO", "Col", "Color"),
        "colorR" => ("Re", "Red", "Red"),
        "colorG" => ("Gr", "Grn", "Green"),
        "colorB" => ("Bl", "Blu", "Blue"),
        "colorA" => ("Al", "Alph", "Alpha"),
        "startColor" => ("C1", "Col1", "StartColor"),
        "endColor" => ("C2", "Col2", "EndColor"),
        "startR" => ("R1", "Red1", "StartRed"),
        "startG" => ("G1", "Grn1", "StartGreen"),
        "startB" => ("B1", "Blu1", "StartBlue"),
        "startA" => ("A1", "Alp1", "StartAlpha"),
        "endR" => ("R2", "Red2", "EndRed"),
        "endG" => ("G2", "Grn2", "EndGreen"),
        "endB" => ("B2", "Blu2", "EndBlue"),
        "endA" => ("A2", "Alp2", "EndAlpha"),
        "cap" => ("CP", "Cap", "LineCap"),
        "join" => ("JN", "Join", "LineJoin"),
        "dash" => ("DH", "Dash", "DashPattern"),
        "opacity" => ("OP", "Opac", "Opacity"),
        "miterLimit" => ("ML", "Mitr", "MiterLimit"),
        "rule" => ("FR", "Rule", "FillRule"),
        "dx" => ("DX", "DX", "DeltaX"),
        "dy" => ("DY", "DY", "DeltaY"),
        "sx" => ("SX", "SX", "ScaleX"),
        "sy" => ("SY", "SY", "ScaleY"),
        "ax" => ("KX", "SkwX", "SkewX"),
        "ay" => ("KY", "SkwY", "SkewY"),
        "xx" => ("XX", "XX", "MatrixXX"),
        "yx" => ("YX", "YX", "MatrixYX"),
        "xy" => ("XY", "XY", "MatrixXY"),
        "yy" => ("YY", "YY", "MatrixYY"),
        "horizontal" => ("HZ", "Horz", "Horizontal"),
        "vertical" => ("VT", "Vert", "Vertical"),
        "axis" => ("AX", "Axis", "Axis"),
        "proportional" => ("PR", "Prop", "Proportional"),
        "turn" => ("TU", "Turn", "TurnCopies"),
        "layers" => ("LY", "Lyrs", "LayerNumbers"),
        "name" => ("NM", "Name", "GroupName"),
        "point" => ("PT", "Pnt", "Point"),
        "direction" => ("AN", "Ang", "TangentAngle"),
        "tangent" => ("TG", "Tan", "Tangent"),
        "length" => ("L", "Len", "Length"),
        "tangents" => ("TS", "Tans", "Tangents"),
        "spacing" => ("SP", "Spc", "Spacing"),
        "center" => ("C", "Ctr", "Center"),
        "area" => ("A", "Area", "Area"),
        "perimeter" => ("U", "Perm", "Perimeter"),
        "inside" => ("IN", "In", "Inside"),
        "shapes" => ("SH", "Shps", "ShapeCount"),
        "contours" => ("CT", "Ctrs", "ContourCount"),
        "svg" => ("SV", "SVG", "SvgText"),
        "pdf" => ("PF", "PDF", "PdfBase64"),
        "lines" => ("LN", "Lns", "LineCount"),
        "scene" => ("SC", "Scn", "SceneText"),
        other => unreachable!("undeclared draw channel {other}"),
    };
    ChannelSpec::named(code, abbreviation, name, full_name)
}

fn atom(schema: &str, value: Atom) -> Value {
    Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(value)))
}

fn number(name: &str, default: f64) -> ChannelSpec {
    channel(name).with_value_types(&["number"]).with_default(atom("number", Atom::Decimal(default)))
}

fn word(name: &str, default: &str) -> ChannelSpec {
    channel(name).with_value_types(&["text"]).with_default(atom("text", Atom::String(default.into())))
}

fn flag(name: &str, default: bool) -> ChannelSpec {
    channel(name).with_value_types(&["boolean"]).with_default(atom("boolean", Atom::Boolean(default)))
}

fn typed(name: &str, types: &[&str]) -> ChannelSpec {
    channel(name).with_value_types(types)
}

fn drawing(name: &str) -> ChannelSpec {
    typed(name, &["draw.drawing"])
}

fn color_value(name: &str) -> ChannelSpec {
    typed(name, &["color"])
}

fn items(name: &str, types: &[&str]) -> ChannelSpec {
    typed(name, &["list"]).with_item_types(types).with_cardinality(Cardinality::ZeroOrMore)
}

fn corners(default: &[[f64; 2]]) -> ChannelSpec {
    let list = default.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, point)| list.insert(index.to_string(), values::coordinates("point", *point)));
    items("points", &["point", "vector"]).with_default(Value::Dictionary(list))
}

fn rgba(prefix: &str, default: [f64; 4]) -> [ChannelSpec; 4] {
    let mut parts = default.into_iter();
    ["R", "G", "B", "A"].map(|part| number(&format!("{prefix}{part}"), parts.next().unwrap_or(1.0)))
}
// #endregion 🔖️Channels

fn drawing_schema() -> Schema {
    Schema {
        id: "draw.drawing".into(),
        module: "draw".into(),
        name: "Drawing".into(),
        icon: "emoji:🖊️".into(),
        summary: "Opaque 2D drawing handle".into(),
        fields: ["handle", "kind", "projection", "name"].into_iter().map(|field| FieldSpec::new(field, ValueType::Text)).collect(),
    }
}

/// 🧾️ One row of the operator table: identity, palette path, channels and implementation.
struct Row {
    id: &'static str,
    name: &'static str,
    abbreviation: &'static str,
    icon: &'static str,
    group: &'static str,
    summary: &'static str,
    inputs: Vec<ChannelSpec>,
    outputs: Vec<ChannelSpec>,
    operator: Box<dyn Operator>,
}

fn row(operator: impl Operator + 'static, [id, name, abbreviation, icon, group, summary]: [&'static str; 6], inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>) -> Row {
    Row { id, name, abbreviation, icon, group, summary, inputs, outputs, operator: Box::new(operator) }
}

fn made(full_name: &str) -> Vec<ChannelSpec> {
    vec![ChannelSpec::named("D", "Drw", "draw.drawing", full_name).with_value_types(&["draw.drawing"])]
}

fn result(name: &str, types: &[&str]) -> ChannelSpec {
    typed(name, types)
}

fn list_result(name: &str, item: &str) -> ChannelSpec {
    items(name, &[item])
}

/// 🧵️ Channel groups as one list. The groups are moved: a dropped copy of a default value is a fault.
fn joined<const N: usize>(groups: [Vec<ChannelSpec>; N]) -> Vec<ChannelSpec> {
    groups.into_iter().flatten().collect()
}

/// 🖼️ The scene a fresh import node paints.
const DEFAULT_SCENE: &str = r#"{"drawing":1,"nodes":[{"path":"M 0 0 L 10 0 L 10 10 Z","fill":{"color":[0,0,0,1]}}]}"#;

/// 📇️ Every draw operator.
fn table() -> Vec<Row> {
    vec![
        row(ShapeRect, ["draw.shape.rect", "Rect", "Rct", "emoji:🪟️", "Shapes", "Axis-aligned rectangle"], vec![number("x", 0.0), number("y", 0.0), number("width", 10.0), number("height", 10.0)], made("Rectangle")),
        row(ShapeEllipse, ["draw.shape.ellipse", "Ellipse", "Ell", "emoji:🥚️", "Shapes", "Ellipse around a center"], vec![number("cx", 0.0), number("cy", 0.0), number("rx", 10.0), number("ry", 5.0)], made("Ellipse")),
        row(ShapeCircle, ["draw.shape.circle", "Circle", "Cir", "emoji:⚪️", "Shapes", "Circle around a center"], vec![number("cx", 0.0), number("cy", 0.0), number("r", 5.0)], made("Circle")),
        row(ShapeLine, ["draw.shape.line", "Line", "Lin", "emoji:🪡️", "Shapes", "Line between two points"], vec![number("x1", 0.0), number("y1", 0.0), number("x2", 10.0), number("y2", 10.0)], made("Line")),
        row(ShapePolygon, ["draw.shape.polygon", "Polygon", "Pol", "emoji:🔶️", "Shapes", "Closed polygon through points"], vec![corners(&[[0.0, 0.0], [10.0, 0.0], [5.0, 8.0]])], made("Polygon")),
        row(ShapeStar, ["draw.shape.star", "Star", "Star", "emoji:⭐️", "Shapes", "Star with a chosen number of tips"], vec![number("cx", 0.0), number("cy", 0.0), number("outer", 10.0), number("inner", 4.0), number("count", 5.0)], made("Star")),
        row(ShapeRoundedRect, ["draw.shape.roundedRect", "Rounded Rect", "RRct", "emoji:🔳️", "Shapes", "Rectangle with rounded corners"], vec![number("x", 0.0), number("y", 0.0), number("width", 10.0), number("height", 10.0), number("radius", 2.0)], made("RoundedRectangle")),
        row(ShapeSector, ["draw.shape.sector", "Sector", "Sect", "emoji:🍕️", "Shapes", "Pie slice of a circle"], vec![number("cx", 0.0), number("cy", 0.0), number("r", 10.0), number("start", 0.0), number("sweep", 90.0)], made("Sector")),
        row(ShapeRing, ["draw.shape.ring", "Ring", "Ring", "emoji:🍩️", "Shapes", "Ring between two circles"], vec![number("cx", 0.0), number("cy", 0.0), number("outer", 10.0), number("inner", 6.0)], made("Ring")),
        row(ShapeRegularPolygon, ["draw.shape.regularPolygon", "Regular Polygon", "NGon", "emoji:🛑️", "Shapes", "Polygon with equal sides"], vec![number("cx", 0.0), number("cy", 0.0), number("r", 10.0), number("sides", 6.0)], made("RegularPolygon")),
        row(ShapeGrid, ["draw.shape.grid", "Grid", "Grid", "emoji:🌐️", "Shapes", "Lines dividing a box into columns and rows"], vec![number("x", 0.0), number("y", 0.0), number("width", 10.0), number("height", 10.0), number("columns", 4.0), number("rows", 4.0)], made("Grid")),
        row(ShapeArrow, ["draw.shape.arrow", "Arrow", "Arw", "emoji:➡️", "Shapes", "Arrow from a start to a tip"], vec![number("x1", 0.0), number("y1", 0.0), number("x2", 20.0), number("y2", 0.0), number("head", 4.0)], made("Arrow")),
        row(ShapeDimension, ["draw.shape.dimension", "Dimension", "Dim", "emoji:📏️", "Shapes", "Dimension line with arrows and the measured value"], vec![number("x1", 0.0), number("y1", 0.0), number("x2", 100.0), number("y2", 0.0), number("offset", 15.0), number("size", 8.0), word("label", ""), number("decimals", 2.0), word("family", "Anta")], made("Dimension")),
        row(PathPolyline, ["draw.path.polyline", "Polyline", "Pln", "emoji:📈️", "Paths", "Open path through points"], vec![corners(&[[0.0, 0.0], [5.0, 8.0], [10.0, 0.0]])], made("PolylinePath")),
        row(PathRect, ["draw.path.rect", "Rect Path", "Rph", "emoji:🟦️", "Paths", "Rectangle as a path"], vec![number("x", 0.0), number("y", 0.0), number("width", 10.0), number("height", 10.0)], made("RectPath")),
        row(PathArc, ["draw.path.arc", "Arc", "Arc", "emoji:🌙️", "Paths", "Circular arc from a start angle"], vec![number("cx", 0.0), number("cy", 0.0), number("r", 10.0), number("start", 0.0), number("sweep", 90.0)], made("ArcPath")),
        row(PathQuadratic, ["draw.path.quadratic", "Quadratic Curve", "Quad", "emoji:☂️", "Paths", "Curve with one control point"], vec![number("x1", 0.0), number("y1", 0.0), number("cx", 5.0), number("cy", 10.0), number("x2", 10.0), number("y2", 0.0)], made("QuadraticPath")),
        row(PathCubic, ["draw.path.cubic", "Cubic Curve", "Cub", "emoji:🪢️", "Paths", "Curve with two control points"], vec![number("x1", 0.0), number("y1", 0.0), number("c1x", 0.0), number("c1y", 10.0), number("c2x", 10.0), number("c2y", 10.0), number("x2", 10.0), number("y2", 0.0)], made("CubicPath")),
        row(PathSpline, ["draw.path.spline", "Spline", "Spl", "emoji:〰️", "Paths", "Smooth curve through every point"], vec![corners(&[[0.0, 0.0], [5.0, 8.0], [10.0, 0.0], [15.0, 8.0]]), flag("closed", false)], made("SplinePath")),
        row(PathSvg, ["draw.path.svg", "SVG Path", "SvgP", "emoji:📜️", "Paths", "Path from SVG path data"], vec![word("data", "M 0 0 C 0 10 10 10 10 0 Z")], made("SvgPath")),
        row(PathMove, ["draw.path.move", "Start Path", "Move", "emoji:🚩️", "Paths", "Starts a new contour at a point, alone or after a path"], vec![drawing("drawing").with_cardinality(Cardinality::ZeroOrOne), number("x", 0.0), number("y", 0.0)], made("StartedPath")),
        row(PathLineTo, ["draw.path.lineTo", "Line To", "LnTo", "emoji:🧷️", "Paths", "Adds a straight segment to the end of a path"], vec![drawing("drawing"), number("x", 10.0), number("y", 0.0)], made("LinePath")),
        row(PathCurveTo, ["draw.path.curveTo", "Curve To", "CvTo", "emoji:🌀️", "Paths", "Adds a cubic curve to the end of a path"], vec![drawing("drawing"), number("c1x", 0.0), number("c1y", 10.0), number("c2x", 10.0), number("c2y", 10.0), number("x", 10.0), number("y", 0.0)], made("CurvePath")),
        row(PathArcTo, ["draw.path.arcTo", "Arc To", "ArTo", "emoji:🌓️", "Paths", "Adds a circular arc that turns by an angle, degrees counter-clockwise"], vec![drawing("drawing"), number("x", 10.0), number("y", 0.0), number("sweep", 90.0)], made("ArcToPath")),
        row(PathClose, ["draw.path.close", "Close Path", "Clos", "emoji:🔒️", "Paths", "Closes every open contour"], vec![drawing("drawing")], made("ClosedPath")),
        row(PathReverse, ["draw.path.reverse", "Reverse Path", "Rev", "emoji:🙃️", "Paths", "Reverses the direction of a path"], vec![drawing("drawing")], made("ReversedPath")),
        row(PathOffset, ["draw.path.offset", "Offset Path", "Ofs", "emoji:🪄️", "Paths", "Parallel outline; positive grows a closed shape"], vec![drawing("drawing"), number("distance", 2.0)], made("OffsetPath")),
        row(PathSimplify, ["draw.path.simplify", "Simplify Path", "Simp", "emoji:🪶️", "Paths", "Removes points that barely change the outline"], vec![drawing("drawing"), number("tolerance", 0.5)], made("SimplifiedPath")),
        row(PathAt, ["draw.path.at", "Point At", "At", "emoji:📍️", "Paths", "Point, tangent and length at a fraction of a path"], vec![drawing("drawing"), number("t", 0.5)], vec![result("point", &["point"]), result("tangent", &["vector"]), result("direction", &["number"]), result("length", &["number"])]),
        row(PathDivide, ["draw.path.divide", "Divide Path", "Div", "emoji:➗️", "Paths", "Points that divide a path into equal parts"], vec![drawing("drawing"), number("count", 4.0)], vec![list_result("points", "point"), list_result("tangents", "vector"), result("spacing", &["number"])]),
        row(StyleFill, ["draw.style.fill", "Fill", "Fil", "emoji:🪣️", "Style", "Solid fill"], joined([vec![drawing("drawing"), color_value("color")], rgba("color", [1.0, 1.0, 1.0, 1.0]).into()]), made("FilledDrawing")),
        row(StyleStroke, ["draw.style.stroke", "Stroke", "Str", "emoji:🖌️", "Style", "Outline with width, dash, cap and join"], joined([vec![drawing("drawing"), number("width", 1.0), color_value("color")], rgba("color", [0.0, 0.0, 0.0, 1.0]).into(), vec![word("cap", "butt"), word("join", "miter"), items("dash", &["number"]), number("miterLimit", 4.0)]]), made("StrokedDrawing")),
        row(StyleOpacity, ["draw.style.opacity", "Opacity", "Opa", "emoji:🫥️", "Style", "Makes a drawing see-through"], vec![drawing("drawing"), number("opacity", 0.5)], made("FadedDrawing")),
        row(StyleFillRule, ["draw.style.fillRule", "Fill Rule", "FRul", "emoji:🕳️", "Style", "Chooses whether crossed or nested outlines leave holes"], vec![drawing("drawing"), word("rule", "evenodd")], made("RuledDrawing")),
        row(GradientLinear, ["draw.gradient.linear", "Linear Gradient", "Lgr", "emoji:🌈️", "Gradient", "Fill blending along a line"], joined([vec![drawing("drawing"), number("x1", 0.0), number("y1", 0.0), number("x2", 10.0), number("y2", 0.0), color_value("startColor"), color_value("endColor")], rgba("start", [1.0, 0.0, 0.0, 1.0]).into(), rgba("end", [0.0, 0.0, 1.0, 1.0]).into()]), made("GradientDrawing")),
        row(GradientRadial, ["draw.gradient.radial", "Radial Gradient", "Rgr", "emoji:🎯️", "Gradient", "Fill blending outwards from a center"], joined([vec![drawing("drawing"), number("cx", 0.0), number("cy", 0.0), number("r", 10.0), color_value("startColor"), color_value("endColor")], rgba("start", [1.0, 0.0, 0.0, 1.0]).into(), rgba("end", [0.0, 0.0, 1.0, 1.0]).into()]), made("RadialDrawing")),
        row(XformTranslate, ["draw.xform.translate", "Translate", "Trn", "emoji:🚚️", "Transform", "Moves a drawing"], vec![drawing("drawing"), number("dx", 0.0), number("dy", 0.0)], made("TranslatedDrawing")),
        row(XformRotate, ["draw.xform.rotate", "Rotate", "Rot", "emoji:🔄️", "Transform", "Rotates a drawing around a pivot, degrees counter-clockwise"], vec![drawing("drawing"), number("angle", 0.0), number("cx", 0.0), number("cy", 0.0)], made("RotatedDrawing")),
        row(XformScale, ["draw.xform.scale", "Scale", "Scl", "emoji:↕️", "Transform", "Scales a drawing from a pivot"], vec![drawing("drawing"), number("sx", 1.0), number("sy", 1.0), number("cx", 0.0), number("cy", 0.0)], made("ScaledDrawing")),
        row(XformSkew, ["draw.xform.skew", "Skew", "Skw", "emoji:⛷️", "Transform", "Slants a drawing by two angles"], vec![drawing("drawing"), number("ax", 0.0), number("ay", 0.0)], made("SkewedDrawing")),
        row(XformMirror, ["draw.xform.mirror", "Mirror", "Mir", "emoji:🪞️", "Transform", "Mirrors at a line through a point"], vec![drawing("drawing"), number("x", 0.0), number("y", 0.0), number("angle", 90.0)], made("MirroredDrawing")),
        row(XformMatrix, ["draw.xform.matrix", "Matrix", "Mat", "emoji:🧮️", "Transform", "Applies an affine matrix"], vec![drawing("drawing"), number("xx", 1.0), number("yx", 0.0), number("xy", 0.0), number("yy", 1.0), number("dx", 0.0), number("dy", 0.0)], made("MatrixDrawing")),
        row(XformFit, ["draw.xform.fit", "Fit Into Box", "Fit", "emoji:🖼️", "Transform", "Moves and scales a drawing into a box"], vec![drawing("drawing"), number("x", 0.0), number("y", 0.0), number("width", 10.0), number("height", 10.0), flag("proportional", true)], made("FittedDrawing")),
        row(ArrangeAlign, ["draw.arrange.align", "Align", "Aln", "emoji:📌️", "Arrange", "Aligns drawings to their common box"], vec![items("drawings", &["draw.drawing"]), word("horizontal", "left"), word("vertical", "none")], made("AlignedGroup")),
        row(ArrangeDistribute, ["draw.arrange.distribute", "Distribute", "Dist", "emoji:🧱️", "Arrange", "Spaces drawings with equal gaps"], vec![items("drawings", &["draw.drawing"]), word("axis", "x")], made("DistributedGroup")),
        row(ArrayLinear, ["draw.array.linear", "Linear Array", "LArr", "emoji:🚃️", "Arrange", "Copies in a row with a constant step"], vec![drawing("drawing"), number("count", 3.0), number("dx", 20.0), number("dy", 0.0)], made("LinearArray")),
        row(ArrayPolar, ["draw.array.polar", "Polar Array", "PArr", "emoji:🎡️", "Arrange", "Copies around a center"], vec![drawing("drawing"), number("count", 6.0), number("cx", 0.0), number("cy", 0.0), number("sweep", 360.0), flag("turn", true)], made("PolarArray")),
        row(ArrayGrid, ["draw.array.grid", "Grid Array", "GArr", "emoji:🔢️", "Arrange", "Copies in columns and rows"], vec![drawing("drawing"), number("columns", 3.0), number("rows", 2.0), number("dx", 20.0), number("dy", 20.0)], made("GridArray")),
        row(GroupMerge, ["draw.group.merge", "Merge", "Mrg", "emoji:🗂️", "Group", "Merge drawings into a group"], vec![drawing("a"), drawing("b")], made("MergedGroup")),
        row(GroupNamed, ["draw.group.named", "Named Group", "NGrp", "emoji:🏷️", "Group", "Groups drawings under a name"], vec![items("drawings", &["draw.drawing"]), word("name", "Group")], made("NamedGroup")),
        row(GroupLayers, ["draw.group.layers", "Layer Order", "Layr", "emoji:📚️", "Group", "Paints drawings in the order of layer numbers"], vec![items("drawings", &["draw.drawing"]), items("layers", &["number"])], made("LayeredGroup")),
        row(BoolUnion, ["draw.bool.union", "Union", "Uni", "emoji:🤝️", "Boolean", "Area covered by either drawing"], vec![drawing("a"), drawing("b")], made("UnionDrawing")),
        row(BoolDifference, ["draw.bool.difference", "Difference", "Dif", "emoji:➖️", "Boolean", "First drawing without the second"], vec![drawing("a"), drawing("b")], made("DifferenceDrawing")),
        row(BoolIntersection, ["draw.bool.intersection", "Intersection", "Int", "emoji:🔘️", "Boolean", "Area covered by both drawings"], vec![drawing("a"), drawing("b")], made("IntersectionDrawing")),
        row(BoolXor, ["draw.bool.xor", "Exclusive Or", "Xor", "emoji:☯️", "Boolean", "Area covered by exactly one drawing"], vec![drawing("a"), drawing("b")], made("XorDrawing")),
        row(BoolUnionAll, ["draw.bool.unionAll", "Union All", "UniA", "emoji:🫂️", "Boolean", "Area covered by any of the drawings"], vec![items("drawings", &["draw.drawing"])], made("UnitedDrawing")),
        row(BoolDifferenceAll, ["draw.bool.differenceAll", "Difference All", "DifA", "emoji:🧀️", "Boolean", "First drawing without all the others"], vec![items("drawings", &["draw.drawing"])], made("SubtractedDrawing")),
        row(BoolIntersectionAll, ["draw.bool.intersectionAll", "Intersection All", "IntA", "emoji:🎱️", "Boolean", "Area covered by every drawing"], vec![items("drawings", &["draw.drawing"])], made("CommonDrawing")),
        row(ClipApply, ["draw.clip.apply", "Clip", "Clp", "emoji:✂️", "Clip", "Shows only what lies inside the clip shape"], vec![drawing("target"), drawing("clip")], made("ClippedDrawing")),
        row(DrawText, ["draw.text", "Text", "Txt", "emoji:🔤️", "Text", "Text label, also on several lines"], vec![number("x", 0.0), number("y", 0.0), word("text", "Text"), number("size", 16.0), word("family", "Anta"), word("align", "left"), number("angle", 0.0)], made("TextDrawing")),
        row(TextSize, ["draw.text.size", "Text Size", "TSiz", "emoji:📐️", "Text", "Measured width and height of a text"], vec![word("text", "Text"), number("size", 16.0)], vec![result("width", &["number"]), result("height", &["number"]), result("lines", &["number"])]),
        row(InspectBounds, ["draw.inspect.bounds", "Bounding Box", "BBox", "emoji:📦️", "Inspect", "Smallest box around a drawing"], vec![drawing("drawing")], vec![result("x", &["number"]), result("y", &["number"]), result("width", &["number"]), result("height", &["number"]), result("center", &["point"])]),
        row(InspectArea, ["draw.inspect.area", "Area", "Area", "emoji:🗺️", "Inspect", "Area enclosed by the shapes"], vec![drawing("drawing")], vec![result("area", &["number"])]),
        row(InspectPerimeter, ["draw.inspect.perimeter", "Perimeter", "Peri", "emoji:➰️", "Inspect", "Length of all outlines"], vec![drawing("drawing")], vec![result("perimeter", &["number"])]),
        row(InspectContains, ["draw.inspect.contains", "Contains Point", "Has", "emoji:🧿️", "Inspect", "Whether a point lies in a drawing"], vec![drawing("drawing"), typed("point", &["point", "vector"]).with_default(values::coordinates("point", [0.0, 0.0]))], vec![result("inside", &["boolean"])]),
        row(InspectPoints, ["draw.inspect.points", "Path Points", "Pts", "emoji:🟣️", "Inspect", "Corner and end points of the outlines"], vec![drawing("drawing")], vec![list_result("points", "point"), result("count", &["number"])]),
        row(InspectCount, ["draw.inspect.count", "Shape Count", "Num", "emoji:🧾️", "Inspect", "Number of shapes and contours"], vec![drawing("drawing")], vec![result("shapes", &["number"]), result("contours", &["number"])]),
        row(InspectName, ["draw.inspect.name", "Group Name", "GNam", "emoji:🪪️", "Inspect", "Name of a named group"], vec![drawing("drawing")], vec![result("name", &["text"])]),
        row(ImportScene, ["draw.io.scene", "Imported Drawing", "Impt", "emoji:📥️", "Import", "Drawing read from an imported file"], vec![word("scene", DEFAULT_SCENE)], made("ImportedDrawing")),
        row(ExportSvg, ["draw.export.svg", "Export SVG", "Svg", "emoji:📄️", "Export", "Drawing as SVG text"], vec![drawing("drawing")], vec![result("svg", &["text"])]),
        row(ExportPdf, ["draw.export.pdf", "Export PDF", "Pdf", "emoji:📕️", "Export", "Drawing as a PDF file in base64"], vec![drawing("drawing")], vec![result("pdf", &["text"])]),
    ]
}

/// 📦️ Registers all draw operators.
pub fn register(registry: &mut Registry) {
    registry.register_schema(drawing_schema());
    for row in table() {
        let mut produces: Vec<String> = row.outputs.iter().flat_map(|output| output.value_types.clone()).collect();
        produces.dedup();
        let info = OperatorInfo { id: row.id.into(), extension: "draw".into(), name: row.name.into(), abbreviation: row.abbreviation.into(), icon: row.icon.into(), summary: row.summary.into(), inputs: row.inputs, outputs: row.outputs, group: vec![row.group.into()], ..Default::default() };
        let produces: Vec<&str> = produces.iter().map(String::as_str).collect();
        registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator: row.operator }], &produces);
    }
    registry.finalize();
}

// #region 🔖️Manifest
/// 🔠️ The authored font families a text may use.
const FAMILIES: [&str; 4] = ["Anta", "Kelly Slab", "Share Tech Mono", "Noto Emoji"];

/// 🕹️ The word inputs of the operators that accept a fixed set of choices.
const CHOICES: [(&str, &str, &[&str]); 9] = [
    ("draw.style.fillRule", "rule", &["nonzero", "evenodd"]),
    ("draw.style.stroke", "cap", &["butt", "round", "square"]),
    ("draw.style.stroke", "join", &["miter", "round", "bevel"]),
    ("draw.arrange.align", "horizontal", &["none", "left", "center", "right"]),
    ("draw.arrange.align", "vertical", &["none", "top", "middle", "bottom"]),
    ("draw.arrange.distribute", "axis", &["x", "y"]),
    ("draw.text", "align", &["left", "center", "right"]),
    ("draw.text", "family", &FAMILIES),
    ("draw.shape.dimension", "family", &FAMILIES),
];

/// 🎛️ One choice control for each word input with a fixed set of values.
fn controls() -> Vec<FlowControl> {
    CHOICES.iter().map(|(operator, channel, choices)| FlowControl { operator: (*operator).into(), channel: (*channel).into(), kind: FlowControlKind::Choice, min: None, max: None, step: None, choices: choices.iter().map(|choice| (*choice).into()).collect(), accept: Vec::new() }).collect()
}

/// 📦️ Flow extension manifest JSON contributed to host catalogues.
pub fn extension_manifest_json() -> String {
    flow_extension_sdk::extension_manifest(flow_extension_sdk::FlowExtensionDefinition {
        id: "draw",
        name: "Draw",
        version: env!("CARGO_PKG_VERSION"),
        registry: &neural_engine::ColdOwner::new(module_registry()),
        translations_json: include_str!("🌐️translations/🔣️.json"),
        members: flow_extension_sdk::FlowExtensionMembers { controls: controls(), displays: displays(), ..Default::default() },
    })
    .expect("the extension's own translations file reads")
}

/// 🖼️ What a node output of this extension shows: exported SVG text as a picture.
fn displays() -> Vec<flow_extension_sdk::FlowDisplay> {
    use flow_extension_sdk::{FlowDisplay, FlowDisplayKind};
    vec![FlowDisplay { kind: FlowDisplayKind::Image, operator: Some("draw.export.svg".into()), channel: Some("svg".into()), value_type: None }]
}

/// 🌊️ Builds an in-process operator registry for this extension.
pub fn module_registry() -> Registry {
    let mut registry = Registry::new();
    register(&mut registry);
    registry
}
// #endregion 🔖️Manifest

// #region 🔖️Tests
/// 🚦️ The drawing kernel is one process-wide store: tests that create handles share the lock, tests that purge handles own it.
#[cfg(test)]
static KERNEL_TEST_LOCK: std::sync::RwLock<()> = std::sync::RwLock::new(());

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🎟️claims/🦀️.rs"]
mod claim_tests;
// #endregion 🔖️Tests

// #region 🔖️ExtensionGuest
pub mod extension_guest {
    use super::module_registry;
    use semio_framework::{Fault, FaultCode, FaultOrigin};
    use semio_plugin::{ExecutionMode, ExtensionBundle};

    // 🚫️async: E1 pure — `extension_exports!` calls `bundle` outside an async context (macro requires
    // a plain sync fn). `.mode`/`.contributes_topic`/`.handler` are still `async fn` in
    // `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs` (out of this packet's
    // path_scope); bridged via `semio_os_kernel::io::resolve_ready` — see this packet's lease-request.
    // See R9.
    pub fn bundle() -> ExtensionBundle {
        let manifest_json = super::extension_manifest_json();
        let topic = flow_extension_sdk::flow_extension_topic(&manifest_json);
        let bundle = ExtensionBundle::new("flow-extension-draw", semio_plugin::LocalizedLabel::native("Draw", "Zeichnen"), env!("CARGO_PKG_VERSION")).extends("flow").depends_on("flow", semio_framework::tree_pin!());
        let bundle = bundle.mode(ExecutionMode::Linked);
        let bundle = bundle.contributes_topic(topic.topic, topic.payload);
        bundle.resource_owner(semio_s_plugin_flow_draw_text::TextExtensionResources::new(module_registry())).owned_handler("evaluate").owned_handler("evaluateCancel").owned_handler("readText").owned_handler("readTextCancel").handler("readScene", read_scene)
    }

    /// 📨️ Answers one page of a drawing this component owns; a turn whose grant cannot carry the answer waits.
    pub(super) fn read_scene(request: &[u8], cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin::ExtensionInvokeStep, Fault> {
        use semio_framework_value::{DslValue, RetainedCloneProgress};
        let pending = semio_plugin::ExtensionInvokeStep { payload: None, retained_progress: Default::default(), refusal: None };
        if cx.should_yield() {
            return Ok(pending);
        }
        let fault = |message: String| Fault::new(FaultOrigin::Plugin, FaultCode::new("draw.scene-read"), message);
        let text = std::str::from_utf8(request).map_err(|error| fault(error.to_string()))?;
        let value = semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| fault(error.to_string()))?;
        let handle = value.get("drawScene").and_then(DslValue::as_str).ok_or_else(|| fault("drawing scene read names no drawing".into()))?;
        let from = value.get("from").and_then(DslValue::as_u64).and_then(|from| usize::try_from(from).ok()).unwrap_or(0);
        let page = flow_extension_sdk::drawing_scene_page(handle, from).map_err(fault)?;
        let number = |number: usize| semio_framework_value::ToValue::to_value(&(number as u64));
        let bytes = semio_plugin::plugin_app_close_prelude::store::pack_rt::encode_wire_value(&DslValue::object([
            ("handle".to_string(), DslValue::String(page.handle)),
            ("from".to_string(), number(page.from)),
            ("total".to_string(), number(page.total)),
            ("omitted".to_string(), number(page.omitted)),
            ("page".to_string(), DslValue::String(page.page)),
        ]));
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes.len(), retained_capacity_bytes: bytes.capacity(), ..Default::default() };
        if !progress.fits(cx.retained_grant()) {
            return Ok(pending);
        }
        cx.consume_fuel(1);
        cx.consume_retained(progress).map_err(|error| fault(error.to_string()))?;
        Ok(semio_plugin::ExtensionInvokeStep { payload: Some(bytes), retained_progress: progress, refusal: None })
    }

    #[cfg(test)]
    include!("🧪️tests/🔬️extension-guest-standalone/🦀️.rs");

}
// #endregion 🔖️ExtensionGuest
