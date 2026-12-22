use infinite_world::world::World3dMeshAsset;
use super::IconSvgExport;
use ui_scene::math::Mesh3dField;
use infinite_world::world::{World3dMeshAppearance, World3dPrimitiveMaterial};
use semio_ui_scene_mesh::{mesh3d_allocate_step, mesh3d_begin, mesh3d_seal, mesh3d_write_edge, mesh3d_write_u32, mesh3d_write_vec3, Mesh3dSchema};
use semio_ui_scene_pass::{SceneAuthoredMaterial3d, SceneMaterialAlpha3d};

pub fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📤️svg-export/🔣️.json")).expect("SVG export fixture")
}

fn fixture_vec3(value: &serde_json::Value) -> Vec<[f32; 3]> {
    value
        .as_array()
        .expect("SVG fixture vec3 array")
        .iter()
        .map(|value| {
            let value = value.as_array().expect("SVG fixture vec3");
            [0, 1, 2].map(|axis| value[axis].as_f64().expect("SVG fixture scalar") as f32)
        })
        .collect()
}

pub fn asset(generation: u64, fixture: &serde_json::Value) -> World3dMeshAsset {
    let positions = fixture_vec3(&fixture["geometry"]["positions"]);
    let normals = fixture_vec3(&fixture["geometry"]["normals"]);
    let indices: Vec<u32> = fixture["geometry"]["indices"]
        .as_array()
        .expect("SVG fixture indices")
        .iter()
        .map(|value| value.as_u64().expect("SVG fixture index") as u32)
        .collect();
    let edges: Vec<_> = if let Some(edges) = fixture["geometry"]["edges"].as_array() {
        edges.iter().map(|edge| std::array::from_fn(|endpoint| std::array::from_fn(|axis| edge[endpoint][axis].as_f64().unwrap() as f32))).collect()
    } else {
        indices.chunks_exact(3).flat_map(|triangle| [[positions[triangle[0] as usize], positions[triangle[1] as usize]], [positions[triangle[1] as usize], positions[triangle[2] as usize]], [positions[triangle[2] as usize], positions[triangle[0] as usize]]]).collect()
    };
    let schema = Mesh3dSchema {
        vertices: positions.len() as u32,
        indices: indices.len() as u32,
        face_ids: 0,
        vertex_ids: 0,
        edges: edges.len() as u32,
        edge_ids: 0,
        uvs: 0,
        colors: 0,
    surface_uvs:[0;4],tangents:0,};
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1 << 10 };
    let (token, _) = mesh3d_begin(generation, generation, schema, grant).expect("SVG mesh owner");
    while !mesh3d_allocate_step(token, grant).expect("SVG mesh allocation").complete {}
    for position in positions {
        mesh3d_write_vec3(token, Mesh3dField::Positions, position).unwrap();
    }
    for normal in normals {
        mesh3d_write_vec3(token, Mesh3dField::Normals, normal).unwrap();
    }
    for index in indices {
        mesh3d_write_u32(token, Mesh3dField::Indices, index).unwrap();
    }
    for edge in edges {
        mesh3d_write_edge(token, edge).unwrap();
    }
    let mesh = mesh3d_seal(token).expect("SVG mesh lease");
    let material = SceneAuthoredMaterial3d {
        base_color: [1.0; 4],
        emissive: [0.0; 3],
        metalness: 0.0,
        roughness: 1.0,
        alpha: SceneMaterialAlpha3d::Opaque,
        alpha_cutoff: 0.5,
        double_sided: false,
        preserve_vertex_color: false,
        base_color_texture: None,
        texture_sampler: Default::default(),
        metallic_roughness_texture:None,normal_texture:None,occlusion_texture:None,emissive_texture:None,additional_texture_samplers:[Default::default();4],
    normal_scale:[1.0;2],occlusion_strength:1.0,};
    let primitives = (schema.indices > 0).then_some(World3dPrimitiveMaterial { first_index: 0, index_count: schema.indices, material });
    let appearance = World3dMeshAppearance::untextured(primitives.into_iter().collect()).expect("SVG appearance");
    World3dMeshAsset { mesh, appearance }
}

