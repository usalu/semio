//! 🔬️ Placement laws of the drawing kernel against the shared `geometry.json` fixture.

use super::*;
use super::affine_path_geometry::include_segments;
use semio_framework_2d::PathSegment;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/geometry.json")).unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_else(|| value.as_str().unwrap().parse().unwrap())
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(number).collect()
}

fn apply(store: &mut DrawingStore, mut handle: DrawingHandle, ops: &Value) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
    for op in ops.as_array().unwrap() {
        handle = if let Some(v) = op.get("translate") {
            store.translate(&handle, number(&v[0]), number(&v[1]))?
        } else if let Some(v) = op.get("scale") {
            store.scale(&handle, number(&v[0]), number(&v[1]))?
        } else {
            store.rotate(&handle, number(&op["rotate"]))?
        };
    }
    Ok(handle)
}

fn build(store: &mut DrawingStore, shape: &Value) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
    let points = |v: &Value| v.as_array().unwrap().iter().map(|p| [number(&p[0]), number(&p[1])]).collect::<Vec<_>>();
    let mut handle = if let Some(v) = shape.get("rect") {
        let v = numbers(v);
        store.rect(v[0], v[1], v[2], v[3])?
    } else if let Some(v) = shape.get("circle") {
        let v = numbers(v);
        store.circle(v[0], v[1], v[2])?
    } else if let Some(v) = shape.get("ellipse") {
        let v = numbers(v);
        store.ellipse(v[0], v[1], v[2], v[3])?
    } else if let Some(v) = shape.get("line") {
        let v = numbers(v);
        store.line(v[0], v[1], v[2], v[3])?
    } else if let Some(v) = shape.get("polygon") {
        store.polygon(&points(v))?
    } else if let Some(v) = shape.get("polyline") {
        store.polyline_path(&points(v))?
    } else if let Some(v) = shape.get("text") {
        store.text(number(&v[0]), number(&v[1]), v[2].as_str().unwrap(), number(&v[3]), DrawingFontFamily::Anta)?
    } else {
        let children = shape["group"].as_array().unwrap().iter().map(|child| build(store, child)).collect::<Result<Vec<_>, _>>()?;
        store.group(&children)?
    };
    handle = apply(store, handle, &shape["ops"])?;
    if let Some(clip) = shape.get("clip") {
        let clip = build(store, clip)?;
        handle = store.apply_clip(&handle, &clip)?;
    }
    Ok(handle)
}

fn contours(segments: &[PathSegment]) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = Vec::new();
    for segment in segments {
        match segment {
            PathSegment::Move { to } => out.push(vec![*to]),
            PathSegment::Line { to } => out.last_mut().unwrap().push(*to),
            PathSegment::Close => {}
            other => panic!("unexpected curve {other:?}"),
        }
    }
    out
}

fn area(segments: &[PathSegment]) -> f64 {
    contours(segments).iter().map(|c| (0..c.len()).map(|i| c[i][0] * c[(i + 1) % c.len()][1] - c[(i + 1) % c.len()][0] * c[i][1]).sum::<f64>() / 2.0).sum::<f64>().abs()
}

fn extent(segments: &[PathSegment], transform: Affine2D) -> [f64; 4] {
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    include_segments(&mut bounds, segments, transform);
    bounds
}

fn assert_close(actual: &[f64], expected: &[f64], tolerance: f64, name: &str) {
    assert!(actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, e)| (a - e).abs() <= tolerance), "{name}: {actual:?} != {expected:?}");
}

#[test]
fn transforms_apply_in_node_order() {
    for row in fixture()["order"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let rect = numbers(&row["rect"]);
        let steps = row["steps"].as_array().unwrap();
        let mut store = DrawingStore::new();
        let base = store.rect(rect[0], rect[1], rect[2], rect[3]).unwrap();
        let chained = apply(&mut store, base.clone(), &row["steps"]).unwrap();
        let (first, rest) = steps.split_first().unwrap();
        let inner = apply(&mut store, base.clone(), &Value::Array(vec![first.clone()])).unwrap();
        let group = store.group(&[inner]).unwrap();
        let grouped = apply(&mut store, group, &Value::Array(rest.to_vec())).unwrap();
        let mut matrixed = base;
        for step in steps {
            let matrix = if let Some(v) = step.get("translate") {
                Affine2D::translate(number(&v[0]), number(&v[1]))
            } else if let Some(v) = step.get("scale") {
                Affine2D::scale(number(&v[0]), number(&v[1]))
            } else {
                Affine2D::rotate(number(&step["rotate"]))
            };
            matrixed = store.transform(&matrixed, matrix).unwrap();
        }
        for handle in [chained, grouped, matrixed] {
            let scene = store.flatten_scene_sync(&handle).unwrap();
            for (point, painted) in row["points"].as_array().unwrap().iter().zip(row["painted"].as_array().unwrap()) {
                let point = numbers(point);
                assert_close(&scene.nodes[0].transform.transform_point([point[0], point[1]]), &numbers(painted), 1e-6, name);
            }
        }
    }
}

