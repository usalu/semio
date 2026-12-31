use super::*;
use std::io::Cursor;

struct ValidatePng;
impl ObjImageVerifier for ValidatePng {
    fn verify(&mut self, mime: &str, bytes: &[u8], alive: &mut dyn FnMut() -> bool) -> Result<(), String> {
        if !alive() { return Err("cancelled".into()); }
        if mime != "image/png" { return Err("unsupported:test-image".into()); }
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().map_err(|e| e.to_string())?;
        if reader.info().width as u64 * reader.info().height as u64 > 16 * 1024 * 1024 { return Err("too-large".into()); }
        let mut output = vec![0; reader.output_buffer_size()];
        reader.next_frame(&mut output).map_err(|e| e.to_string())?; Ok(())
    }
}

#[test]
fn shared_obj_graph_emits_readable_carrier_with_exact_sources() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json")).unwrap();
    let oracle = &fixture["oracle"];
    let obj = oracle["obj"].as_str().unwrap().as_bytes();
    let mtl = oracle["mtl"].as_str().unwrap().as_bytes();
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/png;base64,{}",oracle["textureBase64"].as_str().unwrap())).unwrap();
    let files = [ObjSelectedFile { path: "models/scene.obj", bytes: obj }, ObjSelectedFile { path: "models/surface.mtl", bytes: mtl }, ObjSelectedFile { path: "models/textures/checker.png", bytes: &image }];
    let mut last = 0.0f64;
    let bytes = normalize_obj_file_set(&files, &mut |done, total| { let n = done as f64 / total as f64; assert!(n >= last); last = n; true }, &mut ValidatePng).unwrap();
    assert_eq!(last, 1.0);
    let native = normalize_obj_file_set_native(&files, &mut |_, _| true).unwrap();
    assert_eq!(native, bytes);
    let reordered = [ObjSelectedFile { path: files[2].path, bytes: files[2].bytes }, ObjSelectedFile { path: files[0].path, bytes: files[0].bytes }, ObjSelectedFile { path: files[1].path, bytes: files[1].bytes }];
    assert_eq!(normalize_obj_file_set_native(&reordered, &mut |_, _| true).unwrap(), bytes);
    let (document, buffers, images) = gltf::import_slice(&bytes).unwrap();
    assert_eq!(document.meshes().next().unwrap().primitives().count(), 2);
    assert_eq!(document.materials().next().unwrap().alpha_mode(), gltf::material::AlphaMode::Blend);
    assert_eq!((images[0].width, images[0].height), (2,2));
    assert!(!buffers[0].0.is_empty());
    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&bytes[20..20+json_len]).unwrap();
    let source = &json["extensions"]["SEMIO_obj_source"]["files"];
    let bin = 20 + json_len + 8;
    for (index, file) in files.iter().enumerate() {
        assert_eq!(source[index]["path"], file.path);
        let view = source[index]["bufferView"].as_u64().unwrap() as usize;
        let offset = json["bufferViews"][view]["byteOffset"].as_u64().unwrap_or(0) as usize;
        let length = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
        assert_eq!(&bytes[bin+offset..bin+offset+length], file.bytes);
        let hash: String = semio_framework_hash::Sha256::digest(file.bytes).iter().map(|b|format!("{b:02x}")).collect();
        assert_eq!(source[index]["sha256"], hash);
    }
    for format in [crate::AssemblyFormat::Glb, crate::AssemblyFormat::Gltf] {
        let piece = crate::Piece { name: "part".into(), geometry: Some(&bytes), translation: [0.0; 3], rotation: [0.0, 0.0, 0.0, 1.0], scale: [1.0; 3] };
        let output = crate::export_assembly(&[piece], format).unwrap();
        let (document, _, pictures) = gltf::import_slice(&output.bytes).unwrap();
        assert_eq!(document.meshes().next().unwrap().primitives().count(), 2);
        assert_eq!(pictures[0].pixels, images[0].pixels);
    }
    assert!(normalize_obj_file_set(&files, &mut |_, _| false, &mut ValidatePng).is_err());
}

