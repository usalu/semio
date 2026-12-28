//! 🗂️ Admission, families, stand-ins and previews follow the shared cases; admitted files also parse with ttf-parser.
use super::*;

fn law() -> serde_json::Value { serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap() }

fn permitted(bytes: &[u8], permission: u16) -> Vec<u8> {
    let mut copy = bytes.to_vec();
    for index in 0..usize::from(u16::from_be_bytes([copy[4], copy[5]])) {
        let record = 12 + index * 16;
        if &copy[record..record + 4] == b"OS/2" {
            let at = u32::from_be_bytes(copy[record + 8..record + 12].try_into().unwrap()) as usize + 8;
            copy[at..at + 2].copy_from_slice(&permission.to_be_bytes());
        }
    }
    copy
}

#[test]
fn families_previews_and_stand_ins_follow_the_shared_cases() {
    let law = law();
    let faces = law["faces"].as_array().unwrap().iter().map(|face| FontIdentity { family: face["family"].as_str().unwrap().into(), style: face["style"].as_str().unwrap().into(), weight: face["weight"].as_u64().unwrap() as u16, italic: face["italic"].as_bool().unwrap(), outlines: FontOutlines::TrueType, embedding: FontEmbedding::Installable, glyphs: 1 }).collect::<Vec<_>>();
    let families = font_families(&faces);
    for (family, expected) in families.iter().zip(law["families"].as_array().unwrap()) {
        assert_eq!(family.name, expected["name"].as_str().unwrap());
        assert_eq!(family.faces.iter().map(|face| face.face as u64).collect::<Vec<_>>(), expected["order"].as_array().unwrap().iter().map(|face| face.as_u64().unwrap()).collect::<Vec<_>>());
        assert_eq!(preview_line(family).map(|(face, text)| (face as u64, text)), Some((law["preview"][&family.name].as_u64().unwrap(), family.name.as_str())));
    }
    for row in law["choices"].as_array().unwrap() {
        let choice = choose_face(&families, row["family"].as_str().unwrap(), row["weight"].as_u64().unwrap() as u16, row["italic"].as_bool().unwrap(), "Fallback").unwrap();
        assert_eq!(choice.face as u64, row["face"].as_u64().unwrap(), "{row}");
        assert_eq!(choice.notice.map(|notice| notice.en.contains("missing")), row["notice"].as_str().map(|kind| kind == "missing"), "{row}");
    }
    assert!(choose_face(&families, "Gone", 400, false, "Gone").is_none());
}

#[test]
fn untrusted_files_are_admitted_by_bounds_licence_and_document_budget() {
    let framework = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../..");
    let law = law();
    for file in law["accepted"].as_array().unwrap() {
        let bytes = std::fs::read(framework.join(file.as_str().unwrap())).unwrap();
        let identity = admit_font(&bytes, &[], 0).unwrap();
        assert_eq!(identity.glyphs, ttf_parser::Face::parse(&bytes, 0).unwrap().number_of_glyphs());
        assert_eq!(admit_font(&bytes, std::slice::from_ref(&identity), bytes.len()), Err("font.duplicate"));
        assert_eq!(admit_font(&bytes, &[], MAX_DOCUMENT_FONT_BYTES), Err("font.document-full"));
        assert_eq!(admit_font(&bytes[..bytes.len() - 1024], &[], 0), Err("font.truncated"));
        for row in law["permissions"].as_array().unwrap() {
            let changed = permitted(&bytes, row["fsType"].as_u64().unwrap() as u16);
            assert_eq!(admit_font(&changed, &[], 0).err(), row["code"].as_str(), "{row}");
        }
    }
}

#[test]
fn every_refusal_is_said_in_english_and_german() {
    for code in law()["refusals"].as_array().unwrap() {
        let message = font_refusal(code.as_str().unwrap());
        assert!(!message.en.is_empty() && message.en != message.de);
    }
}