#[test]
fn later_operators_act_on_the_result_of_earlier_ones() {
    for row in fixture()["compose"].as_array().unwrap() {
        let mut store = DrawingStore::new();
        let handle = build(&mut store, &row["shape"]).unwrap();
        let scene = store.flatten_scene_sync(&handle).unwrap();
        let name = row["name"].as_str().unwrap();
        assert_close(&scene.nodes[0].transform.0, &numbers(&row["matrix"]), 1e-9, name);
        let filled = store.set_fill(&handle, FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }).unwrap();
        let svg = store.export_svg_sync(&filled).unwrap();
        let view: Vec<f64> = svg.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap().split(' ').map(|value| value.parse().unwrap()).collect();
        let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
        let usvg::Node::Path(path) = &tree.root().children()[0] else { panic!("{name}: path expected") };
        let drawn = path.abs_bounding_box();
        let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]].map(|p| scene.nodes[0].transform.transform_point(p));
        let edge = |axis: usize, pick: fn(f64, f64) -> f64| corners.iter().map(|c| c[axis]).reduce(pick).unwrap();
        assert_close(&[f64::from(drawn.left()) + view[0], f64::from(drawn.top()) + view[1], f64::from(drawn.right()) + view[0], f64::from(drawn.bottom()) + view[1]], &[edge(0, f64::min), edge(1, f64::min), edge(0, f64::max), edge(1, f64::max)], 1e-4, name);
    }
}

#[test]
fn page_bounds_follow_the_placed_geometry() {
    for row in fixture()["bounds"].as_array().unwrap() {
        let mut store = DrawingStore::new();
        let handle = build(&mut store, &row["shape"]).unwrap();
        let scene = store.flatten_scene_sync(&handle).unwrap();
        assert_close(&[scene.width, scene.height], &numbers(&row["page"]), 0.1, row["name"].as_str().unwrap());
    }
}

#[test]
fn clips_intersect_follow_the_target_and_stay_where_their_operand_is_placed() {
    for row in fixture()["clips"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut store = DrawingStore::new();
        let mut target = build(&mut store, &row["target"]).unwrap();
        for clip in row["clips"].as_array().unwrap() {
            let clip = build(&mut store, clip).unwrap();
            target = store.apply_clip(&target, &clip).unwrap();
        }
        target = apply(&mut store, target, &row["after"]).unwrap();
        let scene = store.flatten_scene_sync(&target).unwrap();
        let expected = row["nodes"].as_array().unwrap();
        assert_eq!(scene.nodes.len(), expected.len(), "{name}");
        for (node, want) in scene.nodes.iter().zip(expected) {
            let clip = node.clip.as_ref().unwrap();
            assert_close(&extent(clip, Affine2D::identity()), &numbers(&want["local"]), 1e-6, name);
            assert_close(&extent(clip, node.transform), &numbers(&want["world"]), 1e-6, name);
            let [a, b, c, d, ..] = node.transform.0;
            let scale = (a * d - b * c).abs();
            assert!((area(clip) * scale - number(&want["area"])).abs() < 1e-6, "{name}: {}", area(clip) * scale);
        }
        let svg = store.export_svg_sync(&target).unwrap();
        assert!(usvg::Tree::from_str(&svg, &usvg::Options::default()).is_ok(), "{name}: {svg}");
        assert_eq!(svg.matches("<clipPath").count(), expected.len(), "{name}");
    }
}

