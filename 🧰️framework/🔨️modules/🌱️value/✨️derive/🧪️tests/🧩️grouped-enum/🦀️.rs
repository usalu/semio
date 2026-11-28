//! 🧩️ A `#[value(grouped)]` parent enum has exactly the wire form of the flat enum over the same tags: group variants forward every value, path and edit operation and own no tag themselves. The flat enum and serde are the independent oracles.

use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueEdit};

#[derive(Debug, Clone, PartialEq, ToValue, FromValue, serde::Serialize, serde::Deserialize)]
#[value(rename_all = "camelCase")]
struct DeckSpan { index: usize, span: f64 }

#[derive(Debug, Clone, PartialEq, ToValue, FromValue, serde::Serialize, serde::Deserialize)]
struct Index { index: usize }

#[derive(Debug, Clone, PartialEq, ToValue, FromValue, serde::Serialize, serde::Deserialize)]
struct Ratio { ratio: f64 }

#[derive(Debug, Clone, PartialEq, ToValue, FromValue, serde::Serialize, serde::Deserialize)]
enum Flat {
    InsertDeck(DeckSpan),
    InsertTaper(Ratio),
    RemoveDeck(Index),
    RemoveTaper(Index),
}

#[derive(Debug, Clone, PartialEq, ToValue, FromValue)]
#[value(wire_variants)]
enum Decks {
    InsertDeck(DeckSpan),
    RemoveDeck(Index),
}

#[derive(Debug, Clone, PartialEq, ToValue, FromValue)]
#[value(wire_variants)]
enum Tapers {
    InsertTaper(Ratio),
    RemoveTaper(Index),
}

#[derive(Debug, Clone, PartialEq, ToValue, FromValue)]
#[value(grouped)]
enum Grouped {
    Decks(Decks),
    Tapers(Tapers),
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../🧪️tests/🧫️fixtures/🧩️grouped-enum/🔣️.json")).unwrap()
}

fn dsl(json: &serde_json::Value) -> DslValue {
    match json {
        serde_json::Value::Null => DslValue::Null,
        serde_json::Value::Bool(flag) => DslValue::Bool(*flag),
        serde_json::Value::Number(number) => number.as_u64().map(|integer| (integer as usize).to_value()).unwrap_or_else(|| number.as_f64().unwrap().to_value()),
        serde_json::Value::String(text) => DslValue::String(text.clone()),
        serde_json::Value::Array(items) => DslValue::Array(items.iter().map(dsl).collect()),
        serde_json::Value::Object(entries) => DslValue::Object(entries.iter().map(|(key, value)| (key.clone(), dsl(value))).collect()),
    }
}

#[test]
fn grouped_value_equals_the_flat_value_and_serde_for_every_row() {
    for row in fixture()["rows"].as_array().unwrap() {
        let json = &row["json"];
        let flat: Flat = serde_json::from_value(json.clone()).unwrap();
        let grouped = Grouped::from_value(dsl(json)).unwrap();
        assert_eq!(grouped.to_value(), flat.to_value(), "{json}");
        assert_eq!(grouped.to_value(), dsl(json), "{json}");
        assert_eq!(serde_json::to_value(&flat).unwrap(), *json);
        let group = row["group"].as_u64().unwrap();
        assert_eq!(matches!(grouped, Grouped::Decks(_)), group == 0, "{json}");
        assert_eq!(Grouped::from_value(grouped.to_value()), Ok(grouped));
    }
}

#[test]
fn grouped_value_refuses_what_the_flat_enum_refuses() {
    for row in fixture()["refusals"].as_array().unwrap() {
        let value = dsl(&row["json"]);
        assert!(Flat::from_value(value.clone()).is_err(), "{}", row["json"]);
        assert!(Grouped::from_value(value).is_err(), "{}", row["json"]);
    }
}

#[test]
fn grouped_paths_and_edits_forward_to_the_owning_group() {
    let mut grouped = Grouped::from_value(dsl(&serde_json::json!({ "InsertTaper": { "ratio": 0.25 } }))).unwrap();
    let mut flat = Flat::from_value(grouped.to_value()).unwrap();
    for path in [vec![], vec!["InsertTaper"], vec!["InsertTaper", "ratio"]] {
        assert_eq!(grouped.value_at_path(&path), flat.value_at_path(&path), "{path:?}");
        assert_eq!(grouped.value_shape_at_path(&path), flat.value_shape_at_path(&path), "{path:?}");
    }
    assert_eq!(grouped.value_key_at_path(&[], 0), flat.value_key_at_path(&[], 0));
    let edit = ValueEdit::Set(0.5f64.to_value());
    assert_eq!(grouped.edit_value_at_path(&["InsertTaper", "ratio"], edit.clone()), flat.edit_value_at_path(&["InsertTaper", "ratio"], edit));
    assert_eq!(grouped.to_value(), flat.to_value());
}

#[test]
fn wire_variants_claim_exactly_their_own_tags() {
    assert!(Decks::has_wire_variant("InsertDeck") && Decks::has_wire_variant("RemoveDeck"));
    assert!(!Decks::has_wire_variant("InsertTaper") && !Tapers::has_wire_variant("RemoveDeck"));
    assert!(Tapers::has_wire_variant("RemoveTaper"));
}
