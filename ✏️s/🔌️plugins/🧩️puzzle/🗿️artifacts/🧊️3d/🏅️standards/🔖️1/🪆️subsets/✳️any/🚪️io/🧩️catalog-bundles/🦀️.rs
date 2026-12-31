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
    let bundle::CatalogBundleView { catalog, mut meshes } = bundle::CatalogBundle::decode_inline(bytes, CATALOG_MANIFEST_BYTES)?;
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

/// 🧷️ Binds host-staged byte roots to exactly the archive references in the original manifest.
pub fn resolve_host_staged_catalog(manifest: &str, assets: &str) -> Result<Value, &'static str> {
    use semio_framework_replication_mutation::StoredReference;
    if manifest.len() > CATALOG_MANIFEST_BYTES || assets.len() > CATALOG_MANIFEST_BYTES { return Err("catalog-manifest-budget-exceeded"); }
    let mut fragment = parse(manifest, JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-archive-manifest")?;
    let mut assets = parse(assets, JsonMemberPolicy::Reject).map_err(|_| "invalid-catalog-asset-map")?;
    let assets = assets.as_object_mut().ok_or("invalid-catalog-asset-map")?;
    if fragment.get("schema").and_then(Value::as_str) != Some("manifest") { return Err("invalid-catalog-archive-schema"); }
    let kinds = fragment.get_mut("objectKinds").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-kind")?;
    let [kind] = kinds.as_mut_slice() else { return Err("invalid-catalog-archive-kind"); };
    let rows = kind.get_mut("representations").and_then(Value::as_array_mut).ok_or("invalid-catalog-archive-representations")?;
    if rows.len() > bundle::MAX_SOURCES || assets.len() > bundle::MAX_SOURCES { return Err("representation-budget-exceeded"); }
    if assets.is_empty() { return Err("missing-catalog-asset"); }
    for (index, row) in rows.iter_mut().enumerate() {
        let url = row.get_mut("url").ok_or("invalid-catalog-asset-url")?;
        let source = url.as_str().ok_or("invalid-catalog-asset-url")?;
        match bundle::referenced_slot(source)? {
            Some(slot) if slot != index => return Err("misplaced-catalog-asset-reference"),
            Some(slot) => {
                let value = assets.remove(&slot.to_string()).ok_or("missing-catalog-asset")?;
                let text = value.as_str().ok_or("invalid-catalog-asset-reference")?;
                let line = text.strip_prefix("semio-blob:").ok_or("invalid-catalog-asset-reference")?;
                let parsed = StoredReference::parse(line).ok_or("invalid-catalog-asset-reference")?;
                let [StoredReference::Bytes(reference)] = parsed.as_slice() else { return Err("invalid-catalog-asset-reference"); };
                if StoredReference::line(&[(*reference).into()]).as_deref() != Some(line) { return Err("invalid-catalog-asset-reference"); }
                *url = value;
            }
            None => bundle::validate_unattached_url(source)?,
        }
    }
    if !assets.is_empty() { return Err("unreferenced-catalog-asset"); }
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
    assert_eq!(bundle::MAX_INLINE_GLB_BYTES, law["inlineMeshLimit"].as_u64().unwrap() as usize);
    assert_eq!(bundle::MAX_ARCHIVE_GLB_BYTES, law["storedMeshLimit"].as_u64().unwrap() as usize);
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

#[cfg(test)]
#[test]
fn host_staged_assets_bind_only_declared_ordinals() {
    use semio_framework_replication_mutation::{ByteTreeWriter, StoredReference};
    let mut writer = ByteTreeWriter::default();
    writer.push(b"mesh", &mut |_, _| {}).unwrap();
    let reference = writer.finish(&mut |_, _| {}).unwrap();
    let url = format!("semio-blob:{}", StoredReference::line(&[reference.into()]).unwrap());
    let manifest = r#"{"schema":"manifest","objectKinds":[{"id":"one","coordinate":-0.0,"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
    let assets = format!(r#"{{"1":"{url}"}}"#);
    let value = resolve_host_staged_catalog(manifest, &assets).unwrap();
    assert_eq!(value["objectKinds"][0]["representations"][1]["url"].as_str(), Some(url.as_str()));
    let mut oracle: serde_json::Value = serde_json::from_str(manifest).unwrap();
    oracle["objectKinds"][0]["representations"][1]["url"] = serde_json::Value::String(url.clone());
    let actual: serde_json::Value = serde_json::from_str(&value.to_string()).unwrap();
    assert_eq!(actual, oracle);
    assert!(actual["objectKinds"][0]["coordinate"].as_f64().unwrap().is_sign_negative());
    for invalid in ["{}".to_owned(), format!(r#"{{"01":"{url}"}}"#), format!(r#"{{"1":"{url}","2":"{url}"}}"#), format!(r#"{{"1":"{url}","1":"{url}"}}"#), r#"{"1":"semio-blob:bad"}"#.to_owned()] {
        assert!(resolve_host_staged_catalog(manifest, &invalid).is_err(), "{invalid}");
    }
    let forged = manifest.replace("semio-catalog:meshes/1.glb", &url);
    assert!(resolve_host_staged_catalog(&forged, "{}").is_err());
    assert!(resolve_host_staged_catalog(&manifest.replace("meshes/1.glb", "meshes/0.glb"), &assets).is_err());
}
