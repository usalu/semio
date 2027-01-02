use infinite_world::world::{World3dEdgeLayer, World3dMeshAsset, World3dSourceLayers};
use super::{IconSvgExport, IconSvgModel, IconSvgParts};
use ui_scene::math::Mesh3dField;
use infinite_world::world::{World3dMeshAppearance, World3dPrimitiveMaterial};
use semio_ui_scene_mesh::{mesh3d_allocate_step, mesh3d_begin, mesh3d_seal, mesh3d_write_edge, mesh3d_write_u32, mesh3d_write_vec3, mesh3d_write_vec4, Mesh3dSchema};
use semio_ui_scene_pass::{SceneAuthoredMaterial3d, SceneMaterialAlpha3d};

/// 🚦️ The mesh registry is process-global: every test that owns a mesh holds this gate.
pub fn mesh_store() -> std::sync::MutexGuard<'static, ()> {
    static GATE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    GATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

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
    let edges: Vec<[[f32; 3]; 2]> = fixture["geometry"]["edges"].as_array().map_or_else(Vec::new, |edges| edges.iter().map(|edge| std::array::from_fn(|endpoint| std::array::from_fn(|axis| edge[endpoint][axis].as_f64().unwrap() as f32))).collect());
    let schema = Mesh3dSchema {
        vertices: positions.len() as u32,
        indices: indices.len() as u32,
        face_ids: 0,
        vertex_ids: 0,
        edges: edges.len() as u32,
        edge_ids: 0, edge_vertex_ids: 0,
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
    let mut appearance = World3dMeshAppearance::untextured(primitives.into_iter().collect()).expect("SVG appearance");
    appearance.retain_source_layers(World3dSourceLayers { names: vec![String::new()], primitives: vec![0; appearance.primitives().len()], nodes: Vec::new(), edges: vec![World3dEdgeLayer { first_edge: 0, edge_count: schema.edges, layer: 0, authored: true }] });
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

pub fn drive(export: &mut IconSvgExport) -> (String, usize) {
    let (mut steps, mut completed) = (0, 0);
    while !export.advance().expect("bounded SVG step") {
        steps += 1;
        let progress = export.progress();
        assert_eq!(progress.2, 1000);
        assert!(progress.1 >= completed, "progress is monotonic");
        completed = progress.1;
        assert!(steps < 1 << 20, "SVG export did not finish");
    }
    assert_eq!(export.progress().1, 1000);
    (String::from_utf8(export.take_svg().expect("one SVG delivery")).expect("SVG text"), steps + 1)
}

pub fn retire(export: &mut IconSvgExport) {
    export.cancel();
    let mut steps = 0;
    while !export.close_step() {
        steps += 1;
        assert!(steps < 1 << 20, "SVG retirement did not finish");
    }
    assert!(export.terminal_is_empty());
}

pub fn render(request: &str, asset: World3dMeshAsset) -> String {
    let mut export = IconSvgExport::new(request, asset).expect("SVG export");
    let (markup, _) = drive(&mut export);
    retire(&mut export);
    markup
}

#[derive(Debug, Default)]
pub struct DrawnPath {
    pub group: String,
    pub layer: String,
    pub style: String,
    pub subpaths: Vec<(Vec<[f64; 2]>, bool)>,
}

#[derive(Debug, Default)]
pub struct Drawn {
    pub backings: usize,
    pub groups: Vec<String>,
    pub layers: Vec<(String, String)>,
    pub paths: Vec<DrawnPath>,
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.split_once(&format!(" {name}=\""))?.1.split('"').next()
}

fn subpaths(data: &str) -> Vec<(Vec<[f64; 2]>, bool)> {
    data.split('M').skip(1).map(|part| {
        let closed = part.ends_with('Z');
        let points = part.trim_end_matches('Z').split(['L', 'Q', ' ']).map(|point| {
            let (x, y) = point.split_once(',').unwrap_or_else(|| panic!("point {point}"));
            [x.parse().expect("x"), y.parse().expect("y")]
        }).collect();
        (points, closed)
    }).collect()
}

/// 🔎️ Reads the group tree and paths of one exported document.
pub fn parse(markup: &str) -> Drawn {
    let mut drawn = Drawn::default();
    let mut stack: Vec<(String, Option<String>)> = Vec::new();
    for tag in markup.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap();
        if tag.starts_with("g ") {
            let id = attribute(tag, "id").unwrap_or("").to_owned();
            let layer = attribute(tag, "data-layer").map(str::to_owned);
            if let Some(layer) = &layer {
                drawn.layers.push((stack.iter().find(|(id, _)| !id.is_empty()).map_or_else(String::new, |(id, _)| id.clone()), layer.clone()));
            } else if !id.is_empty() {
                drawn.groups.push(id.clone());
            }
            stack.push((id, layer));
        } else if tag == "/g" {
            stack.pop().expect("balanced groups");
        } else if tag.starts_with("path ") && attribute(tag, "data-role") == Some("backing") {
            drawn.backings += 1;
        } else if tag.starts_with("path ") {
            drawn.paths.push(DrawnPath {
                group: stack.iter().find(|(id, _)| !id.is_empty()).map_or_else(String::new, |(id, _)| id.clone()),
                layer: stack.last().and_then(|(_, layer)| layer.clone()).unwrap_or_default(),
                style: attribute(tag, "style").unwrap_or("").to_owned(),
                subpaths: subpaths(attribute(tag, "d").expect("path data")),
            });
        }
    }
    assert!(stack.is_empty(), "balanced groups: {markup}");
    drawn
}

pub fn length(path: &DrawnPath) -> f64 {
    path.subpaths.iter().map(|(points, closed)| {
        let count = points.len() - usize::from(!closed);
        (0..count).map(|index| {
            let (a, b) = (points[index], points[(index + 1) % points.len()]);
            (b[0] - a[0]).hypot(b[1] - a[1])
        }).sum::<f64>()
    }).sum()
}

fn area(path: &DrawnPath) -> f64 {
    path.subpaths.iter().map(|(points, _)| {
        (0..points.len()).map(|index| {
            let (a, b) = (points[index], points[(index + 1) % points.len()]);
            a[0] * b[1] - a[1] * b[0]
        }).sum::<f64>() * 0.5
    }).sum()
}

fn clean_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🖋️clean-drawing/🔣️.json")).expect("clean drawing fixture")
}

fn uv_sphere(mesh: &serde_json::Value) -> (Vec<[f32; 3]>, Vec<u32>) {
    let segments = mesh["segments"].as_u64().unwrap() as u32;
    let rings = mesh["rings"].as_u64().unwrap() as u32;
    let radius = mesh["radius"].as_f64().unwrap();
    let mut positions = vec![[0.0, 0.0, radius as f32]];
    for k in 1..rings {
        let t = std::f64::consts::PI * f64::from(k) / f64::from(rings);
        for j in 0..segments {
            let p = std::f64::consts::TAU * f64::from(j) / f64::from(segments);
            positions.push([(radius * t.sin() * p.cos()) as f32, (radius * t.sin() * p.sin()) as f32, (radius * t.cos()) as f32]);
        }
    }
    positions.push([0.0, 0.0, -radius as f32]);
    let at = |k: u32, j: u32| 1 + (k - 1) * segments + j % segments;
    let south = positions.len() as u32 - 1;
    let mut indices = Vec::new();
    for j in 0..segments {
        indices.extend([0, at(1, j), at(1, j + 1)]);
        for k in 1..rings - 1 {
            indices.extend([at(k, j), at(k + 1, j), at(k + 1, j + 1), at(k, j), at(k + 1, j + 1), at(k, j + 1)]);
        }
        indices.extend([at(rings - 1, j), south, at(rings - 1, j + 1)]);
    }
    (positions, indices)
}

fn linear(color: &str) -> [f32; 3] {
    [1, 3, 5].map(|at| {
        let value = f32::from(u8::from_str_radix(&color[at..at + 2], 16).unwrap()) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    })
}

