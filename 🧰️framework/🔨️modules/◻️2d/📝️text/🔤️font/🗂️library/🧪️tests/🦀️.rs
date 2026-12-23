//! 🧪️ Family grouping, face stand-ins and admission against the shared cases.
use super::*;

fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn faces(cases: &serde_json::Value) -> Vec<FontIdentity> {
    cases["faces"].as_array().unwrap().iter().map(|row| FontIdentity {
        family: row["family"].as_str().unwrap().into(),
        style: row["style"].as_str().unwrap().into(),
        weight: row["weight"].as_u64().unwrap() as u16,
        italic: row["italic"].as_bool().unwrap(),
        outlines: FontOutlines::TrueType,
        embedding: FontEmbedding::Installable,
        glyphs: 1,
    }).collect()
}

#[test]
fn families_and_stand_ins_follow_the_shared_cases() {
    let cases = cases();
    let families = font_families(&faces(&cases));
    assert_eq!(families.len(), cases["families"].as_array().unwrap().len());
    for (family, row) in families.iter().zip(cases["families"].as_array().unwrap()) {
        assert_eq!(family.name, row["name"].as_str().unwrap());
        assert_eq!(family.faces.iter().map(|face| face.face as u64).collect::<Vec<_>>(), row["faces"].as_array().unwrap().iter().map(|face| face.as_u64().unwrap()).collect::<Vec<_>>());
    }
    for row in cases["choices"].as_array().unwrap() {
        let choice = choose_face(&families, row["family"].as_str().unwrap(), row["weight"].as_u64().unwrap() as u16, row["italic"].as_bool().unwrap(), "Alpha").unwrap();
        assert_eq!(choice.face as u64, row["face"].as_u64().unwrap());
        assert_eq!(choice.notice.is_some(), row["notice"].as_bool().unwrap());
    }
}

#[test]
fn admission_refuses_duplicates_and_every_refusal_speaks_both_languages() {
    let source = semio_framework_2d_text_font_testing::bytes("🚀️anta/🏛️latin/📖️regular");
    let admitted = admit_font(&source, &[], 0).unwrap();
    assert_eq!(admit_font(&source, std::slice::from_ref(&admitted), source.len()), Err("font.duplicate"));
    assert_eq!(admit_font(&source, &[], MAX_DOCUMENT_FONT_BYTES), Err("font.document-full"));
    for code in cases()["refusals"].as_array().unwrap() {
        let message = font_refusal(code.as_str().unwrap());
        assert!(!message.en.is_empty() && !message.de.is_empty() && message.en != message.de);
    }
}
