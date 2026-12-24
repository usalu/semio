//! 🔬️ The natural IFC file of the BIM editor against the counts IfcOpenShell reports for the same files.

use super::*;
fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

fn read(relative: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(relative);
    std::fs::read(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn counts(model: &ModelSnapshot) -> [(&'static str, usize); 8] {
    [("storeys", model.storeys.len()), ("walls", model.walls.len()), ("columns", model.columns.len()), ("beams", model.beams.len()), ("stairs", model.stairs.len()), ("roofs", model.roofs.len()), ("spaces", model.spaces.len()), ("curtainWalls", model.curtain_walls.len())]
}

#[test]
fn an_ifc_file_opens_saves_as_ifc4_and_opens_again() {
    for case in fixture()["files"].as_array().expect("files") {
        let file = case["file"].as_str().expect("file");
        let opened = decode(&read(file)).expect(file);
        for (name, count) in counts(&opened) {
            assert_eq!(Some(count as u64), case[name].as_u64(), "{file} {name}");
        }
        let saved = encode(&opened).expect(file);
        assert!(String::from_utf8_lossy(&saved[..saved.len().min(4096)]).contains("'IFC4'"), "{file}");
        assert_eq!(counts(&decode(&saved).expect(file)), counts(&opened), "{file}");
    }
}

#[test]
fn every_storey_of_an_opened_file_has_a_floor_plan_also_after_saving_it() {
    for case in fixture()["files"].as_array().expect("files") {
        let file = case["file"].as_str().expect("file");
        let opened = decode(&read(file)).expect(file);
        let again = decode(&encode(&opened).expect(file)).expect(file);
        for model in [&opened, &again] {
            assert_eq!(Some(model.storeys.len() as u64), case["storeys"].as_u64(), "{file}");
            for storey in model.storeys.keys() {
                assert!(model.views.values().any(|view| view.kind.is_plan() && view.storey.as_ref() == Some(storey)), "{file} {storey}");
            }
        }
    }
}

#[test]
fn what_the_import_leaves_out_is_reported_as_an_issue() {
    let report = &fixture()["report"];
    let opened = decode(&read(report["file"].as_str().expect("file"))).expect("the file opens");
    let issue = opened.issues.get(REPORT_ID).expect("the report issue");
    assert_eq!(Some(issue.title.as_str()), report["title"].as_str());
    assert!(issue.description.contains("IFCFOOTING"));
}

#[test]
fn files_the_editor_cannot_read_are_refused_with_a_reason() {
    for case in fixture()["refused"].as_array().expect("refused") {
        let error = decode(case["text"].as_str().expect("text").as_bytes()).expect_err("refused").to_string();
        assert!(error.contains(case["reason"].as_str().expect("reason")), "{error}");
    }
}