/// 🧱️ Builds the decoded asset of one neutral mesh: one primitive range and layer per entry; `order` permutes the triangles.
pub fn mesh_asset(generation: u64, mesh: &serde_json::Value, order: usize) -> World3dMeshAsset {
    let parts: Vec<(Vec<[f32; 3]>, Vec<u32>, serde_json::Value)> = if mesh["generator"] == "uvSphere" {
        let (positions, indices) = uv_sphere(mesh);
        vec![(positions, indices, serde_json::json!({"layer": "", "color": mesh["color"], "opacity": 1, "doubleSided": false}))]
    } else {
        mesh["primitives"].as_array().unwrap().iter().map(|part| (fixture_vec3(&part["positions"]), part["indices"].as_array().unwrap().iter().map(|index| index.as_u64().unwrap() as u32).collect(), part.clone())).collect()
    };
    let (mut positions, mut indices, mut primitives, mut names, mut layers) = (Vec::new(), Vec::new(), Vec::new(), Vec::<String>::new(), Vec::new());
    let colors: Vec<[f32; 4]> = parts.iter().flat_map(|part| part.2["colors"].as_array().into_iter().flatten()).map(|color| std::array::from_fn(|channel| color[channel].as_f64().unwrap() as f32)).collect();
    let mut nodes = Vec::new();
    for (points, part_indices, part) in parts {
        let base = positions.len() as u32;
        let first_index = indices.len() as u32;
        let mut triangles: Vec<&[u32]> = part_indices.chunks_exact(3).collect();
        if order > 0 {
            let count = triangles.len();
            triangles = (0..count).map(|index| triangles[(index * order + 1) % count]).collect();
        }
        indices.extend(triangles.into_iter().flatten().map(|index| base + index));
        positions.extend(points);
        let channels = |value: &serde_json::Value| std::array::from_fn(|channel| value[channel].as_f64().unwrap_or(0.0) as f32);
        let color: [f32; 3] = part["color"].as_str().map_or_else(|| channels(&part["color"]), linear);
        let opacity = part["opacity"].as_f64().unwrap() as f32;
        primitives.push(World3dPrimitiveMaterial {
            first_index,
            index_count: indices.len() as u32 - first_index,
            material: SceneAuthoredMaterial3d {
                base_color: [color[0], color[1], color[2], opacity],
                emissive: channels(&part["emissive"]),
                metalness: 0.0,
                roughness: 1.0,
                alpha: if opacity < 1.0 { SceneMaterialAlpha3d::Blend } else { SceneMaterialAlpha3d::Opaque },
                alpha_cutoff: 0.5,
                double_sided: part["doubleSided"].as_bool().unwrap(),
                preserve_vertex_color: !colors.is_empty(),
                base_color_texture: None,
                texture_sampler: Default::default(),
                metallic_roughness_texture: None, normal_texture: None, occlusion_texture: None, emissive_texture: None, additional_texture_samplers: [Default::default(); 4],
                normal_scale: [1.0; 2], occlusion_strength: 1.0,
            },
        });
        nodes.push(part["node"].as_u64().unwrap_or(0) as u16);
        let name = part["layer"].as_str().unwrap();
        layers.push(names.iter().position(|known| known == name).unwrap_or_else(|| {
            names.push(name.to_owned());
            names.len() - 1
        }) as u16);
    }
    let mut edges: Vec<([[f32; 3]; 2], u16)> = Vec::new();
    for line in mesh["lines"].as_array().into_iter().flatten() {
        let name = line["layer"].as_str().unwrap();
        let layer = names.iter().position(|known| known == name).unwrap_or_else(|| {
            names.push(name.to_owned());
            names.len() - 1
        });
        let points = fixture_vec3(&line["points"]);
        edges.push(([points[0], points[1]], layer as u16));
    }
    let schema = Mesh3dSchema { vertices: positions.len() as u32, indices: indices.len() as u32, face_ids: 0, vertex_ids: 0, edges: edges.len() as u32, edge_ids: 0, edge_vertex_ids: 0, uvs: 0, colors: colors.len() as u32, surface_uvs: [0; 4], tangents: 0 };
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 1 << 10 };
    let (token, _) = mesh3d_begin(generation, generation, schema, grant).expect("mesh owner");
    while !mesh3d_allocate_step(token, grant).expect("mesh allocation").complete {}
    for position in &positions {
        mesh3d_write_vec3(token, Mesh3dField::Positions, *position).unwrap();
    }
    for _ in &positions {
        mesh3d_write_vec3(token, Mesh3dField::Normals, [0.0, 0.0, 1.0]).unwrap();
    }
    for color in colors {
        mesh3d_write_vec4(token, Mesh3dField::Colors, color).unwrap();
    }
    for index in indices {
        mesh3d_write_u32(token, Mesh3dField::Indices, index).unwrap();
    }
    let mut ranges = Vec::new();
    for (index, &(points, layer)) in edges.iter().enumerate() {
        mesh3d_write_edge(token, points).unwrap();
        World3dEdgeLayer::record(&mut ranges, index as u32, layer, true);
    }
    let mesh = mesh3d_seal(token).expect("mesh lease");
    let mut appearance = World3dMeshAppearance::untextured(primitives).expect("appearance");
    appearance.retain_source_layers(World3dSourceLayers { names, primitives: layers, nodes, edges: ranges });
    World3dMeshAsset { mesh, appearance }
}

pub fn case_request(case: &serde_json::Value) -> serde_json::Value {
    let mut request = case["request"].clone();
    request["assetUrl"] = "fixture.glb".into();
    request["format"] = "svg".into();
    request
}

fn close_to(actual: f64, expected: f64, context: &str) {
    assert!((actual - expected).abs() <= (expected.abs() * 0.01).max(1.0), "{context}: {actual} != {expected}");
}

fn check_case(name: &str, markup: &str, expected: &serde_json::Value) {
    let drawn = parse(markup);
    let groups: Vec<&str> = expected["groups"].as_array().unwrap().iter().map(|group| group.as_str().unwrap()).collect();
    assert_eq!(drawn.groups, groups, "{name}");
    if let Some(backings) = expected["backings"].as_u64() {
        assert_eq!(drawn.backings as u64, backings, "{name}");
    }
    assert_eq!(markup.contains("clip-path="), expected["clip"].as_bool().unwrap_or(false), "{name}");
    if let Some(layers) = expected["layers"].as_array() {
        let mut targets: Vec<String> = Vec::new();
        for (_, layer) in &drawn.layers {
            if !targets.contains(layer) {
                targets.push(layer.clone());
            }
        }
        targets.sort();
        let mut wanted: Vec<String> = layers.iter().map(|layer| layer.as_str().unwrap().to_owned()).collect();
        wanted.sort();
        assert_eq!(targets, wanted, "{name}");
    } else {
        assert!(drawn.layers.is_empty(), "{name}");
    }
    if let Some(fills) = expected["fills"].as_array() {
        let paths: Vec<&DrawnPath> = drawn.paths.iter().filter(|path| path.group == "fills").collect();
        assert_eq!(paths.len(), fills.len(), "{name}: {paths:?}");
        for fill in fills {
            let style = format!("fill:{};fill-opacity:{}", fill["color"].as_str().unwrap(), fill["opacity"]);
            let path = paths.iter().find(|path| path.style == style && path.layer == fill["layer"].as_str().unwrap()).unwrap_or_else(|| panic!("{name}: no {style} in {paths:?}"));
            close_to(area(path).abs(), fill["area"].as_f64().unwrap(), name);
            if let Some(loops) = fill["loops"].as_u64() {
                assert_eq!(path.subpaths.len() as u64, loops, "{name} {style}");
            }
        }
        if let Some(order) = expected["fillOrder"].as_array() {
            for (path, color) in paths.iter().zip(order) {
                assert!(path.style.starts_with(&format!("fill:{};", color.as_str().unwrap())), "{name}");
            }
        }
    }
    let Some(lines) = expected["lines"].as_object() else { return };
    for class in ["hidden", "visible", "outline"] {
        let group = format!("{class}-lines");
        let paths: Vec<&DrawnPath> = drawn.paths.iter().filter(|path| path.group == group).collect();
        let wanted = lines.get(class).and_then(|value| value.as_array()).cloned().unwrap_or_default();
        assert_eq!(paths.len(), wanted.len(), "{name} {class}: {markup}");
        for line in wanted {
            let layer = line["layer"].as_str().unwrap();
            let path = paths.iter().find(|path| path.layer == layer).unwrap_or_else(|| panic!("{name}: no {class} layer {layer}"));
            close_to(length(path), line["length"].as_f64().unwrap(), &format!("{name} {class} length"));
            if let Some(polylines) = line["polylines"].as_u64() {
                assert_eq!(path.subpaths.len() as u64, polylines, "{name} {class}: {path:?}");
            }
            if let Some(closed) = line["closed"].as_u64() {
                assert_eq!(path.subpaths.iter().filter(|(_, closed)| *closed).count() as u64, closed, "{name} {class}: {path:?}");
            }
            assert!(path.style.contains(&format!("stroke:{};", line["stroke"].as_str().unwrap())), "{name} {class}: {}", path.style);
            assert!(path.style.contains(&format!("stroke-width:{};", line["width"])), "{name} {class}: {}", path.style);
            assert_eq!(path.style.contains("stroke-dasharray"), line["dashed"].as_bool().unwrap(), "{name} {class}");
        }
    }
}

