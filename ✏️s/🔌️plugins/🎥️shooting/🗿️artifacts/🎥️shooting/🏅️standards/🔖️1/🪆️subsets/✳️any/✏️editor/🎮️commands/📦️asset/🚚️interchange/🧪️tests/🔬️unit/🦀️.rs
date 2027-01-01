use super::*;
use semio_s_artifact_shooting_shooting_inferences::ShootingAsset;

const MAXIMUM: usize = 2 * 1_024 * 1_024;

#[test]
fn snapshot_byte_references_match_neutral_cases() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("references.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut snapshot = ShootingSnapshot::default();
        for (index, url) in row["urls"].as_array().unwrap().iter().enumerate() {
            snapshot.assets.push(ShootingAsset { id: index.to_string(), name: String::new(), url: url.as_str().unwrap().into(), format: "glb".into(), origin: [0.0; 3], orientation: None, scale: None });
        }
        let actual = snapshot_byte_references(&snapshot).map(|refs| refs.into_iter().map(|reference| replication::StoredReference::line(&[reference.into()]).unwrap()).collect::<Vec<_>>());
        if row["expected"].is_null() { assert!(actual.is_err()); }
        else { assert_eq!(actual.unwrap(), row["expected"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_string()).collect::<Vec<_>>()); }
    }
}

fn fixtures() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/🔣️.json")).expect("shared model files")
}

fn payload(row: &serde_json::Value) -> String {
    let base64 = row["base64"].as_str().map_or_else(|| encode_base64(&row["text"].as_str().expect("file text").as_bytes().to_vec()), str::to_string);
    format!("data:application/octet-stream;base64,{base64}")
}

fn name<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str).filter(|name| !name.is_empty())
}

#[test]
fn every_model_file_becomes_the_stated_glb() {
    for row in fixtures()["models"].as_array().expect("models") {
        let case = row["case"].as_str().expect("case");
        let imported = import_model(row["name"].as_str().expect("name"), &payload(row), MAXIMUM).unwrap_or_else(|fault| panic!("{case}: {fault:?}"));
        let format = ModelFormat::ALL.iter().find(|(_, extension)| extension[1..] == *row["format"].as_str().expect("format")).map(|(format, _)| *format);
        assert_eq!(imported.format, format, "{case}");
        let glb = decode_base64(imported.url.strip_prefix(GLB_URL_PREFIX).expect("a GLB data URL")).expect("base64");
        let (document, binary) = read_glb(&glb).unwrap_or_else(|fault| panic!("{case}: {fault:?}"));
        assert_eq!(check_document(&document, binary), Ok(()), "{case}");
        assert_eq!(serde_json::from_str::<serde_json::Value>(&to_string(&document)).expect("GLB JSON"), row["glb"]["document"], "{case}: the document both converters write");
        assert_eq!(encode_base64(&binary.to_vec()), row["glb"]["binary"].as_str().expect("binary"), "{case}: the bytes both converters write");
        let accessors = list(&document, "accessors");
        let views = list(&document, "bufferViews");
        let (mut triangles, mut lines, mut layers) = (0, 0, Vec::<&str>::new());
        let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
        let nodes = list(&document, "nodes");
        for node in nodes {
            let mesh = &list(&document, "meshes")[number(node, "mesh").expect("mesh")];
            for primitive in list(mesh, "primitives") {
                let count = number(&accessors[number(primitive, "indices").expect("indices")], "count").expect("count");
                if primitive.get("mode").and_then(Value::as_u64) == Some(LINES) { lines += count / 2 } else { triangles += count / 3 }
                let material = primitive.get("material").map(|_| &list(&document, "materials")[number(primitive, "material").expect("material")]);
                let layer = name(node, "name").filter(|_| nodes.len() > 1).or_else(|| name(mesh, "name")).or_else(|| material.and_then(|material| name(material, "name"))).unwrap_or("");
                if !layers.contains(&layer) {
                    layers.push(layer);
                }
                let position = &accessors[number(primitive.get("attributes").expect("attributes"), "POSITION").expect("position")];
                let view = &views[number(position, "bufferView").expect("view")];
                let start = number(view, "byteOffset").expect("offset");
                for point in binary[start..start + number(position, "count").expect("count") * 12].chunks_exact(12) {
                    for axis in 0..3 {
                        let value = f64::from(f32::from_le_bytes(point[axis * 4..axis * 4 + 4].try_into().expect("four bytes")));
                        low[axis] = low[axis].min(value);
                        high[axis] = high[axis].max(value);
                    }
                }
            }
        }
        assert_eq!(Some(triangles as u64), row["triangles"].as_u64(), "{case}: triangles");
        assert_eq!(Some(lines as u64), row["lines"].as_u64(), "{case}: lines");
        assert_eq!(layers, row["layers"].as_array().expect("layers").iter().filter_map(serde_json::Value::as_str).collect::<Vec<_>>(), "{case}: layers");
        for axis in 0..3 {
            assert!((low[axis] - row["min"][axis].as_f64().expect("min")).abs() < 1e-6, "{case}: min {low:?}");
            assert!((high[axis] - row["max"][axis].as_f64().expect("max")).abs() < 1e-6, "{case}: max {high:?}");
        }
    }
}

