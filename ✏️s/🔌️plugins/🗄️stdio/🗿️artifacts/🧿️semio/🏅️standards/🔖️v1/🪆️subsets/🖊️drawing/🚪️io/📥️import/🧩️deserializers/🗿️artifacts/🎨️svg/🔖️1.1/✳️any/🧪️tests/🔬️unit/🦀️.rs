use super::*;
use semio_s_artifact_stdio_svg::schema::snapshot::{CommonAttrs, PresentationAttrs, SvgDocument, SvgElement, TransformOp, ViewBox};
use serde_json::{json, Value};

const CASES: &str = include_str!("../../🧫️fixtures/🔣️.json");
const WORDING: &str = include_str!("../../🧫️fixtures/📣️.json");

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn sample_svg() -> SvgSnapshot {
    let svg_el = SvgElement::Svg {
        common: CommonAttrs::default(),
        view_box: Some(ViewBox { min_x: 0.0, min_y: 0.0, width: 100.0, height: 50.0 }),
        width: None,
        height: None,
        xmlns: Some("http://www.w3.org/2000/svg".into()),
        children: vec![
            SvgElement::Circle { common: CommonAttrs { presentation: PresentationAttrs { fill: Some("#ff0000".into()), ..Default::default() }, ..Default::default() }, cx: 10.0, cy: 10.0, r: 5.0 },
            SvgElement::Group {
                common: CommonAttrs { transform: Some(vec![TransformOp::Translate { x: 3.0, y: Some(4.0) }]), ..Default::default() },
                children: vec![SvgElement::Path { common: CommonAttrs::default(), d: vec![PathCommand::MoveTo { x: 0.0, y: 0.0, relative: false }, PathCommand::LineTo { x: 5.0, y: 0.0, relative: true }, PathCommand::ClosePath] }],
            },
            SvgElement::Text { common: CommonAttrs::default(), x: Some(1.0), y: Some(2.0), children: vec![SvgElement::TextNode("hi".into())] },
        ],
    };
    SvgSnapshot { doc: SvgDocument { root: Some(semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::bind_svg_node(semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::svg_element_to_xml_node(&svg_el)).expect("typed SVG node")), ..SvgDocument::default() }, ..SvgSnapshot::default() }
}

#[semio_framework_async_macros::async_test]
async fn maps_canvas_shapes_group_transform_and_text() {
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioDrawingFromSvg::deserialize(&sample_svg())).expect("deserialize");
    assert_eq!(drawing.canvas.width, 100.0);
    assert_eq!(drawing.canvas.height, 50.0);
    assert_eq!(drawing.layers.len(), 1);
    let children = match &drawing.layers[0].root {
        DrawNode::Group { children, .. } => children,
        other => panic!("expected root Group, got {other:?}"),
    };
    assert_eq!(children.len(), 3);
    match &children[0] {
        DrawNode::Path { segments, style } => {
            assert!(matches!(segments[0], PathSegment::MoveTo { .. }));
            let style_name = style.as_ref().expect("circle should have an interned style");
            let s = drawing.styles.iter().find(|s| &s.name == style_name).unwrap();
            assert_eq!(s.fill, Some(SemioRgba { r: 1.0, g: 0.0, b: 0.0, a: 1.0 }));
        }
        other => panic!("expected circle→Path, got {other:?}"),
    }
    match &children[1] {
        DrawNode::Group { transform, children } => {
            assert!((transform.translation.x - 3.0).abs() < 1e-9);
            assert!((transform.translation.y - 4.0).abs() < 1e-9);
            match &children[0] {
                DrawNode::Path { segments, .. } => {
                    assert_eq!(segments.len(), 3);
                    assert!(matches!(segments[1], PathSegment::LineTo { to } if (to.x - 5.0).abs() < 1e-9));
                }
                other => panic!("expected Path, got {other:?}"),
            }
        }
        other => panic!("expected translated Group, got {other:?}"),
    }
    match &children[2] {
        DrawNode::Text { value, at, .. } => {
            assert_eq!(value, "hi");
            assert_eq!(*at, SemioPoint2 { x: 1.0, y: 2.0 });
        }
        other => panic!("expected Text, got {other:?}"),
    }
}

