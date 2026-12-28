//! 🪪️ Font identities of shipped files and the refusal of hostile ones, checked against ttf-parser.
use super::*;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

#[test]
fn shipped_font_files_state_the_identity_an_independent_parser_reads() {
    let framework = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../..");
    for row in law()["faces"].as_array().unwrap() {
        let bytes = std::fs::read(framework.join(row["file"].as_str().unwrap())).unwrap();
        let identity = font_identity(&bytes).unwrap();
        let independent = ttf_parser::Face::parse(&bytes, 0).unwrap();
        assert_eq!((identity.family.as_str(), identity.style.as_str()), (row["family"].as_str().unwrap(), row["style"].as_str().unwrap()), "{}", row["file"]);
        assert_eq!((u64::from(identity.weight), identity.italic), (row["weight"].as_u64().unwrap(), row["italic"].as_bool().unwrap()), "{}", row["file"]);
        assert_eq!(identity.outlines == FontOutlines::Cff, row["outlines"] == "cff", "{}", row["file"]);
        assert_eq!(identity.embedding, FontEmbedding::Installable, "{}", row["file"]);
        assert_eq!((identity.glyphs, identity.weight, identity.italic), (independent.number_of_glyphs(), independent.weight().to_number(), independent.is_italic()), "{}", row["file"]);
    }
}

#[test]
fn files_out_of_bounds_are_refused_with_a_stable_code() {
    for row in law()["refused"].as_array().unwrap() {
        let bytes: Vec<u8> = serde_json::from_value(row["bytes"].clone()).unwrap();
        assert_eq!(font_identity(&bytes).unwrap_err(), row["code"].as_str().unwrap(), "{}", row["name"]);
    }
}