pub fn request(value: &serde_json::Value) -> String {
    serde_json::json!({
        "assetUrl": "fixture.glb",
        "format": "svg",
        "camera": {
            "position": value["camera"]["position"],
            "target": value["camera"]["target"],
            "up": value["camera"]["up"],
            "zoom": 1,
            "fov": value["camera"]["fov"],
            "projection": "perspective"
        },
        "lights": {
            "ambientIntensity": value["lighting"]["ambientIntensity"],
            "ambientColor": value["lighting"]["ambientColor"],
            "sunAzimuth": 0,
            "sunElevation": 90,
            "sunIntensity": value["lighting"]["sunIntensity"],
            "sunColor": value["lighting"]["sunColor"]
        },
        "width": value["width"],
        "height": value["height"],
        "shape": value["shape"],
        "background": value["background"],
        "material": {
            "color": value["material"]["color"],
            "metalness": value["material"]["metalness"],
            "roughness": value["material"]["roughness"],
            "emissive": value["material"]["emissive"],
            "emissiveIntensity": 9,
            "stroke": value["material"]["stroke"]
        }
    })
    .to_string()
}

#[test]
fn svg_export_matches_neutral_three_and_sharp_fixture_and_retires_before_delivery() {
    let fixture = fixture();
    let mut export = IconSvgExport::new(&request(&fixture), asset(0x5356_4701, &fixture)).expect("SVG export");
    let initial_progress = export.progress();
    assert_eq!((initial_progress.1, initial_progress.2), (0, 4));
    let mut previous_completed = 0;
    let mut retired_progress = None;
    let mut steps = 0;
    while !export.advance().expect("bounded SVG step") {
        steps += 1;
        let progress = export.progress();
        assert_eq!(progress.2, initial_progress.2, "progress total survives exact asset retirement");
        assert!(progress.1 >= previous_completed, "progress is monotonic");
        previous_completed = progress.1;
        if export.asset.is_none() {
            retired_progress = Some(progress);
        }
        assert!(steps < 256, "SVG export exceeded the bounded fixture ladder");
    }
    assert!(export.asset.is_none(), "decoded mesh and appearance retire before publication");
    assert_eq!(retired_progress.map(|progress| (progress.1, progress.2)), Some((4, 4)));
    let bytes = export.take_svg().expect("one SVG delivery");
    assert!(export.take_svg().is_none(), "SVG delivery is one-shot");
    let markup = String::from_utf8(bytes).unwrap();
    assert!(markup.contains(&format!("fill:{}", fixture["expected"]["fill"].as_str().unwrap())));
    assert!(markup.contains(&format!("stroke:{}", fixture["expected"]["stroke"].as_str().unwrap())));
    assert!(markup.contains("semio-icon-ellipse-clip"));
    assert!(markup.contains("<rect x=\"-48\" y=\"-32\" width=\"96\" height=\"64\" fill=\"rgb(16,32,48)\"/>"));
    assert_eq!(markup.matches("<path ").count(), fixture["expected"]["pathCount"].as_u64().unwrap() as usize);
    export.cancel();
    while !export.close_step() {}
    assert!(export.terminal_is_empty());
}

/// 🔄️ LAW (ticket 26/09/23 session 14d, WG11): the exporter culls exactly the faces three's `Projector` culls — winding judged
/// in NDC, not in the y-down SVG space — so the fixture's camera-facing triangle wound clockwise paints no fill, only its outline.
#[test]
fn svg_export_culls_a_back_face_by_its_ndc_winding() {
    let mut fixture = fixture();
    fixture["geometry"]["indices"] = serde_json::json!([0, 2, 1]);
    let mut export = IconSvgExport::new(&request(&fixture), asset(0x5356_4703, &fixture)).expect("SVG export");
    let mut steps = 0;
    while !export.advance().expect("bounded SVG step") {
        steps += 1;
        assert!(steps < 256, "SVG export exceeded the bounded fixture ladder");
    }
    let markup = String::from_utf8(export.take_svg().expect("one SVG delivery")).unwrap();
    assert!(!markup.contains("fill:rgb("), "a back face paints no fill: {markup}");
    assert_eq!(markup.matches("<path ").count(), 1, "only the outline stroke remains");
    export.cancel();
    while !export.close_step() {}
    assert!(export.terminal_is_empty());
}