#[test]
fn boolean_results_use_the_placed_operands() {
    for row in fixture()["booleans"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut store = DrawingStore::new();
        let handles: Vec<_> = row["operands"].as_array().unwrap().iter().map(|shape| build(&mut store, shape).unwrap()).collect();
        let mut boolean = store.boolean_job(&handles, row["operation"].as_str().unwrap()).unwrap();
        while !boolean.advance(64).unwrap().done {}
        let result = store.finish_boolean(&boolean).unwrap();
        let scene = store.flatten_scene_sync(&result).unwrap();
        let DrawingNode::Path { segments } = &scene.nodes[0].node else { panic!("{name}: path expected") };
        let expected = number(&row["area"]);
        assert!((area(segments) - expected).abs() <= expected * 0.01, "{name}: {} != {expected}", area(segments));
        let bounds = numbers(&row["bounds"]);
        assert_close(&extent(segments, scene.nodes[0].transform), &bounds, (bounds[3] - bounds[1]) * 0.01, name);
    }
}

#[test]
fn a_cancelled_boolean_yields_no_result() {
    let mut store = DrawingStore::new();
    let a = store.circle(0.0, 0.0, 10.0).unwrap();
    let b = store.circle(5.0, 0.0, 10.0).unwrap();
    let mut boolean = store.boolean_job(&[a, b], "union").unwrap();
    boolean.advance(1).unwrap();
    boolean.cancel();
    assert!(boolean.advance(64).is_err());
    assert!(store.finish_boolean(&boolean).is_err());
}

#[test]
fn invalid_input_is_refused_in_english_and_german() {
    for row in fixture()["refusals"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let mut store = DrawingStore::new();
        let outcome = build(&mut store, &row["shape"]).and_then(|handle| {
            if let Some(width) = row.get("stroke") {
                return store.set_stroke(&handle, StrokeStyle { color: [0.0; 4], width: number(width), cap: LineCap::Butt, join: LineJoin::Miter, dash: Vec::new() });
            }
            if let Some(shape) = row.get("clip") {
                let clip = build(&mut store, shape)?;
                return store.apply_clip(&handle, &clip);
            }
            if let Some(shape) = row.get("union") {
                let other = build(&mut store, shape)?;
                return store.bool_union(&handle, &other);
            }
            Ok(handle)
        });
        let Err(semio_framework_2d::DrawingError::InvalidInput(message)) = outcome else { panic!("{name}: refusal expected, got {outcome:?}") };
        assert_eq!(message, format!("{} / {}", row["en"].as_str().unwrap(), row["de"].as_str().unwrap()), "{name}");
    }
}

#[test]
fn authored_paths_opacity_and_world_transforms_follow_the_same_rules() {
    let mut store = DrawingStore::new();
    let start = PathSegment::Move { to: [0.0, 0.0] };
    let path = store.path(&[start.clone(), PathSegment::Line { to: [10.0, 0.0] }]).unwrap();
    let turned = store.rotate(&path, std::f64::consts::FRAC_PI_2).unwrap();
    let moved = store.transform(&turned, Affine2D::translate(10.0, 0.0)).unwrap();
    let faded = store.set_opacity(&moved, 0.5).unwrap();
    let group = store.group(&[faded]).unwrap();
    let group = store.set_opacity(&group, 0.5).unwrap();
    let scene = store.flatten_scene_sync(&group).unwrap();
    assert_close(&scene.nodes[0].transform.transform_point([1.0, 0.0]), &[10.0, 1.0], 1e-9, "world transform");
    assert_eq!(scene.nodes[0].opacity, 0.25);
    let refused = |outcome: Result<DrawingHandle, semio_framework_2d::DrawingError>, refusal: DrawingRefusal| assert_eq!(outcome, Err(refusal.into()));
    refused(store.path(std::slice::from_ref(&start)), DrawingRefusal::PathStart);
    refused(store.path(&[start, PathSegment::Line { to: [f64::NAN, 0.0] }]), DrawingRefusal::NonFinite("x"));
    refused(store.set_opacity(&path, 1.5), DrawingRefusal::OpacityRange);
    assert!(store.transform(&path, Affine2D::scale(0.0, 0.0)).is_ok());
    assert!(store.rect(0.0, 0.0, 0.0, 10.0).is_ok() && store.line(1.0, 1.0, 1.0, 1.0).is_ok());
}
