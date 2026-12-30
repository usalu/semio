use super::*;

fn representation(id: &str, mesh_url: Option<&str>) -> BlockRepresentation {
    BlockRepresentation { id: id.into(), name: id.into(), mesh_url: mesh_url.map(Into::into), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() }
}

#[test]
fn the_first_representation_with_a_mesh_is_exported() {
    let representations = [representation("a", None), representation("b", Some("data:model/gltf-binary;base64,AA==")), representation("c", Some("x"))];
    assert_eq!(exported_representation(&representations).map(|found| found.id.as_str()), Some("b"));
    assert_eq!(exported_representation(&representations[..1]).map(|found| found.id.as_str()), Some("a"));
    assert!(export_representation(&[], AssemblyFormat::Obj).is_err());
}

#[test]
fn a_representation_without_geometry_is_refused_by_name() {
    for url in [None, Some("data:model/gltf-binary;base64,AAAA"), Some("/mesh/none.glb")] {
        let refusal = export_representation(&[representation("a", url)], AssemblyFormat::Stl).expect_err("no stand-in");
        assert!(refusal.contains('a'), "{refusal}");
    }
}

#[test]
fn the_notice_names_what_stayed_behind_in_both_languages() {
    let english = mesh_notice(&[], 3, 2, Templates::Vortices, Language::En).expect("notice");
    assert!(english.contains('2') && english.contains("vortex"));
    let german = mesh_notice(&[], 0, 4, Templates::Grips, Language::De).expect("notice");
    assert!(german.contains("Griffvorlage"));
    assert_eq!(mesh_notice(&[], 0, 0, Templates::Grips, Language::En), None);
}

#[test]
fn a_part_takes_the_next_free_id_and_the_file_stem_as_name() {
    let triangle = include_bytes!("../../../../../🧩️puzzle/🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/🔺️triangle.gltf");
    let representation = part_representation("dir/Triangle.gltf", triangle, &["representation-1"]).expect("part");
    assert_eq!((representation.id.as_str(), representation.name.as_str()), ("representation-2", "Triangle"));
    assert!(representation.mesh_url.as_deref().is_some_and(|url| url.starts_with("data:model/gltf-binary;base64,")));
    assert!(part_representation("x.glb", b"glTF", &[]).is_err());
}

#[test]
fn a_small_file_downloads_inline_and_a_large_one_streams() {
    let inline = publication("a.json".into(), "json", b"{}", Some("note".into())).expect("inline");
    assert!(matches!(inline, Publication::Inline(effects) if effects.len() == 2));
    let streamed = publication("a.glb".into(), "glb", &vec![0u8; semio_framework_trace::GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES + 1], None).expect("streamed");
    assert!(matches!(streamed, Publication::Segmented(_)));
}

#[test]
fn an_oversized_payload_is_refused_before_decoding() {
    assert_eq!(opened("a.glb", &"a".repeat(IMPORT_PAYLOAD_BYTES + 1)), Err(Refusal::TooLarge));
}

#[test]
fn imported_files_respect_the_decoded_byte_limit() {
    let at_limit = "x".repeat(IMPORT_FILE_BYTES);
    let over_limit = "x".repeat(IMPORT_FILE_BYTES + 1);
    assert_eq!(raw_bytes(&at_limit).expect("limit").len(), IMPORT_FILE_BYTES);
    assert_eq!(raw_bytes(&over_limit), Err(Refusal::TooLarge));
    assert_eq!(opened("a.txt", &over_limit), Err(Refusal::TooLarge));
    let encoded = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(over_limit.as_bytes()));
    assert_eq!(raw_bytes(&encoded), Err(Refusal::TooLarge));
    assert_eq!(opened("a.glb", &encoded), Err(Refusal::TooLarge));
}

#[test]
fn upload_fixture_matches_third_party_json() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️upload.json")).expect("fixture");
    let payload = fixture["payload"].as_str().expect("payload");
    let expected: serde_json::Value = serde_json::from_str(fixture["decoded"].as_str().expect("decoded")).expect("expected JSON");
    let bytes = raw_bytes(payload).expect("decoded bytes");
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&bytes).expect("actual JSON"), expected);
    assert_eq!(opened("a.json", payload), Ok(Upload::Document(fixture["decoded"].as_str().unwrap().into())));
}

#[test]
fn exported_surface_files_can_be_imported_as_representations() {
    let triangle = include_bytes!("../../../../../🧩️puzzle/🔨️modules/🧩️assembly/🧪️tests/🧫️fixtures/🔺️triangle.gltf");
    let original = part_representation("triangle.gltf", triangle, &[]).unwrap();
    for format in [AssemblyFormat::Obj, AssemblyFormat::Stl, AssemblyFormat::Ply] {
        let file = export_representation(&[original.clone()], format).unwrap();
        let name = format!("triangle.{}", format.extension());
        let payload = format!("data:application/octet-stream;base64,{}", semio_framework_io_base64::base64_standard_encode(&file.bytes));
        assert_eq!(opened(&name, &payload), Ok(Upload::Part(file.bytes.clone())));
        let imported = part_representation(&name, &file.bytes, &[]).expect("import representation");
        let again = export_representation(&[imported], AssemblyFormat::Glb).unwrap();
        assert!(again.losses.is_empty());
    }
}


#[test]
fn browser_file_base64_uses_the_same_strict_bytes_for_open_and_raw_read() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️upload.json")).unwrap();
    for row in fixture["base64Transport"].as_array().unwrap() {
        let payload = row["payload"].as_str().unwrap();
        if let Some(expected) = row["decoded"].as_array() {
            let bytes: Vec<u8> = expected.iter().map(|value| u8::try_from(value.as_u64().unwrap()).unwrap()).collect();
            assert_eq!(raw_bytes(payload).unwrap(), bytes, "{}", row["id"]);
            assert_eq!(opened("picked.glb", payload), Ok(Upload::Part(bytes)), "{}", row["id"]);
        } else if row["plain"].as_bool() != Some(true) {
            assert_eq!(raw_bytes(payload), Err(Refusal::Unreadable), "{}", row["id"]);
            assert_eq!(opened("picked.zip", payload), Err(Refusal::Unreadable), "{}", row["id"]);
        }
    }
}
