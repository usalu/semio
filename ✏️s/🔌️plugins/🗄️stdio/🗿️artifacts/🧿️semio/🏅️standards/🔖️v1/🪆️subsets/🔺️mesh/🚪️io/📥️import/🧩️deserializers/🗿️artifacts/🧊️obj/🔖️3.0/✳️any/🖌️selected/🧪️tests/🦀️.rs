use super::*;

#[test]
fn shared_obj_companion_graph_keeps_exact_sources_and_material_ranges() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json")).unwrap();
    let oracle = &fixture["oracle"];
    let obj = oracle["obj"].as_str().unwrap().as_bytes();
    let mtl = oracle["mtl"].as_str().unwrap().as_bytes();
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/png;base64,{}",oracle["textureBase64"].as_str().unwrap())).unwrap();
    let files = [ObjSelectedFile { path: "models/scene.obj", bytes: obj }, ObjSelectedFile { path: "models/surface.mtl", bytes: mtl }, ObjSelectedFile { path: "models/textures/checker.png", bytes: &image }];
    let result = import_obj_selected(&files, 8 * 1024 * 1024, &mut |_, _| true).unwrap();
    assert_eq!(result.sources.len(), 3);
    assert_eq!(result.sources[0].bytes, obj);
    assert_eq!(result.sources[2].bytes, image);
    for (index, source) in result.sources.iter().enumerate() { let hash: String = source.sha256.iter().map(|b| format!("{b:02x}")).collect(); assert_eq!(hash, fixture["cases"][0]["manifest"]["files"][index]["sha256"].as_str().unwrap()); }
    assert_eq!(result.mesh.materials.len(), 2);
    assert_eq!(result.mesh.meshes[0].primitives.len(), 2);
    assert_eq!(result.mesh.meshes[0].primitives[0].material_id.as_deref(), Some("painted"));
    assert_eq!(result.mesh.meshes[0].primitives[1].material_id.as_deref(), Some("plain"));
    assert_eq!(result.mesh.materials[0].base_color.a, 0.4);
    assert_eq!(result.mesh.meshes[0].primitives[0].uvs[0].v, 1.0);
    assert_eq!(result.mesh.meshes[0].primitives[1].uvs[0].v, 0.0);
}

#[test]
fn selected_graph_refuses_missing_unsafe_and_cancelled() {
    let obj = b"mtllib m.mtl\nusemtl a\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let files = [ObjSelectedFile { path: "x.obj", bytes: obj }];
    assert!(import_obj_selected(&files, 1000, &mut |_, _| true).is_err());
    let bad = [ObjSelectedFile { path: "../x.obj", bytes: obj }];
    assert!(import_obj_selected(&bad, 1000, &mut |_, _| true).is_err());
    assert!(import_obj_selected(&files, 1000, &mut |_, _| false).is_err());
}

#[test]
fn default_material_and_nonfinite_coordinates_are_guarded() {
    let source = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    let result = import_obj_selected(&[ObjSelectedFile { path: "m.obj", bytes: source }], 1000, &mut |_, _| true).unwrap();
    assert_eq!(result.mesh.materials[0].base_color.r, 0.8);
    assert_eq!(result.mesh.meshes[0].primitives[0].material_id.as_deref(), Some(""));
    let invalid = b"v 1e300 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    assert!(import_obj_selected(&[ObjSelectedFile { path: "m.obj", bytes: invalid }], 1000, &mut |_, _| true).is_err());
}

#[test]
fn shared_phong_statements_validate_and_emissive_survives() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json")).unwrap();
    let oracle = &fixture["oracle"];
    let obj = oracle["obj"].as_str().unwrap().as_bytes();
    let base = oracle["mtl"].as_str().unwrap();
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/png;base64,{}",oracle["textureBase64"].as_str().unwrap())).unwrap();
    let extras = oracle["phong"]["statements"].as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect::<Vec<_>>().join("\n");
    let mtl = base.replacen("newmtl painted\n", &format!("newmtl painted\n{extras}\n"), 1);
    let files = [ObjSelectedFile {path:"models/scene.obj",bytes:obj}, ObjSelectedFile {path:"models/surface.mtl",bytes:mtl.as_bytes()}, ObjSelectedFile {path:"models/textures/checker.png",bytes:&image}];
    let result = import_obj_selected(&files, 8*1024*1024, &mut |_, _| true).unwrap();
    let emissive = result.emissive.get("painted").unwrap();
    for (index, channel) in emissive.iter().enumerate() { let raw = oracle["phong"]["emissive"][index].as_f64().unwrap() as f32; assert!((*channel - srgb(raw)).abs() < 1e-6); }
    assert_eq!(result.sources[1].bytes, mtl.as_bytes());
    for invalid in oracle["phong"]["invalid"].as_array().unwrap() {
        let invalid = base.replacen("newmtl painted\n", &format!("newmtl painted\n{}\n",invalid.as_str().unwrap()), 1);
        let files = [ObjSelectedFile {path:"models/scene.obj",bytes:obj}, ObjSelectedFile {path:"models/surface.mtl",bytes:invalid.as_bytes()}, ObjSelectedFile {path:"models/textures/checker.png",bytes:&image}];
        assert!(import_obj_selected(&files, 8*1024*1024, &mut |_, _| true).is_err());
    }
}


#[test]
fn selected_obj_rgb_and_missing_colors_follow_source_vertices() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-vertex-colors.json")).unwrap();
    let mtl = b"newmtl painted\nnewmtl plain\n";
    for name in ["colored", "partial", "leadingMissing"] {
        let source = fixture[name].as_str().unwrap().as_bytes();
        let files = [ObjSelectedFile { path: "scene.obj", bytes: source }, ObjSelectedFile { path: "surface.mtl", bytes: mtl }];
        let result = import_obj_selected(&files, 8 * 1024 * 1024, &mut |_, _| true).unwrap();
        assert_eq!(result.sources[0].bytes, source);
        for primitive in result.mesh.meshes.iter().flat_map(|mesh| &mesh.primitives) {
            assert_eq!(primitive.positions.len(), primitive.colors.len());
            for (p, color) in primitive.positions.iter().zip(&primitive.colors) {
                let expected = match (p.x as i32, p.y as i32) {
                    (0, 0) if name != "leadingMissing" => [1.0, 0.0, 0.0],
                    (1, 0) if name != "partial" => [0.0, srgb(0.5), 0.0],
                    (0, 1) => [0.0, 0.0, 1.0],
                    _ => [1.0, 1.0, 1.0],
                };
                for (actual, expected) in [color.r, color.g, color.b].iter().zip(expected) { assert!((actual - expected).abs() < 1e-6); }
                assert_eq!(color.a, 1.0);
            }
        }
    }
}
