use super::{camera_view_projection, project, icon_render_camera_pose, transform_clip, validate_request, vec3};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🕶️line-visibility/🔣️.json")).expect("projection and line visibility fixture")
}

fn point(value: &serde_json::Value) -> [f32; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("fixture coordinate") as f32)
}

#[test]
fn project_authored_camera_pose_and_zoom() {
    let fixture = fixture();
    let dimensions = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    for case in fixture["projections"].as_array().unwrap() {
        let request = serde_json::json!({
            "assetUrl": "fixture.glb", "format": "svg", "width": dimensions.0, "height": dimensions.1,
            "camera": { "projection": case["kind"], "position": case["position"], "target": case["target"], "up": case["up"], "zoom": case["zoom"], "fov": case["fov"] },
        });
        let validated = validate_request(&request.to_string()).expect("projection fixture request");
        let camera = icon_render_camera_pose(&validated.request, Some(([-1.0; 3], [1.0; 3])));
        let matrix = camera_view_projection(&camera, dimensions);
        for (world, expected) in case["points"].as_array().unwrap().iter().zip(case["screen"].as_array().unwrap()) {
            let actual = project(transform_clip(matrix, vec3(point(world))), dimensions);
            for axis in 0..2 {
                assert!((f64::from(actual[axis]) - expected[axis].as_f64().unwrap()).abs() < 1e-4, "{}", case["kind"]);
            }
        }
    }
}

#[test]
fn svg_export_splits_rear_mesh_edges_even_with_fill_disabled() {
    use super::{IconSvgExport, tests::asset};
    let fixture = fixture();
    let geometry = &fixture["meshScene"];
    let asset_fixture = serde_json::json!({
        "geometry": { "positions": geometry["positions"], "indices": geometry["indices"], "normals": vec![[0,0,1]; 6] },
    });
    let request = serde_json::json!({
        "assetUrl": "fixture.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"],
        "camera": geometry["camera"], "drawing": { "fill": false, "hiddenLines": true },
    });
    let mut export = IconSvgExport::new(&request.to_string(), asset(0x5356_4720, &asset_fixture)).expect("SVG export");
    let mut completed = false;
    for _ in 0..256 {
        if export.advance().expect("bounded SVG step") {
            completed = true;
            break;
        }
    }
    assert!(completed);
    let markup = String::from_utf8(export.take_svg().expect("SVG publication")).unwrap();
    assert!(!markup.contains("id=\"fills\""));
    for layer in ["visible", "hidden"] {
        let after_open = markup.split_once(&format!("id=\"{layer}-lines\"")).expect("line layer").1;
        let paths = after_open.split_once("</g>").expect("end of line layer").0;
        let expected = &geometry["expected"][layer];
        for path in expected.as_str().into_iter().chain(expected.as_array().into_iter().flatten().filter_map(serde_json::Value::as_str)) {
            let (from, to) = path[1..].split_once('L').expect("fixture line path");
            let reverse = format!("M{to}L{from}");
            assert!(paths.contains(path) || paths.contains(&reverse), "missing {layer} edge {path} in {paths}");
        }
    }
}

#[test]
fn svg_export_emits_smooth_silhouette_without_crease_edges() {
    use super::{IconSvgExport, tests::asset};
    let fixture = fixture();
    let triangles = fixture["silhouette"]["triangles"].as_array().unwrap();
    let positions: Vec<_> = triangles.iter().flat_map(|triangle| triangle.as_array().unwrap().iter().cloned()).collect();
    let geometry = serde_json::json!({"geometry": {"positions": positions, "indices": [0,1,2,3,4,5], "normals": vec![[0,0,1]; 6], "edges": []}});
    let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":120, "height":80, "camera":{"projection":"orthographic", "position":[10,0,0], "target":[0,0,0], "up":[0,1,0], "zoom":1}, "drawing":{"fill":false, "visibleLines":true}});
    let mut export = IconSvgExport::new(&request.to_string(), asset(0x5356_4721, &geometry)).expect("SVG export");
    let mut done = false;
    for _ in 0..256 {
        if export.advance().expect("bounded SVG step") { done = true; break; }
    }
    assert!(done);
    let svg = String::from_utf8(export.take_svg().unwrap()).unwrap();
    assert!(svg.contains("M0,1L0,-1") || svg.contains("M0,-1L0,1"), "{svg}");
}