#[test]
fn svg_export_cancellation_retires_the_exact_asset_without_publication() {
    let fixture = fixture();
    let mut export = IconSvgExport::new(&request(&fixture), asset(0x5356_4702, &fixture)).expect("SVG export");
    export.advance().unwrap();
    export.cancel();
    let mut steps = 0;
    while !export.close_step() {
        steps += 1;
        assert!(steps < 256, "SVG cancellation exceeded the bounded fixture ladder");
    }
    assert!(export.terminal_is_empty());
    assert!(export.take_svg().is_none());
}

#[test]
fn svg_export_applies_subject_transform_before_projection() {
    let transforms: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-transform/🔣️.json")).expect("transform fixture");
    let case = &transforms["cases"][1];
    let mut local = fixture();
    local["camera"]["position"] = serde_json::json!([3,5,30]);
    local["camera"]["target"] = serde_json::json!([3,5,7]);
    local["geometry"]["positions"] = case["localPoints"].clone();
    local["geometry"]["normals"] = serde_json::json!([[0,0,1],[0,0,1],[0,0,1]]);
    local["geometry"]["indices"] = serde_json::json!([0,1,2]);
    let mut transformed_request: serde_json::Value = serde_json::from_str(&request(&local)).expect("request");
    transformed_request["transform"] = case["transform"].clone();
    let mut expected = local.clone();
    expected["geometry"]["positions"] = case["worldPoints"].clone();
    let render = |request: &str, asset| {
        let mut export = IconSvgExport::new(request, asset).expect("SVG export");
        let mut steps = 0;
        while !export.advance().expect("SVG step") { steps += 1; assert!(steps < 256); }
        String::from_utf8(export.take_svg().expect("SVG bytes")).expect("SVG text")
    };
    for fit in [false, true] {
        transformed_request["fit"] = serde_json::json!({"enabled":fit,"padding":1.25});
        let mut expected_request: serde_json::Value = serde_json::from_str(&request(&expected)).expect("baked request");
        expected_request["fit"] = transformed_request["fit"].clone();
        let generation = if fit { 0x5356_4706 } else { 0x5356_4704 };
        let actual = render(&transformed_request.to_string(), asset(generation, &local));
        let expected = render(&expected_request.to_string(), asset(generation + 1, &expected));
        assert!(actual.contains("<path "), "transformed geometry must render");
        assert_eq!(actual.matches("<path ").count(), expected.matches("<path ").count());
        let numbers = |text: &str| text.split(|ch: char| !ch.is_ascii_digit() && ch != '.' && ch != '-').filter_map(|part| part.parse::<f64>().ok()).collect::<Vec<_>>();
        let actual = numbers(&actual);
        let expected = numbers(&expected);
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) { assert!((actual - expected).abs() < 1e-3, "fit={fit}"); }
    }
}

