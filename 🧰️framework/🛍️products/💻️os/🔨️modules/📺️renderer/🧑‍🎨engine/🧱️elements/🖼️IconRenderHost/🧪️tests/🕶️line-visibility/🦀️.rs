use super::{icon_render_camera_pose, tests::{asset, drive, parse, render, retire, Drawn}, validate_request, IconSvgExport};
use super::view::{camera_view_projection, project_precise, transform_clip_precise};
use ui_scene::math::Vec3;

fn vec3([x, y, z]: [f32; 3]) -> Vec3 {
    Vec3 { x, y, z }
}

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
        let matrix = camera_view_projection(&camera, dimensions, false);
        for (world, expected) in case["points"].as_array().unwrap().iter().zip(case["screen"].as_array().unwrap()) {
            let actual = project_precise(transform_clip_precise(matrix, vec3(point(world))), dimensions);
            for axis in 0..2 {
                assert!((actual[axis] - expected[axis].as_f64().unwrap()).abs() < 1e-4, "{}", case["kind"]);
            }
        }
    }
}

/// 📏️ Every expected segment is covered by the drawn chains of a class; `exact` also demands that nothing else is drawn.
fn assert_covers(drawn: &Drawn, layer: &str, expected: &[[f64; 4]], exact: bool, context: &str) {
    let group = format!("{layer}-lines");
    let segments: Vec<[[f64; 2]; 2]> = drawn.paths.iter().filter(|path| path.group == group).flat_map(|path| path.subpaths.iter()).flat_map(|(points, closed)| {
        (0..points.len() - usize::from(!closed)).map(|index| [points[index], points[(index + 1) % points.len()]])
    }).collect();
    let near = |point: [f64; 2]| segments.iter().any(|&[a, b]| {
        let delta = [b[0] - a[0], b[1] - a[1]];
        let at = (((point[0] - a[0]) * delta[0] + (point[1] - a[1]) * delta[1]) / (delta[0] * delta[0] + delta[1] * delta[1])).clamp(0.0, 1.0);
        (a[0] + at * delta[0] - point[0]).hypot(a[1] + at * delta[1] - point[1]) < 0.3
    });
    for &[ax, ay, bx, by] in expected {
        for step in 0..=16 {
            let at = f64::from(step) / 16.0;
            assert!(near([ax + at * (bx - ax), ay + at * (by - ay)]), "{context} {layer}: {ax},{ay}-{bx},{by} missing in {segments:?}");
        }
    }
    let total = |all: &mut dyn Iterator<Item = [f64; 4]>| all.map(|[ax, ay, bx, by]| (bx - ax).hypot(by - ay)).sum::<f64>();
    let drawn_length = total(&mut segments.iter().map(|&[a, b]| [a[0], a[1], b[0], b[1]]));
    let expected_length = total(&mut expected.iter().copied());
    assert!(!exact || (drawn_length - expected_length).abs() < 1.0, "{context} {layer}: length {drawn_length} != {expected_length} in {segments:?}");
}

fn path_segments(expected: &serde_json::Value) -> Vec<[f64; 4]> {
    expected.as_str().into_iter().chain(expected.as_array().into_iter().flatten().filter_map(serde_json::Value::as_str)).map(|path| {
        let values: Vec<f64> = path[1..].split(['L', ',']).map(|value| value.parse().expect("fixture coordinate")).collect();
        values.try_into().expect("straight segment")
    }).collect()
}

fn scene_request(fixture: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "assetUrl": "fixture.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"],
        "camera": fixture["meshScene"]["camera"], "drawing": { "fill": false, "hiddenLines": true },
    })
}

#[test]
fn svg_export_splits_rear_mesh_edges_even_with_fill_disabled() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let geometry = &fixture["meshScene"];
    let asset_fixture = serde_json::json!({
        "geometry": { "positions": geometry["positions"], "indices": geometry["indices"], "normals": vec![[0,0,1]; 6] },
    });
    let drawn = parse(&render(&scene_request(&fixture).to_string(), asset(0x5356_4720, &asset_fixture)));
    assert!(!drawn.groups.contains(&"fills".to_owned()));
    for layer in ["visible", "hidden"] {
        assert_covers(&drawn, layer, &path_segments(&geometry["expected"][layer]), false, "rear mesh edges");
    }
}

