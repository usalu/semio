use super::*;
use semio_framework_pack_json::Value;

fn fixture() -> Value {
    semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()
}

fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap()
}

#[test]
fn mesh_payloads_amount_to_the_shared_fixture_rows() {
    let fixture = fixture();
    for row in fixture["rows"].as_array().unwrap() {
        let input = ImportMesh { name: text(row, "name").into(), payload: text(row, "payload").into() };
        let snapshot = Block3dSnapshot::default();
        match import_mesh_emit(&input, &snapshot) {
            Ok(emit) => {
                let [Block3dMutation::CreateRepresentation(created)] = emit.artifact_mutations.as_slice() else { panic!("{}: expected one representation edit", text(row, "id")) };
                let expected = &row["representation"];
                assert_eq!(created.representation.name, text(expected, "name"), "{}", text(row, "id"));
                assert!(created.representation.mesh_url.as_deref().is_some_and(|url| url.starts_with(text(expected, "urlPrefix"))), "{}", text(row, "id"));
            }
            Err(refusal) => assert_eq!(format!("{refusal:?}"), text(row, "refusal"), "{}", text(row, "id")),
        }
        assert!(snapshot.representations.is_empty());
    }
}

#[test]
fn every_answer_speaks_the_view_language_and_only_a_stored_mesh_adds_a_notice() {
    let fixture = fixture();
    for row in fixture["rows"].as_array().unwrap() {
        let input = ImportMesh { name: text(row, "name").into(), payload: text(row, "payload").into() };
        for locale in ["en", "de"] {
            let emit = import_mesh_answer(&input, &Block3dSnapshot::default(), locale);
            let stored = row["representation"]["stored"].as_bool().unwrap_or(false);
            let refused = row["refusal"].as_str().is_some();
            assert_eq!(emit.effects.len(), usize::from(stored || refused), "{}", text(row, "id"));
            assert_eq!(emit.artifact_mutations.len(), usize::from(!refused), "{}", text(row, "id"));
        }
    }
}

#[test]
fn limits_and_extensions_match_the_shared_fixture() {
    let fixture = fixture();
    assert_eq!(fixture["limits"]["fileBytes"].as_u64().unwrap() as usize, semio_s_plugin_block_exchange::MESH_FILE_BYTES);
    assert_eq!(fixture["limits"]["inlineBytes"].as_u64().unwrap() as usize, semio_s_plugin_block_exchange::MESH_INLINE_BYTES);
    let extensions: Vec<&str> = fixture["extensions"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(extensions, semio_s_plugin_block_exchange::MESH_EXTENSIONS);
}
