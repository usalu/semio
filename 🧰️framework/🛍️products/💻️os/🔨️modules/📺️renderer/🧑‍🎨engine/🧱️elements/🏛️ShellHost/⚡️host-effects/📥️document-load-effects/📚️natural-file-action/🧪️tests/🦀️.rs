use super::*;

#[test]
fn several_files_plan_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let spec = NaturalFileAction { accept: case["accept"].as_str().unwrap_or_else(|| fixture["spec"]["accept"].as_str().unwrap()).split(',').map(str::to_string).collect(), media_type: fixture["spec"]["mediaType"].as_str().unwrap().into(), maximum_bytes: fixture["spec"]["maximumBytes"].as_u64().unwrap(), maximum_count: case["maximumCount"].as_u64().map(|count| count as u32) };
        let files = case["files"].as_array().unwrap().iter().map(|file| NaturalFileItem { handle: (), name: file["name"].as_str().unwrap().into(), media_type: file["mediaType"].as_str().unwrap().into(), size: file["size"].as_u64().unwrap() }).collect();
        let (operations, left) = plan_natural_files(&spec, None, files);
        let planned: Vec<_> = operations.iter().map(|operation| serde_json::json!({ "names": operation.name, "extension": operation.extension, "extent": operation.extent, "listed": operation.args.get("files").and_then(DslValue::as_array).map(|files| files.iter().map(|file| file.get("byteLength").and_then(DslValue::as_u64).unwrap()).collect::<Vec<_>>()) })).collect();
        assert_eq!(serde_json::Value::Array(planned), case["operations"], "{}", case["name"]);
        for (key, wanted) in [("tooLarge", true), ("unfit", false)] {
            let names: Vec<_> = left.iter().filter_map(|left| match left { NaturalFileLeftOut::TooLarge(name) if wanted => Some(name), NaturalFileLeftOut::Unfit(name) if !wanted => Some(name), _ => None }).collect();
            assert_eq!(serde_json::json!(names), case[key], "{}", case["name"]);
        }
    }
}