#[test]
fn clean_drawing_matches_the_neutral_fixture() {
    let _store = mesh_store();
    let fixture = std::env::var_os("CLEAN_DRAWING_FIXTURE").map_or_else(clean_fixture, |path| serde_json::from_slice(&std::fs::read(path).expect("drawing cases")).expect("drawing cases"));
    let output = std::env::var_os("CLEAN_DRAWING_OUT").map(std::path::PathBuf::from);
    let mut failures = Vec::new();
    for (index, case) in fixture["cases"].as_array().unwrap().iter().enumerate() {
        let name = case["name"].as_str().unwrap();
        let mesh = &fixture["meshes"][case["mesh"].as_str().unwrap()];
        let request = case_request(case).to_string();
        let markup = render(&request, mesh_asset(0x434c_4400 + index as u64 * 4, mesh, 0));
        if let Some(output) = &output {
            std::fs::write(output.join(format!("{name}.svg")), &markup).expect("oracle input");
            for (variant, style) in [("flat", Some("flat")), ("shade", None)] {
                let mut fills: serde_json::Value = serde_json::from_str(&request).unwrap();
                for (field, value) in [("background", false), ("visibleLines", false), ("hiddenLines", false), ("outlineLines", false)] {
                    fills["drawing"][field] = value.into();
                }
                if let Some(style) = style {
                    fills["drawing"]["fillStyle"] = style.into();
                }
                std::fs::write(output.join(format!("{name}.{variant}.svg")), render(&fills.to_string(), mesh_asset(0x434c_4480 + index as u64 * 4 + u64::from(style.is_some()), mesh, 0))).expect("oracle input");
            }
        }
        if case["expected"].is_null() {
            continue;
        }
        if let Err(panic) = std::panic::catch_unwind(|| check_case(name, &markup, &case["expected"])) {
            failures.push(panic.downcast_ref::<String>().cloned().unwrap_or_else(|| name.to_owned()));
        }
        assert_eq!(markup, render(&request, mesh_asset(0x434c_4401 + index as u64 * 4, mesh, 7)), "{name}: triangle order changed the drawing");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn a_retained_model_draws_the_same_document_as_the_asset() {
    let _store = mesh_store();
    let fixture = clean_fixture();
    let case = &fixture["cases"][2];
    let mesh = &fixture["meshes"][case["mesh"].as_str().unwrap()];
    let request = case_request(case);
    let mut moved = request.clone();
    moved["camera"]["position"] = serde_json::json!([-3, -4, 5]);
    moved["transform"] = serde_json::json!({"position": [1, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 2, 1]});
    let mut first = IconSvgExport::new(&request.to_string(), mesh_asset(0x434c_4501, mesh, 0)).expect("SVG export");
    drive(&mut first);
    let mut model: IconSvgModel = first.take_model().expect("retained model");
    assert_eq!(model.triangle_count(), 24);
    retire(&mut first);
    for (index, view) in [&moved, &request].into_iter().enumerate() {
        let mut export = IconSvgExport::with_model(&view.to_string(), model).expect("SVG export");
        let (markup, _) = drive(&mut export);
        model = export.take_model().expect("retained model");
        retire(&mut export);
        assert_eq!(markup, render(&view.to_string(), mesh_asset(0x434c_4510 + index as u64, mesh, 0)));
    }
    let mut cancelled = IconSvgExport::with_model(&moved.to_string(), model).expect("SVG export");
    cancelled.advance().expect("first slice");
    let mut model = cancelled.take_model().expect("a cancelled drawing keeps its model");
    assert!(cancelled.advance().is_err());
    retire(&mut cancelled);
    let mut rejected = IconSvgExport::with_model("{}", model).err().expect("invalid request");
    model = rejected.take_model().expect("refused model");
    while !model.close_step() {}
    assert!(model.terminal_is_empty());
}

#[test]
fn selected_parts_keep_the_same_lines() {
    let _store = mesh_store();
    let fixture = clean_fixture();
    let case = &fixture["cases"][0];
    let mesh = &fixture["meshes"][case["mesh"].as_str().unwrap()];
    let request = case_request(case).to_string();
    let full = parse(&render(&request, mesh_asset(0x434c_4601, mesh, 0)));
    let mut export = IconSvgExport::new(&request, mesh_asset(0x434c_4602, mesh, 0)).expect("SVG export").select(IconSvgParts { background: false, fills: false, lines: true });
    let lines = parse(&drive(&mut export).0);
    retire(&mut export);
    assert_eq!(lines.groups, ["hidden-lines", "visible-lines", "outline-lines"]);
    for (line, reference) in lines.paths.iter().zip(full.paths.iter().filter(|path| path.group != "fills")) {
        assert_eq!(line.subpaths, reference.subpaths);
    }
}

#[test]
fn svg_export_matches_neutral_three_and_sharp_fixture_and_retires_before_delivery() {
    let _store = mesh_store();
    let fixture = fixture();
    let mut export = IconSvgExport::new(&request(&fixture), asset(0x5356_4701, &fixture)).expect("SVG export");
    assert_eq!((export.progress().1, export.progress().2), (0, 1000));
    let mut steps = 0;
    while !export.advance().expect("bounded SVG step") {
        steps += 1;
        assert!(steps < 256, "SVG export exceeded the bounded fixture ladder");
    }
    assert!(export.asset.is_none(), "decoded mesh and appearance retire before publication");
    let bytes = export.take_svg().expect("one SVG delivery");
    assert!(export.take_svg().is_none(), "SVG delivery is one-shot");
    let markup = String::from_utf8(bytes).unwrap();
    assert!(markup.contains(&format!("fill:{}", fixture["expected"]["fill"].as_str().unwrap())), "{markup}");
    assert!(markup.contains(&format!("stroke:{}", fixture["expected"]["stroke"].as_str().unwrap())));
    assert!(markup.contains("semio-icon-ellipse-clip"));
    assert!(markup.contains("<rect x=\"-48\" y=\"-32\" width=\"96\" height=\"64\" fill=\"rgb(16,32,48)\"/>"));
    assert_eq!(markup.matches("<path ").count(), fixture["expected"]["pathCount"].as_u64().unwrap() as usize);
    retire(&mut export);
}

/// 🔄️ LAW (ticket 26/09/23 session 14d, WG11): the exporter culls exactly the faces three's `Projector` culls — winding judged
/// in NDC, not in the y-down SVG space — so the fixture's camera-facing triangle wound clockwise paints no fill, only its outline.
#[test]
fn svg_export_culls_a_back_face_by_its_ndc_winding() {
    let _store = mesh_store();
    let mut fixture = fixture();
    fixture["geometry"]["indices"] = serde_json::json!([0, 2, 1]);
    let markup = render(&request(&fixture), asset(0x5356_4703, &fixture));
    assert!(!markup.contains("fill:rgb("), "a back face paints no fill: {markup}");
    assert_eq!(markup.matches("<path ").count(), 1, "only the outline stroke remains");
}

#[test]
fn svg_export_cancellation_retires_the_exact_asset_without_publication() {
    let _store = mesh_store();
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
    let _store = mesh_store();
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
fn icon_export_extent_admission_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    let mut request: serde_json::Value = serde_json::from_str(&request(&self::fixture())).unwrap();
    for case in fixture["extentCases"].as_array().unwrap() {
        request["width"] = case["width"].clone();
        request["height"] = case["height"].clone();
        let admission = super::validation::validate_request(&request.to_string());
        if case["accept"] == true {
            assert!(admission.is_ok(), "{case}");
        } else {
            assert_eq!(admission.err().as_deref(), Some("Image extent exceeds the pixel budget"), "{case}");
        }
    }
}

#[test]
fn svg_drawing_layers_and_line_options_match_neutral_fixture() {
    let _store = mesh_store();
    let fixture = fixture();
    for (index, case) in fixture["drawingCases"].as_array().unwrap().iter().enumerate() {
        let mut request: serde_json::Value = serde_json::from_str(&request(&fixture)).unwrap();
        request["drawing"] = case["drawing"].clone();
        if case["background"].is_string() { request["background"] = case["background"].clone(); }
        let markup = render(&request.to_string(), asset(0x5356_4710 + index as u64, &fixture));
        let expected = case["groups"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(parse(&markup).groups, expected, "{}", case["name"]);
        if let Some(opacity) = case["backgroundOpacity"].as_str() {
            assert!(markup.contains(&format!("fill=\"rgb(16,32,48)\" fill-opacity=\"{opacity}\"")), "{}: {markup}", case["name"]);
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
    }
}

#[test]
fn svg_export_projects_trimmed_and_depth_bowed_edges_on_their_own_layers() {
    let _store = mesh_store();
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
            let mut fixture = fixture.clone();
            if reference.get("source").is_some() {
                fixture["geometry"]["edges"] = serde_json::json!([]);
            }
            let render_layers = |visible, hidden| {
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
                parse(&render(&request.to_string(), asset))
            };
            let full = render_layers(true, true);
            let visible_only = render_layers(true, false);
            let hidden_only = render_layers(false, true);
            let group = |drawn: &Drawn, id: &str| drawn.paths.iter().filter(|path| path.group == id).flat_map(|path| path.subpaths.clone()).collect::<Vec<_>>();
            assert_eq!(group(&full, "visible-lines"), group(&visible_only, "visible-lines"), "{case}");
            assert_eq!(group(&full, "hidden-lines"), group(&hidden_only, "hidden-lines"), "{case}");
            assert!(!visible_only.groups.contains(&"hidden-lines".to_owned()));
            assert!(!hidden_only.groups.contains(&"visible-lines".to_owned()));
            assert!(full.paths.iter().any(|path| path.group == "hidden-lines" && path.style.contains("stroke-dasharray:")), "{case}");
            for (id, expected) in [("visible-lines", reference["visibleEnd"].as_f64().unwrap()), ("hidden-lines", reference["hiddenEnd"].as_f64().unwrap())] {
                let (min, max) = group(&full, id).into_iter().flat_map(|(points, _)| points).filter(|point| point[1].abs() < 0.001)
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), point| (min.min(point[0]), max.max(point[0])));
                assert!((min + expected).abs() < 0.02 && (max - expected).abs() < 0.02, "{case} {id}: {min}..{max}, expected ±{expected}");
            }
        }
    }
}

#[test]
fn svg_export_projects_wire_geometry_without_a_triangle_primitive() {
    let _store = mesh_store();
    let mut fixture = fixture();
    let projection = &fixture["projectionCases"];
    let positions = fixture_vec3(&projection["positions"]).into_iter().map(|[x, y, z]| [x, -z, y]).collect::<Vec<_>>();
    let camera = projection["camera"].clone();
    let end = projection["wire"]["visibleEnd"].as_f64().unwrap();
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
            let drawn = parse(&render(&request.to_string(), asset(generation, &fixture)));
            assert_eq!(drawn.groups, ["visible-lines"]);
            let visible = drawn.paths[0].subpaths.clone();
            if !fit {
                assert_eq!(visible, vec![(vec![[-end, 0.0], [end, 0.0]], false)]);
            }
            if let Some(baseline) = &baseline {
                assert_eq!(&visible, baseline, "fit={fit}, offset={offset}");
            } else {
                baseline = Some(visible);
            }
        }
    }
}

fn facet(positions: serde_json::Value, colors: Option<serde_json::Value>) -> serde_json::Value {
    let mut part = serde_json::json!({"layer": "", "color": "#ffffff", "opacity": 1, "doubleSided": false, "positions": positions, "indices": [0, 1, 2]});
    if let Some(colors) = colors {
        part["colors"] = colors;
    }
    serde_json::json!({"primitives": [part]})
}

fn facet_request(drawing: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"assetUrl": "facet.glb", "format": "svg", "width": 120, "height": 80, "camera": {"projection": "orthographic", "position": [0, 0, 10], "target": [0, 0, 0], "up": [0, 1, 0], "zoom": 1}, "drawing": drawing})
}

