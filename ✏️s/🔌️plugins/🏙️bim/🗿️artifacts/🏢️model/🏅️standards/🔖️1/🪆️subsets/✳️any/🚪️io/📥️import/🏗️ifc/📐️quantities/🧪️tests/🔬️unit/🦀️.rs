//! 🧪️ The quantity check against the language-neutral fixture, whose numbers `🔮️oracle` derives from the dimensions alone.

use semio_s_artifact_bim_model_ifc_quantity_check::{Check, Mismatch};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::ElementQuantity;
use semio_s_artifact_stdio_contract::part21::parse_part21;
use std::collections::BTreeMap;

#[test]
fn only_a_quantity_beyond_the_tolerance_is_reported() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON");
    let number = |value: &serde_json::Value| value.as_f64().expect("a number");
    let document = parse_part21(fixture["text"].as_str().expect("text")).expect("the text is Part-21");
    let id = fixture["element"]["id"].as_str().expect("id").to_string();
    let ids = BTreeMap::from([(fixture["element"]["ifc"].as_u64().expect("ifc"), id.clone())]);
    let row = &fixture["row"];
    let mut measured = ElementQuantity { length: number(&row["length"]), height: number(&row["height"]), gross_side_area: number(&row["gross_side_area"]), net_volume: number(&row["net_volume"]), ..ElementQuantity::default() };
    let check = Check::new(&document);
    assert!(check.all(&ids, &BTreeMap::from([(id.clone(), measured.clone())])).is_empty());
    assert_eq!(fixture["changed"]["field"], "net_volume");
    measured.net_volume = number(&fixture["changed"]["value"]);
    let expected: Vec<Mismatch> = fixture["expected"].as_array().expect("expected").iter().map(|row| Mismatch { element: id.clone(), set: row["set"].as_str().expect("set").to_string(), quantity: row["quantity"].as_str().expect("quantity").to_string(), file: number(&row["file"]), computed: number(&row["computed"]) }).collect();
    let found = check.all(&ids, &BTreeMap::from([(id, measured)]));
    assert_eq!(found, expected);
    for language in ["en", "de"] {
        assert!(found[0].message(language).expect("a sentence").contains("Qto_WallBaseQuantities.NetVolume"));
    }
    assert_eq!(found[0].message("fr"), None);
}
