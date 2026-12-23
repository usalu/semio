//! 🧪️ Mesh asset declarations against the files on disk and the mesh catalogs; upload sorting; notices.

use super::*;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find(|path| path.join("🧰️framework").is_dir()).expect("repository root").to_path_buf()
}

#[test]
fn every_mesh_asset_declaration_matches_its_file() {
    for (url, name, size_bytes, sha256) in MESH_ASSETS {
        let bytes = std::fs::read(root().join(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(bytes.len() as u64, *size_bytes, "{url}");
        assert_eq!(semio_framework_hash::sha256_hex(&bytes), *sha256, "{url}");
        assert!(bytes.starts_with(b"glTF"), "{url}");
        assert!(!url.contains("collider"), "{url}");
    }
}

#[test]
fn a_catalog_mesh_resolves_only_once_the_host_delivered_it() {
    let (url, name, _, _) = MESH_ASSETS[0];
    assert_eq!(mesh_bytes(url), None);
    let bytes = std::fs::read(root().join(name)).expect("mesh");
    semio_plugin::reactor::admit_package_assets_for_testing(vec![(name.to_string(), bytes.clone())]);
    assert_eq!(mesh_bytes(url).as_deref(), Some(bytes.as_slice()));
    assert_eq!(mesh_bytes("/mesh/unknown.glb"), None);
}

#[test]
fn uploads_are_sorted_by_content_and_name() {
    assert_eq!(upload("a.glb", "data:application/octet-stream;base64,Z2xURg=="), Some(Upload::Part(b"glTF".to_vec())));
    assert_eq!(upload("a.gltf", "{}"), Some(Upload::Part(b"{}".to_vec())));
    assert_eq!(upload("a.zip", "data:application/zip;base64,UEs="), Some(Upload::Archive(b"PK".to_vec())));
    assert_eq!(upload("a.json", "data:application/json;base64,e30="), Some(Upload::Document("{}".into())));
    assert_eq!(upload("a.json", "data:broken"), None);
    assert_eq!(part_name("dir/capsule.v2.glb"), "capsule.v2");
}

#[test]
fn notices_speak_english_and_german_and_no_other_language() {
    assert_eq!(language("de-CH"), Some(Language::De));
    assert_eq!(language("fr"), None);
    assert_eq!(loss_notice(&[], 0, Language::En), None);
    assert!(loss_notice(&[], 2, Language::De).expect("notice").starts_with("2 Zielvolumen"));
}