fn cases() -> Vec<Value> {
    serde_json::from_str::<Value>(CASES).expect("case fixture")["cases"].as_array().expect("cases").clone()
}

fn hex(color: SemioRgba, opacity: f64) -> String {
    let byte = |value: f64| (value * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}{:02x}", byte(color.r.into()), byte(color.g.into()), byte(color.b.into()), byte(f64::from(color.a) * opacity))
}

fn box_value(b: Bounds) -> Value {
    json!([b[0], b[1], b[2], b[3]])
}

/// 🪟️ A clip that contains its whole leaf changes nothing and is left out of both projections.
fn clipped(leaf: &mut Value, clip: Option<Bounds>, own: Bounds) {
    if let Some(clip) = clip.filter(|c| !(c[0] <= own[0] + 0.1 && c[1] <= own[1] + 0.1 && c[2] >= own[2] - 0.1 && c[3] >= own[3] - 0.1)) {
        leaf["clip"] = box_value(clip);
    }
}

fn ends(m: Matrix, a: SemioPoint2, b: SemioPoint2) -> (Value, Value) {
    let (a, b) = (geometry::apply(m, a), geometry::apply(m, b));
    (json!([a.x, a.y]), json!([b.x, b.y]))
}

fn leaves(drawing: &SemioDrawingSnapshot, node: &DrawNode, m: Matrix, out: &mut Vec<Value>) {
    match node {
        DrawNode::Group { transform, children } => children.iter().for_each(|child| leaves(drawing, child, geometry::multiply(m, geometry::matrix_of(transform)), out)),
        DrawNode::Path { segments, style } => {
            let own = geometry::bounds(&geometry::transform(segments, m)).expect("painted outline");
            let style = style.as_ref().map(|name| drawing.styles.iter().find(|style| &style.name == name).expect("named style"));
            let mut leaf = json!({"box": box_value(own), "fill": "#000000ff", "stroke": null});
            if let Some(style) = style {
                let opacity = f64::from(style.opacity.unwrap_or(1.0));
                leaf["fill"] = json!(style.fill.map(|fill| hex(fill, opacity)));
                if let Some(stroke) = style.stroke {
                    leaf["stroke"] = json!(hex(stroke, opacity));
                    leaf["width"] = json!(style.stroke_width.unwrap_or(1.0) * geometry::mean_scale(m));
                }
                if let Some(paint) = &style.paint {
                    if paint.fill_rule == Some(DrawFillRule::Evenodd) {
                        leaf["rule"] = json!("evenodd");
                    }
                    if !paint.dash.is_empty() {
                        leaf["dash"] = json!(paint.dash);
                    }
                    if let Some(g) = &paint.gradient {
                        let end = match g.kind {
                            DrawGradientKind::Linear => g.end,
                            DrawGradientKind::Radial => SemioPoint2 { x: g.start.x + g.radius, y: g.start.y },
                        };
                        let (from, to) = ends(geometry::multiply(m, g.transform.map_or(IDENTITY, matrix)), g.start, end);
                        let kind = match g.kind {
                            DrawGradientKind::Linear => "linear",
                            DrawGradientKind::Radial => "radial",
                        };
                        leaf["fill"] = json!({"gradient": kind, "from": from, "to": to, "stops": g.stops.iter().map(|stop| json!([stop.offset, hex(stop.color, opacity)])).collect::<Vec<_>>()});
                    }
                    clipped(&mut leaf, geometry::bounds(&geometry::transform(&paint.clip, m)), own);
                }
            }
            out.push(leaf);
        }
        DrawNode::Text { .. } | DrawNode::Image { .. } => panic!("cases hold shapes only"),
    }
}

/// 🔭️ The same projection as [`leaves`], read by the usvg parser.
mod outside {
    use super::{box_value, clipped, ends, json, Value};
    use super::super::{geometry, Bounds, Matrix, SemioPoint2};
    use resvg::usvg::{Color, FillRule, Group, Node, Paint, Stop, Transform, Tree};