#[test]
fn distant_perspective_faces_occlude_separated_segments() {
    use semio_renderer_projected_linework::visibility::{LineStep, Occluders};
    let fixture = fixture();
    let geometry = &fixture["perspectiveDepth"];
    let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":120, "height":80, "camera":{"projection":"perspective", "position":[0,0,0], "target":[0,0,-1], "up":[0,1,0], "zoom":1, "fov":90}});
    let validated = validate_request(&request.to_string()).unwrap();
    let camera = icon_render_camera_pose(&validated.request, None);
    let matrix = camera_view_projection(&camera, (120, 80));
    let projected = |value: &serde_json::Value| super::project_precise(super::transform_clip_precise(matrix, vec3(point(value))), (120, 80));
    let mut occluders = Occluders::new((120, 80));
    occluders.insert_precise(std::array::from_fn(|i| projected(&geometry["triangle"][i])));
    let mut line = occluders.line_precise(std::array::from_fn(|i| projected(&geometry["line"][i])));
    loop {
        match line.next(&occluders) {
            LineStep::Pending => {},
            LineStep::Segment { hidden, .. } => { assert!(hidden); break; },
            LineStep::Complete => panic!("missing projected line"),
        }
    }
}

#[test]
fn svg_export_projects_exact_brep_trim_instead_of_fallback_mesh_lines() {
    use super::{IconSvgExport, tests::asset};
    let fixture = fixture();
    let geometry = &fixture["meshScene"];
    let area = &fixture["brepScene"];
    let mesh = serde_json::json!({"geometry": {"positions": geometry["positions"], "indices": geometry["indices"], "normals": vec![[0,0,1]; 6]}});
    let request = serde_json::json!({
        "assetUrl": "brep.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"],
        "camera": geometry["camera"], "drawing": { "fill": false, "hiddenLines": true },
    });
    let mut asset = asset(0x5356_4722, &mesh);
    asset.appearance.retain_projected_curve_source(serde_json::to_vec(&area["source"]).unwrap());
    let mut export = IconSvgExport::new(&request.to_string(), asset).expect("BRep SVG export");
    for _ in 0..256 {
        if export.advance().expect("bounded BRep SVG step") { break; }
    }
    let svg = String::from_utf8(export.take_svg().expect("SVG publication")).unwrap();
    for layer in ["visible", "hidden"] {
        let paths = svg.split_once(&format!("id=\"{layer}-lines\"")).unwrap().1.split_once("</g>").unwrap().0;
        let expected = area[layer].as_array().unwrap();
        assert_eq!(paths.matches('M').count(), expected.len(), "{paths}");
        for path in expected {
            assert!(paths.contains(path.as_str().unwrap()), "{paths}");
        }
    }
}

fn parameters(points: &[[f32; 3]; 2], segment: [[f32; 3]; 2]) -> [f64; 2] {
    let axis = usize::from((points[1][0] - points[0][0]).abs() < (points[1][1] - points[0][1]).abs());
    segment.map(|end| f64::from((end[axis] - points[0][axis]) / (points[1][axis] - points[0][axis])))
}

#[test]
fn outline_spans_split_by_background_on_either_side() {
    use semio_renderer_projected_linework::visibility::{Occluders, OutlineStep};
    let fixture = fixture();
    let dimensions = (fixture["width"].as_u64().unwrap() as u32, fixture["height"].as_u64().unwrap() as u32);
    for case in fixture["outlineSpans"].as_array().unwrap() {
        let mut occluders = Occluders::new(dimensions);
        for triangle in case["triangles"].as_array().unwrap() {
            occluders.insert(std::array::from_fn(|corner| point(&triangle[corner])));
        }
        let span: [[f32; 3]; 2] = std::array::from_fn(|end| point(&case["span"][end]));
        let mut scan = occluders.outline(span);
        let mut found = [Vec::new(), Vec::new()];
        loop {
            match scan.next(&occluders) {
                OutlineStep::Pending => {}
                OutlineStep::Segment { points, outline } => found[usize::from(!outline)].push(parameters(&span, points)),
                OutlineStep::Complete => break,
            }
        }
        for (found, layer) in found.into_iter().zip(["outline", "rest"]) {
            let expected = case[layer].as_array().unwrap();
            assert_eq!(found.len(), expected.len(), "{} {layer}: {found:?}", case["id"]);
            for (found, expected) in found.iter().zip(expected) {
                for end in 0..2 {
                    assert!((found[end] - expected[end].as_f64().unwrap()).abs() < 1e-5, "{} {layer}: {found:?}", case["id"]);
                }
            }
        }
    }
}