#[test]
fn every_refused_file_states_its_reason() {
    for row in fixtures()["refusals"].as_array().expect("refusals") {
        let expected = match row["fault"].as_str().expect("fault") {
            "malformed" => ModelFault::Malformed(row["line"].as_u64().map(|line| line as usize)),
            "external" => ModelFault::External(row["file"].as_str().expect("file").to_string()),
            "empty" => ModelFault::Empty,
            "unsupported" => ModelFault::Unsupported,
            other => panic!("unknown fault {other}"),
        };
        let name = row["name"].as_str().expect("name");
        assert_eq!(import_model(name, &payload(row), MAXIMUM), Err(expected.clone()), "{}", row["case"]);
        assert_eq!(import_model(name, &format!("semio-refused:{}", row["statement"].as_str().expect("statement")), MAXIMUM), Err(expected), "{}", row["case"]);
    }
}

#[test]
fn a_converted_model_above_the_limit_is_refused() {
    let fixture = fixtures();
    let row = &fixture["models"][0];
    assert_eq!(import_model("house.obj", &payload(row), 64), Err(ModelFault::TooLarge));
}

#[test]
fn a_model_kept_beside_the_document_passes_unread() {
    let url = format!("semio-blob:{}:40000000b", "0a".repeat(32));
    for (name, format) in [("part.stl", ModelFormat::Stl), ("house.obj", ModelFormat::Obj), ("chair.glb", ModelFormat::Glb)] {
        assert_eq!(import_model(name, &url, 64), Ok(ImportedModel { url: url.clone(), format: Some(format) }));
    }
    for broken in ["semio-blob:".to_string(), format!("semio-blob:{}:0b", "0a".repeat(32)), format!("semio-blob:{}:12b", "0A".repeat(32)), format!("semio-blob:{}:4x4", "0a".repeat(32)), format!("{url},{}:1b", "ff".repeat(32))] {
        assert_eq!(import_model("part.stl", &broken, MAXIMUM), Err(DAMAGED), "{broken}");
    }
}

/// 🗜️ The browser hands a converted model below the kept size over as a GLB under the picked name.
#[test]
fn a_converted_glb_keeps_the_picked_format() {
    let fixture = fixtures();
    let row = &fixture["models"][0];
    let url = import_model("house.obj", &payload(row), MAXIMUM).expect("house").url;
    assert_eq!(import_model("part.stl", &url, MAXIMUM), Ok(ImportedModel { url: url.clone(), format: Some(ModelFormat::Stl) }));
}

/// 🌪️ No cut or flipped byte of any sample makes the reader panic.
#[test]
fn damaged_copies_of_every_file_are_answered() {
    let fixture = fixtures();
    for row in fixture["models"].as_array().expect("models") {
        let name = row["name"].as_str().expect("name");
        let bytes = decode_base64(payload(row).rsplit(',').next().expect("base64")).expect("base64");
        for at in 0..bytes.len() {
            for copy in [bytes[..at].to_vec(), bytes.iter().enumerate().map(|(index, &byte)| if index == at { byte ^ 0xff } else { byte }).collect(), bytes.iter().enumerate().map(|(index, &byte)| if index == at { b'9' } else { byte }).collect()] {
                let _ = import_model(name, &format!("data:;base64,{}", encode_base64(&copy)), MAXIMUM);
            }
        }
    }
}

#[test]
fn names_lose_a_model_extension_and_paths_pass_unread() {
    assert_eq!(model_stem("Chair.STL"), "Chair");
    assert_eq!(model_stem("chair.v2"), "chair.v2");
    assert_eq!(model_stem("é.ply"), "é");
    assert_eq!(import_model("a", "/mesh/a.glb", MAXIMUM).map(|model| model.url), Ok("/mesh/a.glb".to_string()));
    assert_eq!(import_model("a", "nonsense", MAXIMUM), Err(DAMAGED));
}

