//! 🧫️ The export fixture model and request every SVG export and preview law draws.

use infinite_world::world::{World3dEdgeLayer, World3dMeshAsset, World3dSourceLayers};
use ui_scene::math::Mesh3dField;
use infinite_world::world::{World3dMeshAppearance, World3dPrimitiveMaterial};
use semio_ui_scene_mesh::{mesh3d_allocate_step, mesh3d_begin, mesh3d_seal, mesh3d_write_edge, mesh3d_write_u32, mesh3d_write_vec3, Mesh3dSchema};
use semio_ui_scene_pass::{SceneAuthoredMaterial3d, SceneMaterialAlpha3d};

/// 📤️ The shared export fixture.
pub fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📤️svg-export/🔣️.json")).expect("SVG export fixture")
}

/// 📍️ Reads one fixture point list.
pub fn fixture_vec3(value: &serde_json::Value) -> Vec<[f32; 3]> {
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

/// 🗿️ Builds the fixture model as a decoded mesh asset.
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
    let mut appearance = World3dMeshAppearance::untextured(primitives.into_iter().collect()).expect("SVG appearance");
    appearance.retain_source_layers(World3dSourceLayers { names: vec![String::new()], primitives: vec![0; appearance.primitives().len()], nodes: Vec::new(), edges: vec![World3dEdgeLayer { first_edge: 0, edge_count: schema.edges, layer: 0, authored: true }] });
    World3dMeshAsset { mesh, appearance }
}

/// 🧾️ The fixture camera and material as an export request.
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