    fn matrix(t: Transform) -> Matrix {
        [t.sx, t.ky, t.kx, t.sy, t.tx, t.ty].map(f64::from)
    }

    fn hex(color: Color, opacity: f64) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", color.red, color.green, color.blue, (opacity * 255.0).round() as u8)
    }

    fn outline(group: &Group, m: Matrix) -> Option<Bounds> {
        group.children().iter().fold(None, |found, node| match node {
            Node::Group(inner) => geometry::unite(found, outline(inner, m)),
            Node::Path(path) => {
                let (b, m) = (path.data().bounds(), geometry::multiply(m, matrix(path.abs_transform())));
                let a = geometry::apply(m, SemioPoint2 { x: b.left().into(), y: b.top().into() });
                let c = geometry::apply(m, SemioPoint2 { x: b.right().into(), y: b.bottom().into() });
                geometry::unite(found, Some([a.x.min(c.x), a.y.min(c.y), a.x.max(c.x), a.y.max(c.y)]))
            }
            _ => found,
        })
    }

    fn stops(stops: &[Stop], opacity: f64) -> Value {
        json!(stops.iter().map(|stop| json!([stop.offset().get(), hex(stop.color(), opacity * f64::from(stop.opacity().get()))])).collect::<Vec<_>>())
    }

    fn paint(paint: &Paint, opacity: f64, m: Matrix) -> Value {
        let point = |x: f32, y: f32| SemioPoint2 { x: x.into(), y: y.into() };
        match paint {
            Paint::Color(color) => json!(hex(*color, opacity)),
            Paint::LinearGradient(g) => {
                let (from, to) = ends(geometry::multiply(m, matrix(g.transform())), point(g.x1(), g.y1()), point(g.x2(), g.y2()));
                json!({"gradient": "linear", "from": from, "to": to, "stops": stops(g.stops(), opacity)})
            }
            Paint::RadialGradient(g) => {
                let (from, to) = ends(geometry::multiply(m, matrix(g.transform())), point(g.cx(), g.cy()), point(g.cx() + g.r().get(), g.cy()));
                json!({"gradient": "radial", "from": from, "to": to, "stops": stops(g.stops(), opacity)})
            }
            Paint::Pattern(_) => json!("pattern"),
        }
    }

    fn walk(group: &Group, opacity: f64, clip: Option<Bounds>, out: &mut Vec<Value>) {
        for node in group.children() {
            match node {
                Node::Group(inner) => {
                    let limit = inner.clip_path().and_then(|path| outline(path.root(), geometry::multiply(matrix(inner.abs_transform()), matrix(path.transform()))));
                    walk(inner, opacity * f64::from(inner.opacity().get()), limit.or(clip), out);
                }
                Node::Path(path) => {
                    let m = matrix(path.abs_transform());
                    let b = path.abs_bounding_box();
                    let own = [b.left(), b.top(), b.right(), b.bottom()].map(f64::from);
                    let mut leaf = json!({"box": box_value(own), "fill": null, "stroke": null});
                    if let Some(fill) = path.fill() {
                        leaf["fill"] = paint(fill.paint(), opacity * f64::from(fill.opacity().get()), m);
                        if fill.rule() == FillRule::EvenOdd {
                            leaf["rule"] = json!("evenodd");
                        }
                    }
                    if let Some(stroke) = path.stroke() {
                        leaf["stroke"] = paint(stroke.paint(), opacity * f64::from(stroke.opacity().get()), m);
                        leaf["width"] = json!(f64::from(stroke.width().get()) * geometry::mean_scale(m));
                    }
                    clipped(&mut leaf, clip, own);
                    out.push(leaf);
                }
                Node::Image(_) | Node::Text(_) => panic!("cases hold shapes only"),
            }
        }
    }

    pub fn read(svg: &str) -> Vec<Value> {
        let tree = Tree::from_str(svg, &resvg::usvg::Options::default()).expect("usvg parses the case");
        let mut out = Vec::new();
        walk(tree.root(), 1.0, None, &mut out);
        out
    }
}