#[test]
fn brep_attachment_reference_is_checked_and_valid_glb_is_preserved() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/brep.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let length = case["length"].as_u64().unwrap_or(20) as usize;
        let mut document = serde_json::json!({"asset":{"version":"2.0"},"buffers":[{"byteLength":36 + length}],"bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":length}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}]});
        if case["mesh"] == "missing" { document["meshes"] = serde_json::json!([]); }
        if case["mesh"] == "invalid" { document["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = serde_json::json!(3); }
        if let Some(stride) = case.get("stride") { document["bufferViews"][1]["byteStride"] = stride.clone(); }
        if case["present"] == true { document["extensions"] = serde_json::json!({"SEMIO_brep":case["extension"]}); }
        let document = parse(&document.to_string(), JsonMemberPolicy::Reject).unwrap();
        let bytes = write_glb(&document, &vec![0; 36 + length]);
        let url = format!("{GLB_URL_PREFIX}{}", encode_base64(&bytes));
        let result = import_model("part.glb", &url, MAXIMUM);
        if case["ok"] == true { assert_eq!(result.unwrap().url, url, "{}", case["name"]); }
        else if case["mesh"] == "missing" { assert_eq!(result, Err(ModelFault::Empty), "{}", case["name"]); }
        else { assert_eq!(result, Err(DAMAGED), "{}", case["name"]); }
    }
}

#[test]
fn embedded_glb_obeys_byte_limit_before_and_after_decoding() {
    let rows=fixtures(); let row=&rows["models"][0];
    let source=import_model("house.obj",&payload(row),MAXIMUM).unwrap();
    let encoded=source.url.strip_prefix(GLB_URL_PREFIX).unwrap(); let bytes=decode_base64(encoded).unwrap();
    assert_eq!(import_model("house.glb",&source.url,bytes.len()-1),Err(ModelFault::TooLarge));
    assert_eq!(import_model("house.glb",&source.url,bytes.len()).unwrap().url,source.url);
    let oversized=format!("{GLB_URL_PREFIX}{}",encode_base64(&vec![0u8;MAXIMUM+3]));
    assert_eq!(import_model("house.glb",&oversized,MAXIMUM),Err(ModelFault::TooLarge));
}

#[test]
fn decoded_input_limit_matches_neutral_boundaries() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("limit.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let len=row["bytes"].as_u64().unwrap() as usize;let limit=row["limit"].as_u64().unwrap() as usize;
        let data=format!("{GLB_URL_PREFIX}{}",encode_base64(&vec![0;len]));
        assert_eq!(matches!(import_model("input.glb",&data,limit),Err(ModelFault::TooLarge)),row["tooLarge"].as_bool().unwrap());
    }
}

#[test]
fn brep_carrier_limits_match_browser_cases() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/brep-carrier-limits.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let mut attachment = if row["kind"] == "plain" {
            vec![0; row["length"].as_u64().unwrap() as usize]
        } else {
            let id = row["id"].as_str().unwrap().repeat(row["repeat"].as_u64().unwrap_or(1) as usize);
            let pack = row["pack"].as_u64().unwrap() as usize;
            let mut bytes = vec![0; 13 + id.len() + pack];
            bytes[..7].copy_from_slice(b"SBRP\x01\x01\x01");
            bytes[7..9].copy_from_slice(&(id.len() as u16).to_le_bytes());
            bytes[9..13].copy_from_slice(&(pack as u32).to_le_bytes());
            bytes[13..13 + id.len()].copy_from_slice(id.as_bytes());
            match row["bad"].as_str() {
                Some("magic") => bytes[0] = 0, Some("version") => bytes[4] = 0, Some("unit") => bytes[5] = 0,
                Some("frame") => bytes[6] = 0, Some("extent") => bytes[9..13].copy_from_slice(&((pack - 1) as u32).to_le_bytes()),
                Some("utf8") => bytes[13] = 255, _ => {}
            }
            bytes
        };
        let len = attachment.len();
        let mut doc = serde_json::json!({"asset":{"version":"2.0"},"buffers":[{"byteLength":36 + len}],"bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":len}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3"}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"extensions":{"SEMIO_brep":{"bufferView":1}}});
        match row["view"].as_str() {
            Some("zeroStride") => doc["bufferViews"][1]["byteStride"] = serde_json::json!(0),
            Some("compressed") => doc["bufferViews"][1]["extensions"] = serde_json::json!({"EXT_meshopt_compression":{}}),
            Some("invalidExtensions") => doc["bufferViews"][1]["extensions"] = serde_json::json!("invalid"),
            _ => {}
        }
        let doc = parse(&doc.to_string(), JsonMemberPolicy::Reject).unwrap();
        let mut binary = vec![0; 36];
        binary.append(&mut attachment);
        let bytes = write_glb(&doc, &binary);
        let url = format!("{GLB_URL_PREFIX}{}", encode_base64(&bytes));
        assert_eq!(import_model("part.glb", &url, 8 * 1024 * 1024).is_ok(), row["ok"].as_bool().unwrap(), "{}", row["name"]);
        if row["kind"] == "carrier" && row["ok"] == true {
            let mut topology = serde_json::from_str::<serde_json::Value>(&to_string(&doc)).unwrap();
            topology["extensions"] = serde_json::json!({"SEMIO_brep_topology":{"bufferView":1}});
            let topology = parse(&topology.to_string(), JsonMemberPolicy::Reject).unwrap();
            assert_eq!(check_document(&topology, &binary), Err(DAMAGED), "{} topology limit", row["name"]);
        }
    }
}