#[test]
fn layer_opacity_multiplies_material_alpha_and_validates_the_domain() {
    let _store = mesh_store();
    let mut mesh = facet(serde_json::json!([[-30, -20, 0], [30, -20, 0], [0, 20, 0]]), None);
    mesh["primitives"][0]["layer"] = serde_json::json!("Walls");
    mesh["primitives"][0]["opacity"] = serde_json::json!(0.5);
    let request = facet_request(serde_json::json!({"layerMappings": [{"source": "Walls", "opacity": 0.5}]}));
    let markup = render(&request.to_string(), mesh_asset(0x434c_4705, &mesh, 0));
    assert!(markup.contains("fill-opacity:0.25"), "{markup}");
    let zero = facet_request(serde_json::json!({"layerMappings": [{"source": "Walls", "opacity": 0}]}));
    let zero = parse(&render(&zero.to_string(), mesh_asset(0x434c_4706, &mesh, 0)));
    assert!(zero.paths.iter().any(|path| path.group == "visible-lines"));
    for value in [-0.001, 1.001] {
        let invalid = facet_request(serde_json::json!({"layerMappings": [{"source": "Walls", "opacity": value}]}));
        assert!(super::validation::validate_request(&invalid.to_string()).is_err());
    }
}

#[test]
fn a_facet_takes_the_mean_of_its_vertex_colours() {
    let _store = mesh_store();
    let colors = serde_json::json!([[1, 0, 0, 1], [0, 1, 0, 1], [0, 0, 1, 1]]);
    let mesh = facet(serde_json::json!([[-30, -20, 0], [30, -20, 0], [0, 20, 0]]), Some(colors));
    let markup = render(&facet_request(serde_json::json!({"fillStyle": "flat", "visibleLines": false})).to_string(), mesh_asset(0x434c_4701, &mesh, 0));
    assert!(markup.contains("fill:rgb(156,156,156);"), "{markup}");
}

