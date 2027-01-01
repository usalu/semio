use super::*;

#[test]
fn browser_model_chooser_advertises_the_matching_mime_type() {
    let mut spec = NaturalFileAction { accept: vec![".obj".into()], media_type: "model/obj".into(), maximum_bytes: 64, maximum_count: None };
    assert_eq!(spec.browser_accept(), ".obj,model/obj");
    spec.media_type = "model/stl".into();
    assert_eq!(spec.browser_accept(), ".obj");
}

#[test]
fn several_files_plan_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let args = DslValue::object([
        ("expectedRevision".into(), DslValue::uint(fixture["arguments"]["expectedRevision"].as_u64().unwrap())),
        ("lengthUnit".into(), DslValue::String(fixture["arguments"]["lengthUnit"].as_str().unwrap().into())),
        ("upAxis".into(), DslValue::String(fixture["arguments"]["upAxis"].as_str().unwrap().into())),
    ]);
    for case in fixture["cases"].as_array().unwrap() {
        let spec = NaturalFileAction { accept: case["accept"].as_str().unwrap_or_else(|| fixture["spec"]["accept"].as_str().unwrap()).split(',').map(str::to_string).collect(), media_type: fixture["spec"]["mediaType"].as_str().unwrap().into(), maximum_bytes: fixture["spec"]["maximumBytes"].as_u64().unwrap(), maximum_count: case["maximumCount"].as_u64().map(|count| count as u32) };
        let files = case["files"].as_array().unwrap().iter().map(|file| NaturalFileItem { handle: (), name: file["name"].as_str().unwrap().into(), media_type: file["mediaType"].as_str().unwrap().into(), size: file["size"].as_u64().unwrap() }).collect();
        let (operations, left) = plan_natural_files(&spec, Some(&args), files);
        for operation in &operations {
            for key in ["expectedRevision", "lengthUnit", "upAxis"] {
                assert_eq!(operation.args.get(key), args.get(key), "{}: {key}", case["name"]);
            }
        }
        let planned: Vec<_> = operations.iter().map(|operation| serde_json::json!({ "names": operation.name, "extension": operation.extension, "extent": operation.extent, "listed": operation.args.get("files").and_then(DslValue::as_array).map(|files| files.iter().map(|file| file.get("byteLength").and_then(DslValue::as_u64).unwrap()).collect::<Vec<_>>()) })).collect();
        assert_eq!(serde_json::Value::Array(planned), case["operations"], "{}", case["name"]);
        for (key, wanted) in [("tooLarge", true), ("unfit", false)] {
            let names: Vec<_> = left.iter().filter_map(|left| match left { NaturalFileLeftOut::TooLarge(name) if wanted => Some(name), NaturalFileLeftOut::Unfit(name) if !wanted => Some(name), _ => None }).collect();
            assert_eq!(serde_json::json!(names), case[key], "{}", case["name"]);
        }
    }
}