#[test]
fn svg_drawing_layers_and_line_options_match_neutral_fixture() {
    let fixture = fixture();
    for (index, case) in fixture["drawingCases"].as_array().unwrap().iter().enumerate() {
        let mut request: serde_json::Value = serde_json::from_str(&request(&fixture)).unwrap();
        request["drawing"] = case["drawing"].clone();
        if case["background"].is_string() { request["background"] = case["background"].clone(); }
        let mut export = IconSvgExport::new(&request.to_string(), asset(0x5356_4710 + index as u64, &fixture)).expect("SVG export");
        let mut steps = 0;
        while !export.advance().expect("SVG step") {
            steps += 1;
            assert!(steps < 256, "{}", case["name"]);
        }
        let markup = String::from_utf8(export.take_svg().unwrap()).unwrap();
        let groups = markup.match_indices("<g id=\"").map(|(start, _)| markup[start + 7..].split('"').next().unwrap()).collect::<Vec<_>>();
        let expected = case["groups"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(groups, expected, "{}", case["name"]);
        if let Some(opacity) = case["backgroundOpacity"].as_str() {
            assert!(markup.contains(&format!("fill=\"rgb(16,32,48)\" fill-opacity=\"{opacity}\"")), "{}", case["name"]);
        }
        if let Some(fill) = case["fill"].as_str() {
            assert!(markup.contains(&format!("fill:{fill};fill-opacity:1")), "{}", case["name"]);
            assert!(markup.contains("<g id=\"fills\" opacity=\"0.5\">"), "{}", case["name"]);
        }
        if let Some(stroke) = case["stroke"].as_str() {
            assert!(markup.contains(&format!("stroke:{stroke}")), "{}", case["name"]);
            let stroke_width = case["drawing"]["outlineWidth"].as_u64().or_else(|| case["drawing"]["visibleWidth"].as_u64()).unwrap_or(1);
            assert!(markup.contains(&format!("stroke-width:{stroke_width}")), "{}", case["name"]);
            assert_eq!(markup.matches('M').count() as u64, case["moveCount"].as_u64().unwrap(), "{}", case["name"]);
            assert_eq!(markup.matches('Q').count() as u64, case["roundedCount"].as_u64().unwrap(), "{}", case["name"]);
        }
        while !export.close_step() {}
        assert!(export.terminal_is_empty());
    }
}

#[test]
fn svg_export_projects_trimmed_and_depth_bowed_edges_on_their_own_layers() {
    let mut fixture = fixture();
    let projection = fixture["projectionCases"].clone();
    let positions = fixture_vec3(&projection["positions"]).into_iter().map(|[x, y, z]| [x, -z, y]).collect::<Vec<_>>();
    fixture["geometry"]["positions"] = serde_json::json!(&positions[..3]);
    fixture["geometry"]["normals"] = serde_json::json!([[0,-1,0],[0,-1,0],[0,-1,0]]);
    fixture["geometry"]["edges"] = serde_json::json!([[positions[3], positions[4]]]);
    fixture["width"] = serde_json::json!(128);
    fixture["height"] = serde_json::json!(96);
    let mut request: serde_json::Value = serde_json::from_str(&request(&fixture)).unwrap();
    request["camera"] = projection["camera"].clone();
    request["fit"] = serde_json::json!({"enabled":false});
    for (generation, x_offset) in [0_u32, 33_554_432].into_iter().enumerate() {
        let generation = generation as u64;
        request["camera"]["position"][0] = serde_json::json!(x_offset);
        request["camera"]["target"][0] = serde_json::json!(x_offset);
        request["transform"] = serde_json::json!({"position":[x_offset,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]});
        for (index, case) in ["mesh", "brep", "depth", "perspective", "reflected"].into_iter().enumerate() {
            let reference = &projection[case];
            let render = |visible, hidden| {
                let mut request = request.clone();
                request["drawing"] = serde_json::json!({"background":false,"fill":false,"visibleLines":visible,"hiddenLines":hidden});
                if let Some(camera) = reference["camera"].as_object() {
                    request["height"] = serde_json::json!(128);
                    for (field, value) in camera { request["camera"][field] = value.clone(); }
                }
                if let Some(scale) = reference.get("scale") {
                    request["transform"]["scale"] = scale.clone();
                }
                let mut asset = asset(0x5356_4740 + generation * 24 + index as u64 * 4 + u64::from(visible) * 2 + u64::from(hidden), &fixture);
                if let Some(source) = reference.get("source") {
                    asset.appearance.retain_projected_curve_source(serde_json::to_vec(source).unwrap());
                }
                let mut export = IconSvgExport::new(&request.to_string(), asset).unwrap();
                let mut steps = 0;
                while !export.advance().unwrap() {
                    steps += 1;
                    assert!(steps < 4096, "{case}");
                }
                let markup = String::from_utf8(export.take_svg().unwrap()).unwrap();
                while !export.close_step() {}
                assert!(export.terminal_is_empty());
                markup
            };
            let full = render(true, true);
            let visible_only = render(true, false);
            let hidden_only = render(false, true);
            let visible = svg_group(&full, "visible-lines");
            assert_eq!(visible, svg_group(&visible_only, "visible-lines"), "{case}");
            assert!(!visible_only.contains("id=\"hidden-lines\""));
            let hidden = svg_group(&full, "hidden-lines");
            assert_eq!(hidden, svg_group(&hidden_only, "hidden-lines"), "{case}");
            assert!(!hidden_only.contains("id=\"visible-lines\""));
            assert!(hidden.contains("stroke-dasharray:"), "{case}");
            let hidden_end = reference["hiddenEnd"].as_f64().unwrap();
            let visible_end = reference["visibleEnd"].as_f64().unwrap();
            let extents = |group: &str| {
                group.split(" d=\"").skip(1).flat_map(|path| path.split('\"').next().unwrap().split(['M', 'L']))
                    .filter_map(|point| point.split_once(',').and_then(|(x, y)| Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))))
                    .filter(|&(_, y)| y.abs() < 0.001).map(|(x, _)| x)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), x| (min.min(x), max.max(x)))
            };
            for ((min, max), expected) in [(extents(visible), visible_end), (extents(hidden), hidden_end)] {
                assert!((min + expected).abs() < 0.02 && (max - expected).abs() < 0.02, "{case}: {min}..{max}, expected ±{expected}");
            }
        }
    }
}