#[test]
fn svg_export_emits_smooth_silhouette_without_crease_edges() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let triangles = fixture["silhouette"]["triangles"].as_array().unwrap();
    let positions: Vec<_> = triangles.iter().flat_map(|triangle| triangle.as_array().unwrap().iter().cloned()).collect();
    let geometry = serde_json::json!({"geometry": {"positions": positions, "indices": [0,1,2,3,4,5], "normals": vec![[0,0,1]; 6]}});
    let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":120, "height":80, "camera":{"projection":"orthographic", "position":[10,0,0], "target":[0,0,0], "up":[0,1,0], "zoom":1}, "drawing":{"fill":false, "visibleLines":true}});
    let drawn = parse(&render(&request.to_string(), asset(0x5356_4721, &geometry)));
    assert!(drawn.paths.iter().flat_map(|path| &path.subpaths).any(|(points, _)| points.windows(2).any(|pair| pair.iter().all(|point| point[0] == 0.0) && (pair[0][1] - pair[1][1]).abs() == 2.0)), "{drawn:?}");
}

#[test]
fn distant_perspective_faces_occlude_separated_segments() {
    use semio_renderer_projected_linework::visibility::{LineStep, Occluders};
    let fixture = fixture();
    let geometry = &fixture["perspectiveDepth"];
    let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":120, "height":80, "camera":{"projection":"perspective", "position":[0,0,0], "target":[0,0,-1], "up":[0,1,0], "zoom":1, "fov":90}});
    let validated = validate_request(&request.to_string()).unwrap();
    let camera = icon_render_camera_pose(&validated.request, None);
    let matrix = camera_view_projection(&camera, (120, 80), false);
    let projected = |value: &serde_json::Value| project_precise(transform_clip_precise(matrix, vec3(point(value))), (120, 80));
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
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    let geometry = &fixture["meshScene"];
    let area = &fixture["brepScene"];
    let mesh = serde_json::json!({"geometry": {"positions": geometry["positions"], "indices": geometry["indices"], "normals": vec![[0,0,1]; 6]}});
    let mut asset = asset(0x5356_4722, &mesh);
    asset.appearance.retain_projected_curve_source(serde_json::to_vec(&area["source"]).unwrap());
    let drawn = parse(&render(&scene_request(&fixture).to_string(), asset));
    for layer in ["visible", "hidden"] {
        assert_covers(&drawn, layer, &path_segments(&area[layer]), true, "BRep trim");
    }
}

