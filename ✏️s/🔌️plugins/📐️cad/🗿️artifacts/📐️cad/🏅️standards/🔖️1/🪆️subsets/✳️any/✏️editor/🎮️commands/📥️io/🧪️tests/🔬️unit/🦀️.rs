use super::*;

const NOTICES: &str = include_str!("../../../../../🧪️tests/🧫️fixtures/📣️export-notices/🔣️.json");

fn texts(case: &semio_framework_pack_json::Value, key: &str) -> Vec<String> {
    case.get(key).and_then(semio_framework_pack_json::Value::as_array).expect(key).iter().map(|text| text.as_str().expect("text").to_string()).collect()
}

/// 📣️ Every fixture export says in English and German exactly what its file does not keep.
#[test]
fn export_notices_say_what_the_file_loses_in_both_languages() {
    let fixture = semio_framework_pack_json::parse(NOTICES, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("export notices fixture");
    for case in fixture.get("cases").and_then(semio_framework_pack_json::Value::as_array).expect("cases") {
        let text = |key: &str| case.get(key).and_then(semio_framework_pack_json::Value::as_str).expect(key).to_string();
        let fidelity = match text("fidelity").as_str() {
            "exact" => CadExportFidelity::Exact,
            "tessellated" => CadExportFidelity::Tessellated,
            "drawing" => CadExportFidelity::Drawing,
            _ => CadExportFidelity::Picture,
        };
        let omitted_curves = case.get("omittedCurves").and_then(semio_framework_pack_json::Value::as_u64).expect("omittedCurves") as usize;
        let export = CadSolidExport { filename: text("filename"), data: DslValue::String(String::new()), mime_type: String::new(), encoding: None, fidelity, omitted_curves };
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            assert_eq!(export_notices(&export, &text("labelEn"), &text("labelDe"), Terminology::Native, locale), texts(case, key), "{} ({key})", text("name"));
        }
    }
}

/// 🖊️ The drawing request carries the window camera and never a degenerate up vector: a plan view stands +Y up.
#[test]
fn the_drawing_request_carries_the_camera() {
    for (position, up) in [([10.0, -10.0, 8.0], 1.0), ([0.0, 0.0, 10.0], 0.0)] {
        let request = cad_drawing_request("AAAA", &CadCamera { position, target: [0.0; 3], ..Default::default() });
        assert_eq!(request.get("format").and_then(DslValue::as_str), Some("svg"));
        assert!(request.get("assetUrl").and_then(DslValue::as_str).is_some_and(|url| url == "data:model/gltf-binary;base64,AAAA"));
        let camera = request.get("camera").expect("camera");
        let number = |key: &str, at: usize| camera.get(key).and_then(DslValue::as_array).and_then(|values| values[at].as_f64()).expect("number");
        assert_eq!([number("position", 0), number("position", 1), number("position", 2)], position);
        assert_eq!(number("up", 2), up);
    }
}
