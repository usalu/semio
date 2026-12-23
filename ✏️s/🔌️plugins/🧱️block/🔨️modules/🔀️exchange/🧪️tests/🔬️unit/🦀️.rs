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
fn a_representation_without_geometry_is_a_reported_box() {
    let exported = export_representation(&[representation("a", None)], AssemblyFormat::Stl).expect("stl");
    assert_eq!(exported.losses.iter().map(|loss| loss.kind).collect::<Vec<_>>(), vec![LossKind::MissingGeometry]);
}

#[test]
fn the_notice_names_what_stayed_behind_in_both_languages() {
    let english = mesh_notice(&[], 3, 2, Templates::Vortices, Language::En).expect("notice");
    assert!(english.contains('2') && english.contains("vortex"));
    let german = mesh_notice(&[], 1, 4, Templates::Grips, Language::De).expect("notice");
    assert!(german.contains("Griffvorlage"));
    assert_eq!(mesh_notice(&[], 1, 0, Templates::Grips, Language::En), None);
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