/// ⚖️ Numbers agree within 0.1, colour channels within one step.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 0.1,
        (Value::String(a), Value::String(b)) if a.len() == 9 && b.len() == 9 && a.starts_with('#') => (0..4).all(|i| {
            let channel = |text: &str| i16::from_str_radix(&text[1 + 2 * i..3 + 2 * i], 16).unwrap();
            (channel(a) - channel(b)).abs() <= 1
        }),
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(key, value)| b.get(key).is_some_and(|other| same(value, other))),
        (a, b) => a == b,
    }
}

fn assert_leaves(found: Vec<Value>, case: &Value) {
    let (found, expected) = (Value::Array(found), &case["leaves"]);
    assert!(same(&found, expected), "{}:\n found {found}\n expected {expected}", case["name"]);
}

#[test]
fn every_case_imports_as_the_fixture_states() {
    for case in cases() {
        let imported = drawing_from_svg_text(case["svg"].as_str().unwrap()).expect("import");
        let mut found = Vec::new();
        leaves(&imported.value, &imported.value.layers[0].root, IDENTITY, &mut found);
        assert_leaves(found, &case);
        let mut codes: Vec<&str> = imported.notices.iter().map(|notice| notice.code.0.as_str()).collect();
        let mut expected: Vec<&str> = case["notices"].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        codes.sort_unstable();
        expected.sort_unstable();
        assert_eq!(codes, expected, "{}", case["name"]);
    }
}

#[test]
fn an_outside_svg_parser_reads_the_same_shapes() {
    for case in cases().iter().filter(|case| case["oracle"] == true) {
        assert_leaves(outside::read(case["svg"].as_str().unwrap()), case);
    }
}

/// 🎨️ `rebeccapurple` is CSS 4, which the outside parser need not know.
#[test]
fn every_named_colour_is_the_one_the_outside_parser_reads() {
    for row in style::NAMED_COLOURS.split(' ').filter(|row| !row.starts_with("rebeccapurple:")) {
        let name = row.split(':').next().unwrap();
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><rect width="10" height="10" fill="{name}"/></svg>"#);
        let imported = drawing_from_svg_text(&svg).expect("import");
        let mut found = Vec::new();
        leaves(&imported.value, &imported.value.layers[0].root, IDENTITY, &mut found);
        assert!(same(&Value::Array(found), &Value::Array(outside::read(&svg))), "{name}");
    }
    assert_eq!(colour("rebeccapurple"), colour("#663399"));
}

#[test]
fn colour_forms_parse() {
    for (text, expected) in [("#f00", "#ff0000ff"), ("#ff000080", "#ff000080"), ("rgb(0, 255, 0)", "#00ff00ff"), ("rgb(0 0 100% / 50%)", "#0000ff80"), ("rgba(255,0,0,0.5)", "#ff000080"), ("hsl(240, 100%, 50%)", "#0000ffff"), ("transparent", "#00000000"), ("ReD", "#ff0000ff")] {
        assert_eq!(colour(text).map(|color| hex(color, 1.0)).as_deref(), Some(expected), "{text}");
    }
    assert_eq!(colour("nonsense"), None);
}

#[test]
fn every_notice_is_worded_as_the_language_agnostic_fixture_states() {
    let wording: Value = serde_json::from_str(WORDING).expect("wording fixture");
    assert_eq!(wording.as_object().unwrap().len(), SvgLossCode::ALL.len());
    for code in SvgLossCode::ALL {
        let (en, de) = code.sentences();
        assert_eq!(wording[code.key()], json!({"en": en, "de": de}), "{}", code.key());
    }
}

#[test]
fn only_text_without_a_drawing_is_refused() {
    assert!(drawing_from_svg_text("<html/>").is_err());
    assert!(drawing_from_svg_text("").is_err());
    assert!(drawing_from_svg_text("\u{feff}<svg xmlns='http://www.w3.org/2000/svg'/>").is_ok());
}

#[semio_framework_async_macros::async_test]
async fn the_composer_route_reports_the_same_notices() {
    let noticed = SemioDrawingFromSvg::deserialize_noticed(&sample_svg()).await.expect("deserialize");
    assert!(noticed.notices.is_empty());
}