#[test]
fn a_non_uniform_scale_shades_like_the_scaled_geometry() {
    let _store = mesh_store();
    let tilted = |depth: f64| facet(serde_json::json!([[-30, -20, -depth], [30, -20, depth], [0, 20, 0]]), None);
    let mut request = facet_request(serde_json::json!({"visibleLines": false}));
    request["lights"] = serde_json::json!({"ambientIntensity": 0.2, "sunIntensity": 0.8, "sunAzimuth": 0, "sunElevation": 90});
    let expected = render(&request.to_string(), mesh_asset(0x434c_4702, &tilted(30.0), 0));
    request["transform"] = serde_json::json!({"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 3]});
    assert_eq!(render(&request.to_string(), mesh_asset(0x434c_4703, &tilted(10.0), 0)), expected);
}

#[test]
fn touching_node_instances_keep_their_contact_line() {
    let _store = mesh_store();
    let drawn = |nodes: Vec<u16>| {
        let part = |left: f64| serde_json::json!({ "positions": [[left, 0.0, 0.0], [left + 1.0, 0.0, 0.0], [left + 1.0, 1.0, 0.0], [left, 1.0, 0.0]], "indices": [0, 1, 2, 0, 2, 3], "color": "#808080", "opacity": 1.0, "doubleSided": false, "layer": "" });
        let mut asset = mesh_asset(903, &serde_json::json!({ "primitives": [part(-1.0), part(0.0)] }), 0);
        asset.appearance.retain_source_layers(World3dSourceLayers { names: vec![String::new()], primitives: vec![0, 0], nodes, edges: Vec::new() });
        let request = serde_json::json!({ "assetUrl": "fixture.glb", "format": "svg", "width": 200, "height": 200, "camera": { "projection": "orthographic", "position": [0, 0, 5], "target": [0, 0, 0], "up": [0, 1, 0], "zoom": 50 }, "drawing": { "background": false, "fill": false, "outlineLines": false } });
        parse(&render(&request.to_string(), asset)).paths.iter().map(length).sum::<f64>()
    };
    close_to(drawn(vec![0, 0]), 300.0, "one instance");
    close_to(drawn(vec![0, 1]), 350.0, "two instances");
}

#[test]
fn analytic_edges_keep_their_source_layer() {
    let _store = mesh_store();
    let mesh = facet(serde_json::json!([[-30, -20, 0], [30, -20, 0], [0, 20, 0]]), None);
    let mut asset = mesh_asset(0x434c_4704, &mesh, 0);
    let source = serde_json::json!({"version": 1, "edges": [{"id": "sill", "layer": "Walls", "curve": {"kind": "line", "origin": [-30, 0, 20], "direction": [60, 0, 0], "range": [0, 1]}}]});
    asset.appearance.retain_projected_curve_source(serde_json::to_vec(&source).unwrap());
    let drawn = parse(&render(&facet_request(serde_json::json!({"layerMappings": [{"source": "Walls", "target": "Cut", "color": "#ff0000"}]})).to_string(), asset));
    let line = drawn.paths.iter().find(|path| path.group == "visible-lines").expect("analytic line");
    assert_eq!((line.layer.as_str(), line.subpaths.clone()), ("Cut", vec![(vec![[-30.0, 20.0], [30.0, 20.0]], false)]));
    assert!(line.style.contains("stroke:rgb(255,0,0);"), "{}", line.style);
}

fn box_field(side: u32, relief: f64) -> serde_json::Value {
    let primitives: Vec<_> = (0..side * side).map(|index| {
        let (column, row) = (f64::from(index % side), f64::from(index / side));
        let step = 6.0 / f64::from(side);
        let low = [column * step - 3.0, row * step - 3.0, 0.0];
        let high = [low[0] + step * 0.7, low[1] + step * 0.7, step * relief * (0.2 + 0.8 * f64::from(index * 7 % 11) / 11.0)];
        let positions: Vec<[f64; 3]> = (0..8).map(|corner| std::array::from_fn(|axis| if corner >> axis & 1 == 0 { low[axis] } else { high[axis] })).collect();
        let indices: Vec<u32> = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|&[a, b, c, d]| [a, b, c, a, c, d]).collect();
        serde_json::json!({"layer": "", "color": "#8090a0", "opacity": 1, "doubleSided": false, "positions": positions, "indices": indices})
    }).collect();
    serde_json::json!({"primitives": primitives})
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture in an optimized build"]
fn benchmark_clean_drawing() {
    let _store = mesh_store();
    let sphere = |segments: u32, rings: u32| serde_json::json!({"generator": "uvSphere", "segments": segments, "rings": rings, "radius": 2.5, "color": "#8090a0"});
    let scenes = [("sphere 10k", sphere(71, 71)), ("sphere 100k", sphere(224, 224)), ("city 10k", box_field(29, 1.5)), ("city 100k", box_field(91, 1.5)), ("pins 10k", box_field(29, 4.8)), ("pins 100k", box_field(91, 15.0))];
    let only = std::env::var("CLEAN_DRAWING_SCENE").ok();
    for (index, (name, mesh)) in scenes.iter().enumerate().filter(|(_, (name, _))| only.as_deref().is_none_or(|only| *name == only)) {
        for style in ["flat", "shaded"] {
            let request = serde_json::json!({
                "assetUrl": "bench.glb", "format": "svg", "width": 1600, "height": 1200,
                "camera": {"projection": "perspective", "position": [6, -7, 5], "target": [0, 0, 0], "up": [0, 0, 1], "fov": 45},
                "lights": {"ambientIntensity": 0.3, "sunIntensity": 0.8, "sunAzimuth": -60, "sunElevation": 40},
                "drawing": {"fillStyle": style, "hiddenLines": false, "outlineLines": true},
            });
            let mut moved = request.clone();
            moved["camera"]["position"] = serde_json::json!([5, -8, 4]);
            let run = |export: &mut IconSvgExport| {
                let start = std::time::Instant::now();
                let (mut longest, mut slices) = (std::time::Duration::ZERO, 0);
                let mut phases = [std::time::Duration::ZERO; 9];
                loop {
                    let phase = export.progress().0 as usize;
                    let slice = std::time::Instant::now();
                    let done = export.advance().expect("benchmark step");
                    longest = longest.max(slice.elapsed());
                    phases[phase] += slice.elapsed();
                    slices += 1;
                    if done {
                        break;
                    }
                }
                let millis: Vec<u128> = phases.iter().map(std::time::Duration::as_millis).collect();
                (start.elapsed(), longest, slices, export.take_svg().expect("markup").len(), millis)
            };
            let mut first = IconSvgExport::new(&request.to_string(), mesh_asset(0x434c_5000 + index as u64 * 4 + u64::from(style == "flat"), mesh, 0)).expect("export");
            let fresh = run(&mut first);
            let model = first.take_model().expect("model");
            retire(&mut first);
            let triangles = model.triangle_count();
            let mut again = IconSvgExport::with_model(&moved.to_string(), model).expect("export");
            let reused = run(&mut again);
            retire(&mut again);
            println!("{name} {style} triangles={triangles}");
            for (label, (total, longest, slices, bytes, millis)) in [("new", fresh), ("camera", reused)] {
                println!("  {label}: {total:?}, {slices} slices, longest {longest:?}, {bytes} bytes, ms per phase (extract,retire,weld,cut,intersect,unite,draw,plan,write) {millis:?}");
            }
        }
    }
}

#[test]
fn frame_a_rotated_model_by_its_exact_vertex_bounds() {
    let _store = mesh_store();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/🖼️icon-render-camera/🔣️.json")).expect("camera fixture");
    let rotated: Vec<_> = fixture["cases"].as_array().expect("cases").iter().filter(|case| case["model"]["vertices"].is_array()).collect();
    assert_eq!(rotated.len(), 2);
    for (index, case) in rotated.into_iter().enumerate() {
        let indices = [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 1, 2, 6, 1, 6, 5, 2, 3, 7, 2, 7, 6, 3, 0, 4, 3, 4, 7];
        let mesh = serde_json::json!({"primitives": [{"layer": "", "color": "#8090a0", "opacity": 1, "doubleSided": false, "positions": case["model"]["vertices"], "indices": indices.to_vec()}]});
        let mut request = case["request"].clone();
        request["format"] = "svg".into();
        let mut export = IconSvgExport::new(&request.to_string(), mesh_asset(0x5246_0000 + index as u64, &mesh, 0)).expect("export");
        while !export.advance().expect("step") {}
        let pose = export.fitted_camera().expect("camera");
        let expected = &case["expected"];
        for (actual, field) in [(pose.position, "position"), (pose.target, "target")] {
            for axis in 0..3 {
                assert!((actual[axis] - expected[field][axis].as_f64().expect("value")).abs() < 1e-5, "{} {field}[{axis}] {}", case["id"], actual[axis]);
            }
        }
        if pose.parallel {
            assert!((pose.zoom - expected["zoom"].as_f64().expect("zoom")).abs() < 1e-5, "{} zoom {}", case["id"], pose.zoom);
        }
        retire(&mut export);
    }
}

#[test]
fn icon_assembly_contract_is_admitted_but_not_silently_rendered_as_one_asset() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    for (index, case) in fixture["assemblyCases"].as_array().unwrap().iter().enumerate() {
        let mut request = serde_json::json!({"format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
        request.as_object_mut().unwrap().extend(case["input"].as_object().unwrap().clone());
        let text = request.to_string();
        let admission = super::validation::validate_request(&text);
        assert_eq!(admission.is_ok(), case["accept"].as_bool().unwrap(), "assembly case {index}");
        if admission.is_ok() {
            assert_eq!(super::parse_request(&text).err().as_deref(), Some("native icon assemblies are not yet supported"));
        }
    }
}

#[test]
fn assembly_bake_keeps_order_identity_and_owned_geometry() {
    let _store = mesh_store();
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    let cases = vectors["assemblyCases"].as_array().unwrap();
    let source = |id| cases.iter().flat_map(|case| case["input"]["sources"].as_array().into_iter().flatten()).find(|source| source["id"] == id).unwrap().clone();
    let one: super::request::IconRenderSourceFields = serde_json::from_value(source("one")).unwrap();
    let placed: super::request::IconRenderSourceFields = serde_json::from_value(source("placed")).unwrap();
    let fixture = fixture();
    let curve = serde_json::json!({"version":1,"edges":[{"id":"shared-edge","layer":"Trim","curve":{"kind":"line","origin":[0,0,0],"direction":[1,0,0],"range":[0,1]}}]});
    let input = |source, generation| {
        let mut asset = asset(generation, &fixture);
        asset.appearance.retain_projected_curve_source(serde_json::to_vec(&curve).unwrap());
        super::IconSvgAssemblyInput { source, asset }
    };
    let mut bake = match super::IconSvgAssemblyBake::new(vec![input(one, 0x5341_0001), input(placed, 0x5341_0002)]) { Ok(bake) => bake, Err(_) => panic!("assembly refused") };
    let mut previous = 0;
    for _ in 0..1_000_000 {
        let done = bake.step().expect("bounded extraction");
        let (completed, total) = bake.progress();
        assert_eq!(total, 2);
        assert!(completed >= previous && completed <= total);
        previous = completed;
        if done { break }
    }
    assert_eq!(bake.progress(), (2, 2));
    let mut assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("assembly unfinished") };
    assert_eq!(assembly.sources.iter().map(|part| part.source.id.as_str()).collect::<Vec<_>>(), ["one", "placed"]);
    assert_eq!(assembly.sources[0].source.opacity, Some(0.25));
    assert_eq!(assembly.sources[1].source.opacity, Some(0.5));
    assert_eq!(assembly.sources[1].source.transform.unwrap().position, [10.0, 0.0, 0.0]);
    let bounds = super::request::icon_render_assembly_bounds(assembly.sources.iter().map(|part| (part.source.transform, part.model.bounds))).unwrap();
    assert_eq!(assembly.bounds, bounds);
    for part in &assembly.sources { assert_eq!(part.world_bounds, super::request::icon_render_transform_bounds(part.source.transform, part.model.bounds)); }
    assert!(assembly.sources.iter().all(|part| part.model.triangle_count() > 0 && part.model.curves.len() == 1 && part.model.curves[0].0.id == "shared-edge" && part.model.layers[part.model.curves[0].1 as usize] == "Trim"));
    while !assembly.close_step() {}
    assert!(assembly.sources.is_empty());
}

#[test]
fn assembly_bake_rejects_duplicate_ids_and_retires_cancelled_inputs() {
    let _store = mesh_store();
    let fixture = fixture();
    let source = || serde_json::from_value::<super::request::IconRenderSourceFields>(serde_json::json!({"id":"same", "assetUrl":"/same.glb"})).unwrap();
    let inputs = vec![super::IconSvgAssemblyInput { source: source(), asset: asset(0x5341_0010, &fixture) }, super::IconSvgAssemblyInput { source: source(), asset: asset(0x5341_0011, &fixture) }];
    let mut rejected = match super::IconSvgAssemblyBake::new(inputs) { Ok(_) => panic!("duplicate source admitted"), Err(rejected) => rejected };
    assert_eq!(rejected.fault, "icon source IDs must be unique");
    while !rejected.close_step() {}
    assert!(rejected.sources.is_empty());
    let source = |id| serde_json::from_value::<super::request::IconRenderSourceFields>(serde_json::json!({"id":id, "assetUrl":"/one.glb"})).unwrap();
    let inputs = vec![super::IconSvgAssemblyInput { source: source("one"), asset: asset(0x5341_0012, &fixture) }, super::IconSvgAssemblyInput { source: source("two"), asset: asset(0x5341_0013, &fixture) }];
    let mut bake = match super::IconSvgAssemblyBake::new(inputs) { Ok(bake) => bake, Err(_) => panic!("source refused") };
    assert!(!bake.step().unwrap());
    let mut bake = match bake.finish() { Ok(_) => panic!("unfinished work taken"), Err(bake) => bake };
    while !bake.close_step() {}
    assert!(bake.terminal_is_empty());
    assert!(bake.step().is_err());
    let empty = match super::IconSvgAssemblyBake::new(Vec::new()) { Ok(bake) => bake, Err(_) => panic!("empty assembly refused") };
    assert!(match empty.finish() { Ok(assembly) => assembly.sources.is_empty(), Err(_) => false });
}

#[test]
fn assembly_sources_share_one_svg_projection_and_keep_opacity() {
    let _store = mesh_store();
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    let cases = vectors["assemblyCases"].as_array().unwrap();
    let source = |id| cases.iter().flat_map(|case| case["input"]["sources"].as_array().into_iter().flatten()).find(|source| source["id"] == id).unwrap().clone();
    let sources = vec![source("one"), source("placed")];
    let mut geometry = fixture();
    geometry["geometry"] = serde_json::json!({"positions":[[-1,0,-1],[1,0,-1],[0,0,1]],"normals":[[0,-1,0],[0,-1,0],[0,-1,0]],"indices":[0,1,2]});
    let inputs = sources.iter().enumerate().map(|(index, source)| {
        let mut asset = asset(0x5341_0100 + index as u64, &geometry);
        let curve = serde_json::json!({"version":1,"edges":[{"id":"shared-edge","layer":"Trim","curve":{"kind":"line","origin":[0,0,0],"direction":[1,0,0],"range":[0,1]}}]});
        asset.appearance.retain_projected_curve_source(serde_json::to_vec(&curve).unwrap());
        super::IconSvgAssemblyInput { source: serde_json::from_value(source.clone()).unwrap(), asset }
    }).collect();
    let mut bake = match super::IconSvgAssemblyBake::new(inputs) { Ok(bake) => bake, Err(_) => panic!("assembly refused") };
    while !bake.step().unwrap() {}
    let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("assembly unfinished") };
    let request = serde_json::json!({"sources":sources, "format":"svg", "width":256, "height":256, "fit":{"enabled":true,"padding":1.25}, "camera":{"position":[0,-10,0], "target":[0,0,0], "zoom":1}, "drawing":{"fillStyle":"flat", "visibleLines":false, "intersectionLines":false}});
    let mut export = super::IconSvgExport::with_assembly(&request.to_string(), assembly).unwrap();
    let (markup, _) = drive(&mut export);
    assert!(markup.contains("fill-opacity:0.25"), "{markup}");
    assert!(markup.contains("fill-opacity:0.5"), "{markup}");
    let mut model = export.take_model().unwrap();
    assert_eq!(model.sources.iter().map(|source| source.id.as_str()).collect::<Vec<_>>(), ["one", "placed"]);
    assert_eq!(model.primitives.iter().map(|primitive| primitive.source).collect::<Vec<_>>(), [Some(0), Some(1)]);
    assert_ne!(model.primitives[0].node, model.primitives[1].node);
    assert_eq!(model.curves.len(), 2);
    assert_ne!(model.curves[0].0.id, model.curves[1].0.id);
    let origin = model.origin.unwrap();
    for (index, expected) in [0.0, 10.0].into_iter().enumerate() {
        let point = model.curves[index].0.curve.evaluate(0.0).unwrap();
        assert!((point[0] + origin[0] - expected).abs() < 1e-6);
    }
    while !model.close_step() {}
    retire(&mut export);
}

#[test]
fn assembly_svg_refuses_mismatched_custody_and_retires_it() {
    let _store = mesh_store();
    let fixture = fixture();
    let source: super::request::IconRenderSourceFields = serde_json::from_value(serde_json::json!({"id":"one", "assetUrl":"/one.glb"})).unwrap();
    let mut bake = match super::IconSvgAssemblyBake::new(vec![super::IconSvgAssemblyInput { source, asset: asset(0x5341_0110, &fixture) }]) { Ok(bake) => bake, Err(_) => panic!("source refused") };
    while !bake.step().unwrap() {}
    let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("assembly unfinished") };
    let request = serde_json::json!({"sources":[{"id":"other", "assetUrl":"/one.glb"}], "format":"svg", "width":256, "height":256, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
    let mut rejected = match super::IconSvgExport::with_assembly(&request.to_string(), assembly) { Ok(_) => panic!("mismatched custody accepted"), Err(rejected) => rejected };
    assert_eq!(rejected.fault(), "icon SVG assembly does not match its request");
    while !rejected.close_step() {}
    assert!(rejected.terminal_is_empty());
}

#[test]
fn empty_assembly_produces_a_valid_blank_svg() {
    let bake = match super::IconSvgAssemblyBake::new(Vec::new()) { Ok(bake) => bake, Err(_) => panic!("empty assembly refused") };
    let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("empty assembly unfinished") };
    let request = serde_json::json!({"sources":[], "format":"svg", "width":64, "height":64, "camera":{"position":[0,-10,0], "target":[0,0,0]}, "drawing":{"background":false}});
    let mut export = super::IconSvgExport::with_assembly(&request.to_string(), assembly).unwrap();
    let (markup, _) = drive(&mut export);
    assert!(markup.contains("<svg") && !markup.contains("<path"), "{markup}");
    retire(&mut export);
}

#[test]
fn transparent_assembly_source_keeps_visible_linework() {
    let _store = mesh_store();
    let mut geometry = fixture();
    geometry["geometry"] = serde_json::json!({"positions":[[-1,0,-1],[1,0,-1],[0,0,1]],"normals":[[0,-1,0],[0,-1,0],[0,-1,0]],"indices":[0,1,2]});
    let source = serde_json::json!({"id":"zero", "assetUrl":"/zero.glb", "opacity":0});
    let input = super::IconSvgAssemblyInput { source: serde_json::from_value(source.clone()).unwrap(), asset: asset(0x5341_0120, &geometry) };
    let mut bake = match super::IconSvgAssemblyBake::new(vec![input]) { Ok(bake) => bake, Err(_) => panic!("source refused") };
    while !bake.step().unwrap() {}
    let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("assembly unfinished") };
    let request = serde_json::json!({"sources":[source], "format":"svg", "width":128, "height":128, "fit":{"enabled":true}, "camera":{"position":[0,-10,0], "target":[0,0,0]}, "drawing":{"fill":false, "visibleLines":true}});
    let mut export = super::IconSvgExport::with_assembly(&request.to_string(), assembly).unwrap();
    let (markup, _) = drive(&mut export);
    assert!(parse(&markup).groups.contains(&"visible-lines".to_owned()), "{markup}");
    retire(&mut export);
}

