//! 🧪️ The placement plan against the fixture its TypeScript twin reads.
use super::*;
use serde_json::Value;

#[test]
fn every_shared_case_plans_its_steps() {
    let rows: Value = serde_json::from_str(include_str!("../../../🧪️tests/🛬️natural-file-drop-placement/🧫️fixtures/🔣️.json")).expect("placement fixture");
    for row in rows.as_array().unwrap() {
        let files: Vec<DroppedSource> = row["files"].as_array().unwrap().iter().map(|file| {
            let name = file["name"].as_str().unwrap().to_owned();
            let mime_type = file["type"].as_str().unwrap().to_owned();
            let bytes = if mime_type == SVG_MEDIA_TYPE { format!(r#"<svg xmlns="http://www.w3.org/2000/svg" id="{name}"/>"#).into_bytes() } else { vec![1, 2, 3] };
            DroppedSource { name, mime_type, bytes, size: [file["width"].as_f64().unwrap_or(0.0), file["height"].as_f64().unwrap_or(0.0)] }
        }).collect();
        let point = (!row["point"].is_null()).then(|| [row["point"][0].as_f64().unwrap(), row["point"][1].as_f64().unwrap()]);
        let steps = plan_dropped_files(&files, point, true);
        let expected = row["steps"].as_array().unwrap();
        assert_eq!(steps.len(), expected.len(), "{}", row["name"]);
        for (step, expected) in steps.iter().zip(expected) {
            match step {
                DroppedStep::Paste { texts, placement } => {
                    assert_eq!(expected["kind"], "paste", "{}", row["name"]);
                    let ids = expected["files"].as_array().unwrap();
                    assert_eq!(texts.len(), ids.len(), "{}", row["name"]);
                    for (text, id) in texts.iter().zip(ids) {
                        assert!(text.contains(&format!(r#"id="{}""#, id.as_str().unwrap())), "{}", row["name"]);
                    }
                    let wanted = expected["position"].as_array().map(|position| ([position[0].as_f64().unwrap(), position[1].as_f64().unwrap()], expected["anchor"].as_str().unwrap()));
                    assert_eq!(*placement, wanted, "{}", row["name"]);
                }
                DroppedStep::Import { source, at } => {
                    assert_eq!(expected["file"], files[*source].name.as_str(), "{}", row["name"]);
                    let wanted = (!expected["args"].is_null()).then(|| [expected["args"]["x"].as_f64().unwrap(), expected["args"]["y"].as_f64().unwrap()]);
                    assert_eq!(*at, wanted, "{}", row["name"]);
                }
            }
        }
    }
}
