use super::*;
use std::collections::HashMap;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/scene-style.json")).unwrap()
}

fn number(step: &serde_json::Value, key: &str) -> f64 {
    step[key].as_f64().unwrap()
}

fn typed<T: serde::de::DeserializeOwned>(value: &serde_json::Value) -> T {
    serde_json::from_value(value.clone()).unwrap()
}

fn run(case: &serde_json::Value) -> (DrawingStore, DrawingHandle) {
    let mut store = DrawingStore::new();
    let mut ids: HashMap<String, DrawingHandle> = HashMap::new();
    for step in case["steps"].as_array().unwrap() {
        let of = |ids: &HashMap<String, DrawingHandle>| ids[step["of"].as_str().unwrap()].clone();
        let many = |ids: &HashMap<String, DrawingHandle>| step["of"].as_array().unwrap().iter().map(|id| ids[id.as_str().unwrap()].clone()).collect::<Vec<_>>();
        let handle = match step["op"].as_str().unwrap() {
            "rect" => store.rect(number(step, "x"), number(step, "y"), number(step, "width"), number(step, "height")),
            "circle" => store.circle(number(step, "cx"), number(step, "cy"), number(step, "r")),
            "line" => store.line(number(step, "x1"), number(step, "y1"), number(step, "x2"), number(step, "y2")),
            "path" => {
                let segments: Vec<semio_framework_2d::PathSegment> = typed::<Vec<PathSegmentJson>>(&step["segments"]).into_iter().map(Into::into).collect();
                store.path(&segments)
            }
            "text" => store.text(number(step, "x"), number(step, "y"), step["content"].as_str().unwrap(), number(step, "size"), DrawingFontFamily::parse(step["family"].as_str().unwrap()).unwrap()),
            "setFill" => store.set_fill(&of(&ids), typed(&step["fill"])),
            "setStroke" => store.set_stroke(&of(&ids), typed(&step["stroke"])),
            "setOpacity" => store.set_opacity(&of(&ids), number(step, "opacity")),
            "transform" => store.transform(&of(&ids), Affine2D(typed(&step["matrix"]))),
            "group" => store.group(&many(&ids)),
            "applyClip" => store.apply_clip(&of(&ids), &ids[step["clip"].as_str().unwrap()]),
            "boolean" => store.bool_op_many(step["operation"].as_str().unwrap(), &many(&ids)),
            "retain" => {
                let live = many(&ids).iter().map(|handle| handle.as_str().to_string()).collect();
                store.retain_sync(&live);
                continue;
            }
            other => panic!("unknown step {other}"),
        }
        .unwrap_or_else(|error| panic!("{}: {step}: {error}", case["name"]));
        ids.insert(step["id"].as_str().unwrap().to_string(), handle);
    }
    let root = ids[case["root"].as_str().unwrap()].clone();
    (store, root)
}

