//! 🧪️ The material surface styles against the language-neutral fixture, which `🔮️oracle` checks without this crate.

use semio_s_artifact_bim_model_ifc_styles::{apply, read, Colour};
use semio_s_artifact_stdio_contract::part21::{parse_part21, write_part21, Part21Document};
use std::collections::BTreeMap;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

fn document(text: &str) -> Part21Document {
    parse_part21(text).expect("the text is Part-21")
}

fn rgb(value: &serde_json::Value) -> [f64; 3] {
    [0, 1, 2].map(|at| value[at].as_f64().expect("a channel"))
}

fn colours(fixture: &serde_json::Value) -> Vec<Colour> {
    fixture["colours"].as_array().expect("colours").iter().map(|row| Colour { material: row["material"].as_u64().expect("material"), name: row["name"].as_str().expect("name").to_string(), rgb: rgb(&row["rgb"]) }).collect()
}

#[test]
fn the_styles_of_the_fixture_are_appended_and_read_back() {
    let fixture = fixture();
    let base = fixture["document"].as_str().expect("document");
    for (schema, modern) in [("ifc4", true), ("ifc2x3", false)] {
        let mut styled = document(base);
        apply(&mut styled, modern, &colours(&fixture));
        let records: String = fixture["appended"][schema].as_array().expect("records").iter().map(|row| row.as_str().expect("a record")).collect::<Vec<_>>().join("\n");
        let expected = document(&base.replace("ENDSEC;\nEND-ISO", &format!("{records}\nENDSEC;\nEND-ISO")));
        assert_eq!(styled.instances, expected.instances, "{schema}");
        let back = read(&document(&write_part21(&styled)));
        let want: BTreeMap<u64, [f64; 3]> = colours(&fixture).into_iter().map(|colour| (colour.material, colour.rgb)).collect();
        assert_eq!(back, want, "{schema}");
    }
}

#[test]
fn the_colour_of_a_styled_body_is_the_colour_of_its_material() {
    let fixture = fixture();
    let foreign = &fixture["foreign"];
    let want: BTreeMap<u64, [f64; 3]> = foreign["colours"].as_object().expect("colours").iter().map(|(id, value)| (id.parse().expect("an id"), rgb(value))).collect();
    assert_eq!(read(&document(foreign["text"].as_str().expect("text"))), want);
}