fn svg_group<'a>(markup: &'a str, id: &str) -> &'a str {
    markup.split_once(&format!("<g id=\"{id}\">")).unwrap_or_else(|| panic!("missing {id} in {markup}"))
        .1.split_once("</g>").unwrap().0
}

#[test]
fn svg_export_projects_wire_geometry_without_a_triangle_primitive() {
    let mut fixture = fixture();
    let projection = &fixture["projectionCases"];
    let positions = fixture_vec3(&projection["positions"]).into_iter().map(|[x, y, z]| [x, -z, y]).collect::<Vec<_>>();
    let camera = projection["camera"].clone();
    let end = projection["wire"]["visibleEnd"].as_i64().unwrap();
    fixture["geometry"] = serde_json::json!({"positions":[],"normals":[],"indices":[],"edges":[[positions[3], positions[4]]]});
    fixture["width"] = serde_json::json!(128);
    let mut request: serde_json::Value = serde_json::from_str(&request(&fixture)).unwrap();
    request["camera"] = camera;
    request["drawing"] = serde_json::json!({"background":false,"fill":true,"hiddenLines":true});
    for fit in [false, true] {
        request["fit"] = serde_json::json!({"enabled":fit});
        let mut baseline = None;
        for (index, offset) in [0_u32, 33_554_432].into_iter().enumerate() {
            request["camera"]["position"][0] = serde_json::json!(offset);
            request["camera"]["target"][0] = serde_json::json!(offset);
            request["transform"] = serde_json::json!({"position":[offset,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]});
            let generation = 0x5356_4770 + u64::from(fit) * 2 + index as u64;
            let mut export = IconSvgExport::new(&request.to_string(), asset(generation, &fixture)).unwrap();
            let mut steps = 0;
            while !export.advance().unwrap() {
                steps += 1;
                assert!(steps < 256);
            }
            let markup = String::from_utf8(export.take_svg().unwrap()).unwrap();
            let visible = svg_group(&markup, "visible-lines");
            assert!(!markup.contains("id=\"fills\""));
            assert!(!markup.contains("id=\"hidden-lines\""));
            assert!(visible.contains("M-") && visible.contains("L"), "{visible}");
            if !fit {
                assert!(visible.contains(&format!("M-{end},0L{end},0")), "{visible}");
            }
            if let Some(baseline) = &baseline {
                assert_eq!(visible, baseline, "fit={fit}, offset={offset}");
            } else {
                baseline = Some(visible.to_owned());
            }
            while !export.close_step() {}
            assert!(export.terminal_is_empty());
        }
    }
}