#[test]
fn assembly_svg_refuses_cutters_until_boolean_is_connected() {
    let _store = mesh_store();
    let fixture = fixture();
    let source = serde_json::json!({"id":"knife", "assetUrl":"/knife.glb", "role":"cutter"});
    let input = super::IconSvgAssemblyInput { source: serde_json::from_value(source.clone()).unwrap(), asset: asset(0x5341_0130, &fixture) };
    let mut bake = match super::IconSvgAssemblyBake::new(vec![input]) { Ok(bake) => bake, Err(_) => panic!("source refused") };
    while !bake.step().unwrap() {}
    let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("assembly unfinished") };
    let request = serde_json::json!({"sources":[source], "format":"svg", "width":64, "height":64, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
    let mut rejected = match super::IconSvgExport::with_assembly(&request.to_string(), assembly) { Ok(_) => panic!("unapplied cutter accepted"), Err(rejected) => rejected };
    assert_eq!(rejected.fault(), "native icon cutters are not yet supported");
    while !rejected.close_step() {}
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn assembly_lane_authority_charges_and_retires_under_a_small_plan() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let _store = mesh_store();
    let mut geometry = fixture();
    let mut positions = vec![[0.0f32; 3]; 3_000];
    positions[0] = [-1.0, 0.0, -1.0];
    positions[1] = [1.0, 0.0, -1.0];
    positions[1365] = [0.0, 0.0, 1.0];
    geometry["geometry"] = serde_json::json!({"positions":positions,"normals":vec![[0.0,-1.0,0.0];3_000],"indices":[0u32,1,1365].repeat(300)});
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    let source_value = vectors["assemblyCases"].as_array().unwrap().iter().flat_map(|case| case["input"]["sources"].as_array().into_iter().flatten()).find(|source| source["id"] == "one").unwrap().clone();
    let source = || serde_json::from_value(source_value.clone()).unwrap();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 64 };
    for (run, cancel, late) in [(0u64, false, false), (1, true, false), (2, true, true)] {
        let input = super::IconSvgAssemblyInput { source: source(), asset: asset(0x5341_1000 + run, &geometry) };
        let mut bake = match super::IconSvgAssemblyBake::new_with_extraction_authority(vec![input]) { Ok(bake) => bake, Err(_) => panic!("source refused") };
        let mut wallet = AuthoringWallet::new(stock, 1<<24);
        let mut allocated = 0;
        let mut released = 0;
        let mut denied = false;
        let mut release_denied = false;
        let mut triangle_denied = false;
        let mut closing = false;
        let mut complete = false;
        for _ in 0..100_000 {
            let demand = bake.extraction_demand().unwrap();
            if !denied && demand.capacity_bytes > 0 {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert!(!wallet.run(grant, 1, |effect| bake.step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(bake.take_extraction_receipt(), Default::default());
                denied = true;
            }
            let triangle_page = 256 * std::mem::size_of::<super::model::Triangle>();
            if !closing && !triangle_denied && demand.capacity_bytes == triangle_page {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert!(!wallet.run(grant, 1, |effect| bake.step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(bake.take_extraction_receipt(), Default::default());
                triangle_denied = true;
            }
            if closing && !release_denied && demand.release_bytes > 0 {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert!(!wallet.run(grant, 1, |effect| bake.close_step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(bake.take_extraction_receipt(), Default::default());
                release_denied = true;
            }
            assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384);
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let done = if closing {
                wallet.run(grant, 1, |effect| bake.close_step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap()
            } else {
                wallet.run(grant, 1, |effect| bake.step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap()
            };
            let receipt = bake.take_extraction_receipt();
            assert!(receipt.fits(grant));
            allocated += receipt.retained_capacity_bytes;
            released += receipt.released_bytes;
            let reserved_triangle_page = demand.capacity_bytes == triangle_page && receipt.retained_capacity_bytes == triangle_page;
            wallet.post(receipt).unwrap();
            if cancel && !closing && ((!late && allocated > 0) || (late && reserved_triangle_page)) { bake.begin_extraction_close().unwrap(); closing = true; }
            if done { complete = true; break }
        }
        assert!(complete && denied && allocated > 0);
        if !cancel || late { assert!(triangle_denied); }
        if cancel { assert!(release_denied && bake.terminal_is_empty()); }
        else {
            let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("bake unfinished") };
            assert_eq!(assembly.sources[0].model.triangle_count(), 300);
            assert_eq!(assembly.sources[0].model.triangle(256).unwrap().points, [[-1.0,0.0,-1.0],[1.0,0.0,-1.0],[0.0,0.0,1.0]]);
            assert!(allocated > 2 * 16_384);
            let request = serde_json::json!({"sources":[source_value.clone()], "format":"svg", "width":64, "height":64, "camera":{"position":[0,-10,0], "target":[0,0,0]}});
            let mut rejected = match super::IconSvgExport::with_assembly(&request.to_string(), assembly) { Ok(_) => panic!("unfunded merge admitted"), Err(rejected) => rejected };
            assert_eq!(rejected.fault(), "icon SVG funded triangle merge is not yet supported");
            let assembly = rejected.take_assembly().unwrap();
            assert!(rejected.close_step());
            let mut merge = match super::IconSvgFundedAssemblyMerge::new(assembly) { Ok(merge) => merge, Err(_) => panic!("funded merge refused") };
            let mut merged = false;
            for _ in 0..100_000 {
                let demand = merge.demand().unwrap();
                assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384);
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let done = wallet.run(grant, 1, |effect| merge.step(effect)).unwrap().unwrap().output.unwrap();
                let receipt = merge.take_receipt();
                assert!(receipt.fits(grant));
                allocated += receipt.retained_capacity_bytes;
                released += receipt.released_bytes;
                wallet.post(receipt).unwrap();
                if done { merged = true; break }
            }
            assert!(merged);
            let mut model = match merge.finish() { Ok(model) => model, Err(_) => panic!("funded merge unfinished") };
            assert_eq!(model.source_triangle_range(0), Some(0..300));
            assert_eq!(model.triangle_count(), 300);
            assert_eq!(model.triangle(256).unwrap().points, [[-1.0,0.0,-1.0],[1.0,0.0,-1.0],[0.0,0.0,1.0]]);
            assert_eq!(model.primitives[model.triangle(256).unwrap().primitive as usize].source, Some(0));
            assert_eq!(model.primitives[0].opacity, 0.25);
            for _ in 0..100_000 {
                let demand = model.triangle_retirement_demand();
                assert!(demand.release_bytes <= 16_384);
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let (done, receipt) = wallet.run(grant, 1, |effect| model.close_step_with_triangle_authority(effect)).unwrap().unwrap().output.unwrap();
                assert!(receipt.fits(grant));
                released += receipt.released_bytes;
                wallet.post(receipt).unwrap();
                if done { break }
            }
            assert!(model.terminal_is_empty());
        }
        assert_eq!(allocated, released);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn funded_assembly_merge_preserves_source_ranges_and_cancels_with_custody() {
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let _store = mesh_store();
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚚️request/🔣️.json")).unwrap();
    let source = |id| vectors["assemblyCases"].as_array().unwrap().iter().flat_map(|case| case["input"]["sources"].as_array().into_iter().flatten()).find(|source| source["id"] == id).unwrap().clone();
    let sources = [source("one"), source("placed")];
    let mut geometry = fixture();
    geometry["geometry"] = serde_json::json!({"positions":[[-1,0,-1],[1,0,-1],[0,0,1]],"normals":[[0,-1,0],[0,-1,0],[0,-1,0]],"indices":[0,1,2]});
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 64 };
    for (run, cancel) in [(0u64, false), (1, true)] {
        let inputs = sources.iter().enumerate().map(|(index, source)| super::IconSvgAssemblyInput { source: serde_json::from_value(source.clone()).unwrap(), asset: asset(0x5341_2000 + run * 2 + index as u64, &geometry) }).collect();
        let mut wallet = AuthoringWallet::new(stock, 1<<24);
        let mut allocated = 0;
        let mut released = 0;
        let mut bake = match super::IconSvgAssemblyBake::new_with_extraction_authority(inputs) { Ok(bake) => bake, Err(_) => panic!("source refused") };
        let mut baked = false;
        for _ in 0..100_000 {
            let demand = bake.extraction_demand().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let done = wallet.run(grant, 1, |effect| bake.step_with_extraction_authority(effect)).unwrap().unwrap().output.unwrap();
            let receipt = bake.take_extraction_receipt();
            assert!(receipt.fits(grant));
            allocated += receipt.retained_capacity_bytes;
            released += receipt.released_bytes;
            wallet.post(receipt).unwrap();
            if done { baked = true; break }
        }
        assert!(baked);
        let assembly = match bake.finish() { Ok(assembly) => assembly, Err(_) => panic!("bake unfinished") };
        let mut merge = match super::IconSvgFundedAssemblyMerge::new(assembly) { Ok(merge) => merge, Err(_) => panic!("funded merge refused") };
        let mut closing = false;
        let mut done = false;
        let mut allocation_denied = false;
        let mut release_denied = false;
        for _ in 0..100_000 {
            let demand = merge.demand().unwrap();
            assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384);
            if !allocation_denied && demand.capacity_bytes > 0 {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert!(!wallet.run(grant, 1, |effect| merge.step(effect)).unwrap().unwrap().output.unwrap());
                assert_eq!(merge.take_receipt(), Default::default());
                allocation_denied = true;
            }
            if !release_denied && demand.release_bytes > 0 {
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                let finished = if closing { wallet.run(grant, 1, |effect| merge.close_step(effect)).unwrap().unwrap().output.unwrap() } else { wallet.run(grant, 1, |effect| merge.step(effect)).unwrap().unwrap().output.unwrap() };
                assert!(!finished);
                assert_eq!(merge.take_receipt(), Default::default());
                release_denied = true;
            }
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let finished = if closing { wallet.run(grant, 1, |effect| merge.close_step(effect)).unwrap().unwrap().output.unwrap() } else { wallet.run(grant, 1, |effect| merge.step(effect)).unwrap().unwrap().output.unwrap() };
            let receipt = merge.take_receipt();
            assert!(receipt.fits(grant));
            allocated += receipt.retained_capacity_bytes;
            released += receipt.released_bytes;
            let copied_triangle = receipt.copied_bytes == std::mem::size_of::<super::model::Triangle>();
            wallet.post(receipt).unwrap();
            if cancel && !closing && copied_triangle { merge.begin_close(); closing = true; }
            if finished { done = true; break }
        }
        assert!(done && allocation_denied && release_denied);
        if !cancel {
            let mut model = match merge.finish() { Ok(model) => model, Err(_) => panic!("funded merge unfinished") };
            assert_eq!(model.source_triangle_range(0), Some(0..1));
            assert_eq!(model.source_triangle_range(1), Some(1..2));
            assert_eq!(model.triangle_count(), 2);
            let origin = model.origin.unwrap();
            for (index, expected) in [(0, -1.0), (1, 8.0)] {
                let triangle = model.triangle(index).unwrap();
                assert!((f64::from(triangle.points[0][0]) + origin[0] - expected).abs() < 1e-5);
                assert_eq!(model.primitives[triangle.primitive as usize].source, Some(index as u16));
            }
            assert_eq!(model.primitives[0].opacity, 0.25);
            assert_eq!(model.primitives[1].opacity, 0.5);
            {
                let mut cursor = super::IconSvgProjectionCursor::new(&model).unwrap();
                assert_eq!(cursor.origin(), origin);
                let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                assert_eq!(wallet.run(denied, 1, |effect| cursor.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgProjectionRead::Working);
                assert_eq!(cursor.progress(), (0, 2));
                assert_eq!(cursor.take_receipt(), Default::default());
                let mut visited = Vec::new();
                let mut finished = false;
                for _ in 0..20 {
                    let demand = cursor.demand().unwrap();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    let event = wallet.run(grant, 1, |effect| cursor.step(effect)).unwrap().unwrap().output.unwrap();
                    if matches!(event, super::IconSvgProjectionRead::Triangle(_)) { assert!(cursor.demand().is_err()); }
                    let receipt = cursor.take_receipt();
                    assert!(receipt.fits(grant));
                    wallet.post(receipt).unwrap();
                    match event {
                        super::IconSvgProjectionRead::Triangle(triangle) => visited.push(triangle),
                        super::IconSvgProjectionRead::Done => { finished = true; break },
                        super::IconSvgProjectionRead::Working => {},
                        super::IconSvgProjectionRead::Cancelled => panic!("reader cancelled"),
                    }
                }
                assert!(finished && cursor.progress() == (2, 2));
                assert_eq!(visited.iter().map(|triangle| (triangle.source, triangle.material_source, triangle.source_face, triangle.model_face)).collect::<Vec<_>>(), [(0, 0, 0, 0), (1, 1, 0, 1)]);
                for (index, triangle) in visited.iter().enumerate() {
                    assert_eq!(triangle.points, model.triangle(index).unwrap().points);
                    assert_eq!(triangle.tint, model.triangle(index).unwrap().tint);
                    assert_eq!(model.primitives[triangle.primitive as usize].source, Some(index as u16));
                }
                let mut cancelled = super::IconSvgProjectionCursor::new(&model).unwrap();
                let demand = cancelled.demand().unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
                assert!(matches!(wallet.run(grant, 1, |effect| cancelled.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgProjectionRead::Triangle(_)));
                wallet.post(cancelled.take_receipt()).unwrap();
                cancelled.cancel();
                assert_eq!(wallet.run(grant, 1, |effect| cancelled.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgProjectionRead::Cancelled);
                assert_eq!(cancelled.progress(), (1, 2));
                assert_eq!(cancelled.take_receipt(), Default::default());
            }
            {
                for cancel_section in [false, true] {
                    let mut section = super::IconSvgFundedSection::new(&model, [0.0,0.0,0.0], [1.0,0.0,0.0]).unwrap();
                    let mut section_closing = false;
                    let mut section_done = false;
                    let mut output_reserved = false;
                    let mut copy_denied = false;
                    let mut release_denied = false;
                    for _ in 0..100_000 {
                        let demand = section.demand().unwrap();
                        assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384);
                        if !section_closing && !copy_denied && demand.copy_bytes > 0 {
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                            let progress = section.progress();
                            assert!(!wallet.run(grant, 1, |effect| section.step(effect)).unwrap().unwrap().output.unwrap());
                            assert_eq!(section.progress(), progress);
                            assert_eq!(section.take_receipt(), Default::default());
                            copy_denied = true;
                        }
                        if section_closing && !release_denied && demand.release_bytes > 0 {
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                            assert!(!wallet.run(grant, 1, |effect| section.close_step(effect)).unwrap().unwrap().output.unwrap());
                            assert_eq!(section.take_receipt(), Default::default());
                            release_denied = true;
                        }
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                        let done = if section_closing { wallet.run(grant, 1, |effect| section.close_step(effect)).unwrap().unwrap().output.unwrap() } else { wallet.run(grant, 1, |effect| section.step(effect)).unwrap().unwrap().output.unwrap() };
                        let receipt = section.take_receipt();
                        assert!(receipt.fits(grant));
                        allocated += receipt.retained_capacity_bytes;
                        released += receipt.released_bytes;
                        if receipt.retained_capacity_bytes == 64 * std::mem::size_of::<super::IconSvgSectionPiece>() { output_reserved = true; }
                        let appended = output_reserved && receipt.copied_bytes == std::mem::size_of::<super::IconSvgSectionPiece>();
                        wallet.post(receipt).unwrap();
                        if cancel_section && !section_closing && appended { section.begin_close(); section_closing = true; }
                        if done { section_done = true; break }
                    }
                    assert!(section_done && copy_denied);
                    if cancel_section { assert!(section_closing && release_denied && section.terminal_is_empty()); }
                    else {
                        let mut pieces = match section.finish() { Ok(pieces) => pieces, Err(_) => panic!("section unfinished") };
                        assert!(std::ptr::eq(pieces.model(), &model));
                        assert!(pieces.tolerance() > 0.0);
                        assert_eq!(pieces.len(), 2);
                        match pieces.get(0).unwrap() {
                            super::IconSvgSectionPiece::Kept { points, crossed, provenance } => {
                                assert!(*crossed);
                                assert_eq!((provenance.source, provenance.material_source, provenance.model_face), (0,0,0));
                                assert!(points.iter().all(|point| point[0] + origin[0] <= pieces.tolerance()));
                            }
                            _ => panic!("expected clipped triangle"),
                        }
                        match pieces.get(1).unwrap() {
                            super::IconSvgSectionPiece::Contour { points, provenance } => {
                                assert_eq!((provenance.source, provenance.material_source, provenance.model_face), (0,0,0));
                                assert!(points.iter().all(|point| (point[0] + origin[0]).abs() < 1e-10));
                            }
                            _ => panic!("expected cut contour"),
                        }
                        pieces.begin_close();
                        assert!(pieces.get(0).is_none());
                        for _ in 0..1_000 {
                            let demand = pieces.retirement_demand();
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                            let (done, receipt) = wallet.run(grant, 1, |effect| pieces.close_step(effect)).unwrap().unwrap().output.unwrap();
                            assert!(receipt.fits(grant)); released += receipt.released_bytes; wallet.post(receipt).unwrap();
                            if done { break }
                        }
                        assert!(pieces.is_empty());
                    }
                }
            }
            {
                let oracle: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎥️projection/🔣️.json")).unwrap();
                let camera = &oracle["perspective"];
                let request = serde_json::json!({"sources":sources,"format":"svg","width":camera["width"],"height":camera["height"],"camera":{"position":camera["position"],"target":camera["target"],"up":camera["up"],"fov":camera["fov"],"zoom":1,"projection":"perspective"}}).to_string();
                for cancel_projection in [false, true] {
                    let mut projection = super::IconSvgFundedProjection::new(&model, &request).unwrap();
                    let mut projection_closing = false;
                    let mut projection_done = false;
                    let mut output_reserved = false;
                    let mut copy_denied = false;
                    let mut release_denied = false;
                    for _ in 0..100_000 {
                        let demand = projection.demand().unwrap();
                        if !projection_closing && !copy_denied && demand.copy_bytes > 0 {
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                            let progress = projection.progress();
                            assert!(!wallet.run(grant, 1, |effect| projection.step(effect)).unwrap().unwrap().output.unwrap());
                            assert_eq!(projection.progress(), progress);
                            assert_eq!(projection.take_receipt(), Default::default());
                            copy_denied = true;
                        }
                        if projection_closing && !release_denied && demand.release_bytes > 0 {
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                            assert!(!wallet.run(grant, 1, |effect| projection.close_step(effect)).unwrap().unwrap().output.unwrap());
                            assert_eq!(projection.take_receipt(), Default::default());
                            release_denied = true;
                        }
                        assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384);
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                        let done = if projection_closing { wallet.run(grant, 1, |effect| projection.close_step(effect)).unwrap().unwrap().output.unwrap() } else { wallet.run(grant, 1, |effect| projection.step(effect)).unwrap().unwrap().output.unwrap() };
                        if !done && (demand.copy_bytes > 0 || demand.capacity_bytes > 0 || demand.release_bytes > 0) { assert!(projection.demand().is_err()); }
                        let receipt = projection.take_receipt();
                        assert!(receipt.fits(grant));
                        allocated += receipt.retained_capacity_bytes;
                        released += receipt.released_bytes;
                        if receipt.retained_capacity_bytes == 32 * std::mem::size_of::<super::IconSvgProjectedFace>() { output_reserved = true; }
                        let appended = output_reserved && receipt.copied_bytes == std::mem::size_of::<super::IconSvgProjectedFace>();
                        wallet.post(receipt).unwrap();
                        if cancel_projection && !projection_closing && appended { projection.begin_close(); projection_closing = true; }
                        if done { projection_done = true; break }
                    }
                    assert!(projection_done && copy_denied);
                    if cancel_projection { assert!(projection_closing && release_denied && projection.terminal_is_empty()); }
                    else {
                        let mut faces = match projection.finish() { Ok(faces) => faces, Err(_) => panic!("projection unfinished") };
                        assert!(std::ptr::eq(faces.model(), &model));
                        assert_eq!(faces.len(), 1);
                        let face = faces.get(0).unwrap();
                        assert_eq!((face.source, face.material_source, face.source_face, face.model_face), (0, 0, 0, 0));
                        assert_eq!(face.points().len(), 3);
                        for (index, point) in face.points().iter().enumerate() {
                            for axis in 0..3 { assert!((point[axis] - camera["screen"][index][axis].as_f64().unwrap()).abs() < 1e-8); }
                        }
                        assert!(super::IconSvgFundedDepth::new(&faces, [f64::NAN,0.0,0.0], super::IconSvgDepthPolicy::Geometry, None).is_err());
                        for (policy, excluded, z, expected) in [
                            (super::IconSvgDepthPolicy::Geometry, None, 0.99, true),
                            (super::IconSvgDepthPolicy::AuthoredOpaque, None, 0.99, false),
                            (super::IconSvgDepthPolicy::Geometry, Some(0), 0.99, false),
                            (super::IconSvgDepthPolicy::Geometry, None, 0.9, false),
                        ] {
                            let mut depth = super::IconSvgFundedDepth::new(&faces, [0.0,0.0,z], policy, excluded).unwrap();
                            let denied = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                            assert_eq!(wallet.run(denied, 1, |effect| depth.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgDepthStep::Working);
                            assert_eq!(depth.progress(), (0, 1));
                            assert_eq!(depth.take_receipt(), Default::default());
                            let mut answer = None;
                            let mut completed = false;
                            for _ in 0..100 {
                                let demand = depth.demand().unwrap();
                                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
                                let event = wallet.run(grant, 1, |effect| depth.step(effect)).unwrap().unwrap().output.unwrap();
                                assert!(depth.demand().is_err());
                                let receipt = depth.take_receipt();
                                assert!(receipt.fits(grant));
                                wallet.post(receipt).unwrap();
                                if let super::IconSvgDepthStep::Complete(hit) = event { answer = hit; completed = true; break }
                            }
                            assert!(completed);
                            assert_eq!(answer.is_some(), expected);
                            if let Some(hit) = answer {
                                assert_eq!((hit.source, hit.material_source, hit.source_face, hit.model_face), (0,0,0,0));
                                assert!((hit.depth - camera["screen"][0][2].as_f64().unwrap()).abs() < 1e-8);
                            }
                        }
                        {
                            let mut depth = super::IconSvgFundedDepth::new(&faces, [0.0,0.0,0.99], super::IconSvgDepthPolicy::Geometry, None).unwrap();
                            let demand = depth.demand().unwrap();
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
                            assert_eq!(wallet.run(grant, 1, |effect| depth.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgDepthStep::Working);
                            wallet.post(depth.take_receipt()).unwrap();
                            depth.cancel();
                            assert_eq!(wallet.run(grant, 1, |effect| depth.step(effect)).unwrap().unwrap().output.unwrap(), super::IconSvgDepthStep::Cancelled);
                            assert_eq!(depth.take_receipt(), Default::default());
                        }
                        faces.begin_close();
                        assert!(faces.get(0).is_none());
                        assert!(super::IconSvgFundedDepth::new(&faces, [0.0,0.0,0.99], super::IconSvgDepthPolicy::Geometry, None).is_err());
                        for _ in 0..1_000 {
                            let demand = faces.retirement_demand();
                            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                            let (done, receipt) = wallet.run(grant, 1, |effect| faces.close_step(effect)).unwrap().unwrap().output.unwrap();
                            assert!(receipt.fits(grant));
                            released += receipt.released_bytes;
                            wallet.post(receipt).unwrap();
                            if done { break }
                        }
                        assert!(faces.is_empty());
                    }
                }
            }
            for _ in 0..100_000 {
                let demand = model.triangle_retirement_demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let (finished, receipt) = wallet.run(grant, 1, |effect| model.close_step_with_triangle_authority(effect)).unwrap().unwrap().output.unwrap();
                assert!(receipt.fits(grant));
                released += receipt.released_bytes;
                wallet.post(receipt).unwrap();
                if finished { break }
            }
            assert!(model.terminal_is_empty());
        } else { assert!(closing && merge.terminal_is_empty()); }
        assert_eq!(allocated, released);
    }
}

#[test]
fn section_admission_accepts_extreme_normal_scales() {
    let mut input: serde_json::Value = serde_json::from_str(&request(&self::fixture())).unwrap();
    for normal in [[1.0, 1.0, 0.0], [1.7e308, 1.7e308, 0.0], [1e-320, 1e-320, 0.0]] {
        input["section"] = serde_json::json!({"origin": [0, 0, 0], "normal": normal});
        assert!(super::validation::validate_request(&input.to_string()).is_ok(), "{normal:?}");
    }
    input["section"]["normal"] = serde_json::json!([0, 0, 0]);
    assert!(super::validation::validate_request(&input.to_string()).is_err());
}

#[test]
fn section_opacity_is_validated_for_both_export_formats() {
    let mut input: serde_json::Value = serde_json::from_str(&request(&self::fixture())).unwrap();
    input["section"] = serde_json::json!({"origin": [0, 0, 0], "normal": [0, 0, 1], "hatch": "solid"});
    for format in ["svg", "png"] {
        input["format"] = serde_json::json!(format);
        assert!(super::validation::validate_request(&input.to_string()).is_ok());
        input["section"]["fillOpacity"] = serde_json::json!(1.0);
        assert!(super::validation::validate_request(&input.to_string()).is_ok());
        for opacity in [0.0, 0.5] {
            input["section"]["fillOpacity"] = serde_json::json!(opacity);
            assert!(super::validation::validate_request(&input.to_string()).is_ok());
        }
        for opacity in [-0.1, 1.1] {
            input["section"]["fillOpacity"] = serde_json::json!(opacity);
            assert!(super::validation::validate_request(&input.to_string()).err().unwrap().contains("between zero and one"));
        }
        input["section"].as_object_mut().unwrap().remove("fillOpacity");
    }
}