fn named(name: &str) -> (DrawingStore, DrawingHandle) {
    run(fixture()["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap())
}

#[test]
fn fixture_scenes_flatten_to_the_expected_node_counts() {
    let mut failures = Vec::new();
    for case in fixture()["cases"].as_array().unwrap() {
        let (store, root) = run(case);
        match store.flatten_scene_sync(&root) {
            Ok(scene) if scene.nodes.len() as u64 == case["nodes"].as_u64().unwrap() => {}
            other => failures.push(format!("{}: {:?}", case["name"], other.map(|scene| scene.nodes.len()))),
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn fixture_scenes_export_the_golden_svg_and_pdf() {
    let mut failures = Vec::new();
    for case in fixture()["cases"].as_array().unwrap() {
        let (store, root) = run(case);
        let svg = store.export_svg_sync(&root).unwrap();
        let pdf = String::from_utf8(store.export_pdf_sync(&root).unwrap()).unwrap();
        assert!(usvg::Tree::from_str(&svg, &usvg::Options::default()).is_ok(), "{svg}");
        if svg != case["svg"].as_str().unwrap() || pdf != case["pdf"].as_str().unwrap() {
            println!("GOLDEN {}", serde_json::json!({ "name": case["name"], "svg": svg, "pdf": pdf }));
            failures.push(case["name"].clone());
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn styled_shape_export_carries_transform_opacity_and_stroke_style() {
    let (store, root) = named("fill-stroke-opacity-and-transform");
    let svg = store.export_svg_sync(&root).unwrap();
    for part in [r#"transform="matrix(1 0 0 1 100 50)""#, r#"opacity="0.5""#, r#"stroke-linecap="butt""#, r#"stroke-linejoin="miter""#] {
        assert!(svg.contains(part), "{part} missing in {svg}");
    }
    let pdf = String::from_utf8(store.export_pdf_sync(&root).unwrap()).unwrap();
    for part in ["1 0 0 1 100 50 cm", "1 0 0 rg", "0 0 1 RG", "2 w", "/ca 0.5", "B\n", "1 0 0 -1 0 512 cm"] {
        assert!(pdf.contains(part), "{part} missing in {pdf}");
    }
}

#[test]
fn gradient_ids_are_unique_and_use_drawing_space_units() {
    let mut store = DrawingStore::new();
    let stops = [GradientStop { offset: 0.0, color: [0.0, 0.0, 0.0, 1.0] }, GradientStop { offset: 1.0, color: [1.0, 1.0, 1.0, 1.0] }];
    let a = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    let a = store.linear_gradient_fill(&a, 0.0, 0.0, 5.0, 0.0, &stops).unwrap();
    let b = store.rect(10.0, 0.0, 5.0, 5.0).unwrap();
    let b = store.linear_gradient_fill(&b, 10.0, 0.0, 15.0, 0.0, &stops).unwrap();
    let group = store.group(&[a, b]).unwrap();
    let svg = store.export_svg_sync(&group).unwrap();
    assert_eq!(svg.matches(r#"gradientUnits="userSpaceOnUse""#).count(), 2, "{svg}");
    let ids: HashSet<&str> = svg.split(r#"<linearGradient id=""#).skip(1).filter_map(|part| part.split('"').next()).collect();
    assert_eq!(ids.len(), 2, "{svg}");
}

#[test]
fn group_style_reaches_children_without_their_own() {
    let (store, root) = named("group-style-inheritance");
    let nodes = store.flatten_scene_sync(&root).unwrap().nodes;
    assert_eq!(nodes[0].fill, Some(FillStyle::Solid { color: [1.0, 0.0, 0.0, 1.0] }));
    assert_eq!(nodes[1].fill, Some(FillStyle::Solid { color: [0.0, 0.0, 1.0, 1.0] }));
    assert_eq!((nodes[0].opacity, nodes[1].opacity), (0.5, 0.25));
}

#[test]
fn clip_is_kept_in_node_space_and_honours_the_clip_transform() {
    let (store, root) = named("group-clip-follows-transform");
    let node = store.flatten_scene_sync(&root).unwrap().nodes.remove(0);
    let points: Vec<_> = node.clip.unwrap().iter().filter_map(|segment| match segment {
        semio_framework_2d::PathSegment::Cubic { to, .. } => Some(node.transform.transform_point(*to)),
        _ => None,
    }).collect();
    assert_eq!(points, vec![[260.0, 50.0], [250.0, 60.0], [240.0, 50.0], [250.0, 40.0]]);
}

#[test]
fn retain_keeps_everything_reachable_from_a_live_group() {
    let (store, root) = named("retained-group-keeps-descendants");
    assert_eq!(store.flatten_scene_sync(&root).unwrap().nodes.len(), 1);
    assert_eq!(store.registry_len(), 3);
}

#[test]
fn boolean_of_text_is_refused() {
    let mut store = DrawingStore::new();
    let text = store.text(0.0, 0.0, "x", 10.0, DrawingFontFamily::Anta).unwrap();
    let rect = store.rect(0.0, 0.0, 5.0, 5.0).unwrap();
    assert!(matches!(store.bool_union(&text, &rect), Err(semio_framework_2d::DrawingError::InvalidInput(_))));
    assert!(matches!(store.apply_clip(&rect, &text), Err(semio_framework_2d::DrawingError::InvalidInput(_))));
}

#[test]
fn scene_bounds_cover_transformed_lines_paths_and_polygons() {
    let mut store = DrawingStore::new();
    let line = store.line(0.0, 0.0, 700.0, 0.0).unwrap();
    let polygon = store.polygon(&[[0.0, 0.0], [0.0, 900.0], [1.0, 0.0]]).unwrap();
    let path = store.rect_path(0.0, 0.0, 10.0, 10.0).unwrap();
    let path = store.translate(&path, 1000.0, 0.0).unwrap();
    let group = store.group(&[line, polygon, path]).unwrap();
    let scene = store.flatten_scene_sync(&group).unwrap();
    assert_eq!((scene.width, scene.height), (1010.0, 900.0));
    let (store, root) = named("negative-coordinates");
    let svg = store.export_svg_sync(&root).unwrap();
    assert!(svg.contains(r#"viewBox="-30 -30 542 542""#), "{svg}");
}

#[test]
fn path_requires_a_leading_move_and_finite_values() {
    use semio_framework_2d::PathSegment;
    let mut store = DrawingStore::new();
    let invalid = |result: Result<DrawingHandle, semio_framework_2d::DrawingError>| matches!(result, Err(semio_framework_2d::DrawingError::InvalidInput(_)));
    assert!(invalid(store.path(&[PathSegment::Line { to: [1.0, 1.0] }, PathSegment::Close])));
    assert!(invalid(store.path(&[PathSegment::Move { to: [1.0, 1.0] }])));
    assert!(invalid(store.path(&[PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [f64::NAN, 1.0] }])));
    let handle = store.path(&[PathSegment::Move { to: [0.0, 0.0] }, PathSegment::Line { to: [1.0, 1.0] }]).unwrap();
    assert_eq!(store.kind(&handle).unwrap(), DrawingKind::Path);
}

#[test]
fn opacity_and_world_transform_validate_and_compose() {
    let mut store = DrawingStore::new();
    let rect = store.rect(0.0, 0.0, 1.0, 1.0).unwrap();
    assert!(store.set_opacity(&rect, 1.5).is_err());
    assert!(store.set_opacity(&rect, f64::NAN).is_err());
    assert!(store.transform(&rect, Affine2D([f64::INFINITY, 0.0, 0.0, 1.0, 0.0, 0.0])).is_err());
    let scaled = store.scale(&rect, 2.0, 2.0).unwrap();
    let moved = store.transform(&scaled, Affine2D::translate(10.0, 0.0)).unwrap();
    let node = store.flatten_scene_sync(&moved).unwrap().nodes.remove(0);
    assert_eq!(node.transform.transform_point([1.0, 1.0]), [12.0, 2.0]);
}
