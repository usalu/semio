use super::*;
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use std::path::Path;

fn read(path: &str) -> &'static [u8] {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../..").join(path);
    Box::leak(std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display())).into_boxed_slice())
}

struct Case {
    id: String,
    text: String,
    clusters: Vec<String>,
    faces: Vec<EmojiFace>,
}

fn fixture() -> Value {
    semio_framework_pack_json::parse(include_str!("../../🧫️fixtures/🔣️.json"), JsonMemberPolicy::Reject).expect("closed emoji fixture")
}

fn face(fixture: &Value, key: &str) -> Font<'static> {
    let path = fixture[key].as_str().expect("face path");
    Font::from_bytes(read(path), 0).unwrap_or_else(|| panic!("{path}: not a face"))
}

fn cases(fixture: &Value) -> Vec<Case> {
    let texts = |value: &Value| value.as_array().expect("list").iter().map(|item| item.as_str().expect("text").to_string()).collect::<Vec<_>>();
    let named = |name: &String| match name.as_str() {
        "colour" => EmojiFace::Colour,
        "monochrome" => EmojiFace::Monochrome,
        "placeholder" => EmojiFace::Placeholder,
        other => panic!("unknown face {other}"),
    };
    let rows = fixture["cases"].as_array().expect("cases").iter();
    rows.map(|row| Case { id: row["id"].as_str().expect("id").to_string(), text: row["text"].as_str().expect("text").to_string(), clusters: texts(&row["clusters"]), faces: texts(&row["faces"]).iter().map(named).collect() }).collect()
}

#[test]
fn every_shared_case_is_split_and_drawn_by_the_same_faces() {
    let fixture = fixture();
    let (colour, outline, label) = (face(&fixture, "colour"), face(&fixture, "outline"), face(&fixture, "label"));
    let faces = EmojiFaces { colour: &colour, outline: Some(&outline), label: &label };
    for case in cases(&fixture) {
        assert_eq!(emoji_clusters(&case.text), case.clusters, "{}", case.id);
        let drawn: Vec<EmojiFace> = emoji_clusters(&case.text).iter().map(|cluster| emoji_face(&faces, cluster)).collect();
        assert_eq!(drawn, case.faces, "{}", case.id);
        let svg = emoji_svg(&faces, &case.text, 44.0, 2.0);
        assert!(svg.contains(if case.faces.contains(&EmojiFace::Colour) { "<image" } else { "<path" }), "{}", case.id);
    }
}

#[test]
fn without_the_outline_face_an_uncovered_cluster_is_a_visible_placeholder() {
    let fixture = fixture();
    let (colour, label) = (face(&fixture, "colour"), face(&fixture, "label"));
    let faces = EmojiFaces { colour: &colour, outline: None, label: &label };
    assert_eq!(emoji_face(&faces, "🧱️"), EmojiFace::Placeholder);
    assert!(emoji_svg(&faces, "🧱️", 44.0, 2.0).contains("stroke=\"currentColor\""));
}