#[test]
fn analytic_edges_in_the_gltf_frame_coincide_with_mesh_edges_in_the_scene_frame() {
    let _store = crate::tests::mesh_store();
    let corners = [[-30.0, -20.0, 0.0], [30.0, -20.0, 0.0], [30.0, 20.0, 0.0], [-30.0, 20.0, 0.0]];
    let gltf = |[x, y, z]: [f64; 3]| [x, z, -y];
    let edges: Vec<_> = (0..4).map(|index| {
        let (from, to) = (gltf(corners[index]), gltf(corners[(index + 1) % 4]));
        serde_json::json!({"id": format!("side-{index}"), "curve": {"kind": "line", "origin": from, "direction": [to[0] - from[0], to[1] - from[1], to[2] - from[2]], "range": [0, 1]}})
    }).collect();
    let mesh = serde_json::json!({"geometry": {"positions": corners, "indices": [0,1,2,0,2,3], "normals": vec![[0,0,1]; 4]}});
    let request = serde_json::json!({"assetUrl":"brep.glb", "format":"svg", "width":120, "height":80, "camera":{"projection":"orthographic", "position":[0,0,10], "target":[0,0,0], "up":[0,1,0], "zoom":1}, "drawing":{"background":false, "fill":true}});
    let plain = parse(&render(&request.to_string(), asset(0x5356_4723, &mesh)));
    let mut analytic = asset(0x5356_4724, &mesh);
    analytic.appearance.retain_projected_curve_source(serde_json::to_vec(&serde_json::json!({"version": 1, "edges": edges})).unwrap());
    let analytic = parse(&render(&request.to_string(), analytic));
    let lines = |drawn: &Drawn| drawn.paths.iter().filter(|path| path.group == "visible-lines").flat_map(|path| path.subpaths.clone()).collect::<Vec<_>>();
    let fills = |drawn: &Drawn| drawn.paths.iter().find(|path| path.group == "fills").expect("fill").subpaths.clone();
    assert_eq!(lines(&analytic), lines(&plain));
    assert_eq!(lines(&analytic), vec![(vec![[-30.0, -20.0], [-30.0, 20.0], [30.0, 20.0], [30.0, -20.0]], true)]);
    assert_eq!(fills(&analytic), fills(&plain));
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
        occluders.insert([[-4.0, -40.0, 0.0], [4.0, -40.0, 0.0], [0.0, 40.0, 0.0]]);
    }
    let mut scan = occluders.outline([[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    let mut pending = 0;
    while matches!(scan.next(&occluders), OutlineStep::Pending) {
        pending += 1;
    }
    assert!(pending > 64, "{pending}");
    let mut cancelled = occluders.outline([[-10.0, 0.0, 0.0], [10.0, 0.0, 0.0]]);
    for _ in 0..pending / 2 {
        assert!(matches!(cancelled.next(&occluders), OutlineStep::Pending));
    }
    let mut closing = 1;
    while !cancelled.close_step() {
        closing += 1;
    }
    assert!(closing > 1);
}

#[test]
fn svg_export_draws_the_outline_layer_over_visible_and_hidden_lines() {
    let _store = crate::tests::mesh_store();
    let fixture = fixture();
    for (index, scene) in fixture["outlineScenes"].as_array().unwrap().iter().enumerate() {
        let positions = scene["positions"].as_array().unwrap().len();
        let geometry = serde_json::json!({"geometry": {"positions": scene["positions"], "indices": scene["indices"], "normals": vec![[0, 0, 1]; positions], "edges": scene["edges"]}});
        let draw = |drawing: serde_json::Value, variant: u64| {
            let request = serde_json::json!({
                "assetUrl": "fixture.glb", "format": "svg", "width": fixture["width"], "height": fixture["height"],
                "camera": {"projection": "orthographic", "position": [0, 0, 5], "target": [0, 0, 0], "up": [0, 1, 0], "zoom": 1}, "drawing": drawing,
            });
            let mut export = IconSvgExport::new(&request.to_string(), asset(0x5356_4800 + index as u64 * 8 + variant, &geometry)).expect("SVG export");
            let (markup, _) = drive(&mut export);
            retire(&mut export);
            markup
        };
        let plain = draw(serde_json::json!({"background": false, "fill": false, "hiddenLines": true}), 0);
        let disabled = draw(serde_json::json!({"background": false, "fill": false, "hiddenLines": true, "outlineLines": false, "outlineColor": "#ff0000", "outlineWidth": 9}), 1);
        assert_eq!(plain, disabled, "{}", scene["id"]);
        let outlined = parse(&draw(serde_json::json!({"background": false, "fill": false, "hiddenLines": true, "outlineLines": true}), 2));
        let only = parse(&draw(serde_json::json!({"background": false, "fill": false, "visibleLines": false, "outlineLines": true}), 3));
        let expected = |layer: &str| -> Vec<[f64; 4]> { scene["expected"][layer].as_array().unwrap().iter().map(|segment| std::array::from_fn(|axis| segment[axis].as_f64().unwrap())).collect() };
        for layer in ["outline", "visible", "hidden"] {
            assert_covers(&outlined, layer, &expected(layer), true, scene["id"].as_str().unwrap());
        }
        let groups: Vec<_> = ["hidden", "visible", "outline"].into_iter().filter(|layer| !expected(layer).is_empty()).map(|layer| format!("{layer}-lines")).collect();
        assert_eq!(outlined.groups, groups, "{}", scene["id"]);
        assert_eq!(only.groups, ["outline-lines"], "{}", scene["id"]);
        let outline = |drawn: &Drawn| drawn.paths.iter().find(|path| path.group == "outline-lines").expect("outline").subpaths.clone();
        assert_eq!(outline(&only), outline(&outlined), "{}", scene["id"]);
        let style = &outlined.paths.iter().find(|path| path.group == "outline-lines").unwrap().style;
        assert!(style.contains("stroke:rgb(0,0,0)") && style.contains("stroke-width:2;") && !style.contains("dasharray"), "{style}");
    }
}

#[test]
fn fitted_camera_contains_shared_frustum_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-render-camera/🔭️frustum.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let minimum = point(&case["minimum"]);
        let maximum = point(&case["maximum"]);
        let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":256, "height":256, "fit":{"enabled":true,"padding":1.25}, "camera":{"projection":case["projection"], "position":case["position"], "target":case["target"], "zoom":1, "fov":50}});
        let validated = validate_request(&request.to_string()).unwrap();
        let camera = icon_render_camera_pose(&validated.request, Some((minimum, maximum)));
        let matrix = camera_view_projection(&camera, (256, 256), true);
        for x in [minimum[0], maximum[0]] { for y in [minimum[1], maximum[1]] { for z in [minimum[2], maximum[2]] {
            let clip = transform_clip_precise(matrix, vec3([x, y, z]));
            assert!(clip[3] > 0.0 && (0..3).all(|axis| clip[axis].abs() <= clip[3]), "{}: {clip:?}", case["id"]);
        } } }
    }
}

#[test]
fn manual_camera_keeps_existing_far_plane() {
    let request = serde_json::json!({"assetUrl":"fixture.glb", "format":"svg", "width":256, "height":256, "fit":{"enabled":false}, "camera":{"projection":"orthographic", "position":[0,-30000,0], "target":[0,0,0], "zoom":1, "fov":50}});
    let validated = validate_request(&request.to_string()).unwrap();
    let camera = icon_render_camera_pose(&validated.request, None);
    let clip = transform_clip_precise(camera_view_projection(&camera, (256, 256), false), vec3([0.0, 0.0, 0.0]));
    assert!(clip[2] > clip[3]);
}