#[test]
fn native_verifier_decodes_selected_jpeg_and_honors_cancel() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let data = fixture["cases"][0]["base64"].as_str().unwrap();
    let jpeg = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/jpeg;base64,{data}")).unwrap();
    assert!(NativeObjImageVerifier.verify("image/jpeg", &jpeg, &mut || true).is_ok());
    assert!(NativeObjImageVerifier.verify("image/jpeg", &jpeg, &mut || false).is_err());
    assert!(NativeObjImageVerifier.verify("image/jpeg", &jpeg[..3], &mut || true).is_err());
}

#[test]
fn multiple_textures_are_ordered_by_literal_utf8_not_selection() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json")).unwrap();
    let oracle = &fixture["oracle"];
    let obj = oracle["obj"].as_str().unwrap().as_bytes();
    let mtl = format!("{}map_Kd textures/z.png\n", oracle["mtl"].as_str().unwrap());
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/png;base64,{}",oracle["textureBase64"].as_str().unwrap())).unwrap();
    let a = [ObjSelectedFile { path:"models/scene.obj", bytes:obj }, ObjSelectedFile { path:"models/surface.mtl", bytes:mtl.as_bytes() }, ObjSelectedFile { path:"models/textures/z.png", bytes:&image }, ObjSelectedFile { path:"models/textures/checker.png", bytes:&image }];
    let b = [ObjSelectedFile { path:a[3].path,bytes:a[3].bytes }, ObjSelectedFile { path:a[1].path,bytes:a[1].bytes }, ObjSelectedFile { path:a[0].path,bytes:a[0].bytes }, ObjSelectedFile { path:a[2].path,bytes:a[2].bytes }];
    assert_eq!(normalize_obj_file_set_native(&a, &mut |_, _| true).unwrap(), normalize_obj_file_set_native(&b, &mut |_, _| true).unwrap());
}

#[test]
fn shared_phong_emissive_reaches_glb_without_changing_original_mtl() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-companions.cases.json")).unwrap();
    let oracle = &fixture["oracle"];
    let obj = oracle["obj"].as_str().unwrap().as_bytes();
    let extra = oracle["phong"]["statements"].as_array().unwrap().iter().map(|row|row.as_str().unwrap()).collect::<Vec<_>>().join("\n");
    let mtl = oracle["mtl"].as_str().unwrap().replacen("newmtl painted\n", &format!("newmtl painted\n{extra}\n"), 1);
    let image = semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri(&format!("data:image/png;base64,{}",oracle["textureBase64"].as_str().unwrap())).unwrap();
    let files = [ObjSelectedFile{path:"models/scene.obj",bytes:obj}, ObjSelectedFile{path:"models/surface.mtl",bytes:mtl.as_bytes()}, ObjSelectedFile{path:"models/textures/checker.png",bytes:&image}];
    let glb = normalize_obj_file_set_native(&files,&mut |_, _|true).unwrap();
    let document = gltf::Gltf::from_slice(&glb).unwrap();
    let color = document.materials().find(|m|m.name()==Some("painted")).unwrap().emissive_factor();
    for (index, actual) in color.iter().enumerate() { let raw = oracle["phong"]["emissive"][index].as_f64().unwrap() as f32; let expected = if raw <= 0.04045 { raw / 12.92 } else { ((raw + 0.055) / 1.055).powf(2.4) }; assert!((actual - expected).abs() < 1e-6); }
    let size = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&glb[20..20+size]).unwrap();
    let view = json["extensions"]["SEMIO_obj_source"]["files"][1]["bufferView"].as_u64().unwrap() as usize;
    let offset = json["bufferViews"][view]["byteOffset"].as_u64().unwrap_or(0) as usize;
    assert_eq!(&glb[20+size+8+offset..20+size+8+offset+mtl.len()], mtl.as_bytes());
}
