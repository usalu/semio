//! 📥️ Restores exact GLBs from one portable Block3D catalog.

#[path = "../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod bundle;

#[path = "🧳️staged/🦀️.rs"]
pub mod staged;

use semio_framework_pack_json::{JsonMemberPolicy, Value, parse};

/// 📦️ Maximum encoded file extent of a portable Block-to-Puzzle catalog.
pub const CATALOG_ARCHIVE_BYTES: usize = bundle::MAX_BYTES;
/// 📄️ Maximum extent of the unexpanded catalog manifest.
pub const CATALOG_MANIFEST_BYTES: usize = bundle::PUZZLE3D_MANIFEST_BYTES;

/// 🧩️ Restores all intrinsic mesh URLs before an atomic Puzzle catalog edit can be prepared.
pub fn decode_catalog_bundle(bytes: &[u8]) -> Result<Value, &'static str> {
    let bundle::CatalogBundleView { catalog, mut meshes } = bundle::CatalogBundle::decode(bytes, CATALOG_MANIFEST_BYTES)?;
    let mut fragment = parse(catalog, JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-archive-manifest")?;
    if fragment.get("schema").and_then(Value::as_str) != Some("manifest") {
        return Err("invalid-catalog-archive-schema");
    }
    let kinds = fragment.get_mut("objectKinds").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-kind")?;
    let [kind] = kinds.as_mut_slice() else { return Err("invalid-catalog-archive-kind"); };
    let representations = kind.get_mut("representations").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
    if representations.len() > bundle::MAX_SOURCES { return Err("representation-budget-exceeded"); }
    let mut attachments = Vec::with_capacity(meshes.len());
    for (index, row) in representations.iter_mut().enumerate() {
        let url = row.get_mut("url").ok_or("invalid-catalog-asset-url")?;
        let source = url.as_str().ok_or("invalid-catalog-asset-url")?;
        if let Some(mesh) = bundle::take_referenced_mesh(index, source, &mut meshes)? {
            attachments.push((url, mesh));
        }
    }
    if !meshes.is_empty() { return Err("unreferenced-catalog-asset"); }
    for (url, mesh) in attachments {
        *url = Value::String(bundle::mesh_data_url(mesh)?);
    }
    Ok(fragment)
}

#[cfg(test)]
#[test]
fn restores_exact_glbs_and_rejects_unowned_portable_members() {
    use semio_framework_pack_json::{array, json};
    let fixture = parse(include_str!("../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json"), JsonMemberPolicy::Reject).unwrap();
    let law = &fixture["portableCatalog"];
    let glb = bundle::fixture_triangle(&law["mesh"]);
    assert_eq!(CATALOG_ARCHIVE_BYTES, law["archiveLimit"].as_u64().unwrap() as usize);
    assert_eq!(CATALOG_MANIFEST_BYTES, law["manifestLimit"].as_u64().unwrap() as usize);
    assert_eq!(bundle::MAX_GLB_BYTES, law["meshLimit"].as_u64().unwrap() as usize);
    let public = law["portableUrl"].as_str().unwrap();
    for case in law["cases"].as_array().unwrap() {
        let references = case["manifestOrdinals"].as_array().unwrap();
        let representations = [
            json!({"id":"metadata","url":""}),
            json!({"id":"primary","url":bundle::reference(references[0].as_u64().unwrap() as usize)}),
            json!({"id":"shared","url":public}),
            json!({"id":"alternate","url":bundle::reference(references[1].as_u64().unwrap() as usize)}),
        ];
        let catalog = json!({"schema":"manifest","objectKinds":[{"id":"portable","representations":array(representations)}]}).to_string();
        let meshes = case["members"].as_array().unwrap().iter().map(|ordinal| (ordinal.as_u64().unwrap() as usize, glb.clone())).collect();
        let bytes = bundle::CatalogBundle { catalog, meshes }.encode(CATALOG_MANIFEST_BYTES).unwrap();
        let result = decode_catalog_bundle(&bytes);
        assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
        if let Ok(value) = result {
            let representations = value["objectKinds"].as_array().unwrap()[0]["representations"].as_array().unwrap();
            assert_eq!(representations[2]["url"].as_str(), Some(public));
            for ordinal in [1, 3] {
                let payload = representations[ordinal]["url"].as_str().unwrap().strip_prefix(bundle::GLB_DATA_PREFIX).unwrap();
                assert_eq!(semio_framework_value::base64_standard_decode(payload).unwrap(), glb);
            }
        }
    }
}
