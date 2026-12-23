use super::*;
use semio_s_artifact_layout_card_registry::contract::{CardChoice, CardField, CardMedia};

const fn label(en: &'static str) -> CardLabel {
    CardLabel { en, de: en }
}

const fn field(key: &'static str, kind: CardFieldKind, default: &'static str) -> CardField {
    CardField { key, label: label(key), kind, default }
}

static FIELDS: &[CardField] = &[
    field("title", CardFieldKind::Text { multiline: false, maximum_bytes: 16 }, "\"\""),
    field("body", CardFieldKind::Text { multiline: true, maximum_bytes: 64 }, "\"\""),
    field("size", CardFieldKind::Number { minimum: 1.0, maximum: 100.0, step: 1.0 }, "12"),
    field("bold", CardFieldKind::Flag, "false"),
    field("fill", CardFieldKind::Color, "\"#10203040\""),
    field("align", CardFieldKind::Choice { options: &[CardChoice { value: "left", label: label("Left") }, CardChoice { value: "right", label: label("Right") }] }, "\"left\""),
];

const fn row(descriptor: &'static CardDescriptor) -> CardEntry {
    CardEntry { descriptor, open: |_| panic!("vectors never draw") }
}

static PICTURE: CardDescriptor = CardDescriptor { kind: "picture", label: label("Picture"), description: label("Picture"), icon: "image", default_size: [1.0, 1.0], fields: FIELDS, media: &[CardMedia { mime: "image/png", extensions: &["png"] }] };
static TABLE: CardDescriptor = CardDescriptor { kind: "table", label: label("Table"), description: label("Table"), icon: "table", default_size: [1.0, 1.0], fields: &[], media: &[CardMedia { mime: "text/csv", extensions: &["csv"] }] };
static ROWS: &[CardEntry] = &[row(&PICTURE), row(&TABLE)];

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️edits.json")).unwrap()
}

#[test]
fn field_edits_follow_the_shared_vectors() {
    for vector in fixture()["edits"].as_array().unwrap() {
        let text = |key: &str| vector[key].as_str().unwrap();
        let result = edit_with(&PICTURE, text("content"), text("path"), text("value"));
        if vector["refused"] == true {
            assert!(result.is_err(), "{}", vector["name"]);
        } else {
            assert_eq!(result.unwrap().as_deref(), vector["expected"].as_str(), "{}", vector["name"]);
        }
    }
}

#[test]
fn chunk_edits_replace_the_shown_span_only() {
    let content = "{\"body\":\"one two\"}";
    let path = format!("body.chunk.4.7.{}", text_chunks::fingerprint(b"one two"));
    assert_eq!(edit_with(&PICTURE, content, &path, "three").unwrap().as_deref(), Some("{\"body\":\"one three\"}"));
    assert!(edit_with(&PICTURE, "{\"body\":\"changed\"}", &path, "three").is_err());
}

#[test]
fn dropped_files_pick_the_row_that_reads_them() {
    for drop in fixture()["drops"].as_array().unwrap() {
        let row = for_media_in(ROWS, drop["mime"].as_str().unwrap(), drop["name"].as_str().unwrap());
        assert_eq!(row.map(|row| row.descriptor.kind), drop["kind"].as_str(), "{drop}");
    }
    assert_eq!(data_url_mime("data:text/csv;base64,AA=="), "text/csv");
}

#[test]
fn every_registered_row_places_a_valid_empty_card() {
    for card in entries() {
        assert_eq!(from_catalogue_id(&catalogue_id(card)).map(|row| row.descriptor.kind), Some(card.descriptor.kind));
        let Frame::Card { card_kind, content, bounds, .. } = frame(card, "a".into(), "b".into(), 1.0, 2.0, None) else { panic!("card frame") };
        assert!(semio_s_artifact_layout_layout_model::validation::validate_card(&card_kind, &content).is_ok());
        assert_eq!([bounds.width, bounds.height], card.descriptor.default_size);
    }
}