#[test]
fn outline_scan_and_cleanup_yield_in_bounded_steps() {
    use semio_renderer_projected_linework::visibility::{Occluders, OutlineStep};
    let mut occluders = Occluders::new((120, 80));
    for _ in 0..2048 {
        occluders.insert([[-60.0, -40.0, 0.0], [60.0, -40.0, 0.0], [0.0, 40.0, 0.0]]);
    }
    let mut scan = occluders.outline([[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    let mut pending = 0;
    while matches!(scan.next(&occluders), OutlineStep::Pending) {
        pending += 1;
    }
    assert!(pending > 64, "{pending}");
    let mut cancelled = occluders.outline([[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    for _ in 0..96 {
        cancelled.next(&occluders);
    }
    let mut closing = 1;
    while !cancelled.close_step() {
        closing += 1;
    }
    assert!(closing > 1);
}

type Segments = Vec<[i64; 4]>;

fn normalized(segments: impl Iterator<Item = [f64; 4]>) -> Segments {
    let mut result: Segments = segments
        .map(|segment| {
            let [ax, ay, bx, by] = segment.map(|value| (value * 1000.0).round() as i64);
            if (ax, ay) <= (bx, by) { [ax, ay, bx, by] } else { [bx, by, ax, ay] }
        })
        .collect();
    result.sort_unstable();
    result
}

fn layer_segments(markup: &str, layer: &str) -> Segments {
    let Some(group) = markup.split_once(&format!("<g id=\"{layer}-lines\">")) else { return Vec::new() };
    let group = group.1.split_once("</g>").expect("end of line layer").0;
    normalized(group.split(" d=\"").skip(1).flat_map(|path| path.split('"').next().unwrap().split('M').skip(1)).map(|part| {
        let values: Vec<f64> = part.split(['L', ',']).map(|value| value.parse().expect("path coordinate")).collect();
        values.try_into().expect("straight segment")
    }))
}

#[test]
fn svg_export_draws_the_outline_layer_over_visible_and_hidden_lines() {
    use super::{IconSvgExport, tests::asset};
    let fixture = fixture();
    for (index, scene) in fixture["outlineScenes"].as_array().unwrap().iter().enumerate() {
        let positions = scene["positions"].as_array().unwrap().len();
        let geometry = serde_json::json!({"geometry": {"positions": scene["positions"], "indices": scene["indices"], "normals": vec![[0, 0, 1]; positions], "edges": scene["edges"]}});
        let render = |drawing: serde_json::Value, variant: u64| {
            let request = serde_json::json!({
                "assetUrl": "fixture.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"],
                "camera": {"projection": "orthographic", "position": [0, 0, 5], "target": [0, 0, 0], "up": [0, 1, 0], "zoom": 1}, "drawing": drawing,
            });
            let mut export = IconSvgExport::new(&request.to_string(), asset(0x5356_4800 + index as u64 * 8 + variant, &geometry)).expect("SVG export");
            let mut steps = 0;
            while !export.advance().expect("bounded SVG step") {
                steps += 1;
                assert!(steps < 4096, "{}", scene["id"]);
            }
            let markup = String::from_utf8(export.take_svg().expect("SVG publication")).unwrap();
            while !export.close_step() {}
            assert!(export.terminal_is_empty());
            markup
        };
        let plain = render(serde_json::json!({"background": false, "fill": false, "hiddenLines": true}), 0);
        let disabled = render(serde_json::json!({"background": false, "fill": false, "hiddenLines": true, "outlineLines": false, "outlineColor": "#ff0000", "outlineWidth": 9}), 1);
        assert_eq!(plain, disabled, "{}", scene["id"]);
        let outlined = render(serde_json::json!({"background": false, "fill": false, "hiddenLines": true, "outlineLines": true}), 2);
        let only = render(serde_json::json!({"background": false, "fill": false, "visibleLines": false, "outlineLines": true}), 3);
        for layer in ["outline", "visible", "hidden"] {
            let expected = normalized(scene["expected"][layer].as_array().unwrap().iter().map(|segment| std::array::from_fn(|axis| segment[axis].as_f64().unwrap())));
            assert_eq!(layer_segments(&outlined, layer), expected, "{} {layer}: {outlined}", scene["id"]);
        }
        let groups = |markup: &str| markup.match_indices("<g id=\"").map(|(start, _)| markup[start + 7..].split('"').next().unwrap().to_owned()).collect::<Vec<_>>();
        let expected_groups: Vec<_> = ["hidden", "visible", "outline"].into_iter().filter(|layer| !scene["expected"][layer].as_array().unwrap().is_empty()).map(|layer| format!("{layer}-lines")).collect();
        assert_eq!(groups(&outlined), expected_groups, "{}", scene["id"]);
        assert_eq!(groups(&only), ["outline-lines"], "{}", scene["id"]);
        assert_eq!(layer_segments(&only, "outline"), layer_segments(&outlined, "outline"), "{}", scene["id"]);
        let outline = outlined.split_once("<g id=\"outline-lines\">").unwrap().1.split_once("</g>").unwrap().0;
        assert!(outline.contains("stroke:rgb(0,0,0)") && outline.contains("stroke-width:2;") && !outline.contains("dasharray"), "{outline}");
    }
}

