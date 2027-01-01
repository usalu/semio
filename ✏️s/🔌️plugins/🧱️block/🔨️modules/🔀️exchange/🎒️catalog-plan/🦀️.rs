//! 🎒️ A portable catalog plan whose retained bytes are resolved by the host.

use super::catalog_bundle;
use catalog_bundle::portable_catalog;
use semio_framework_pack_json::{array, json, Value};

pub enum AssetSource<'a> { Reference(&'a str), Base64(&'a str) }
pub struct Asset<'a> { pub ordinal: usize, pub source: AssetSource<'a>, bytes: usize }
pub struct Assets<'a> { pub rows: Vec<Asset<'a>> }

/// 🧮️ Validates authored sources and preserves their representation ordinals.
pub fn collect<'a>(urls: impl IntoIterator<Item = Option<&'a str>>) -> Result<Assets<'a>, &'static str> {
    let mut rows = Vec::new();
    let mut total = 0usize;
    let mut stored = false;
    for (ordinal, url) in urls.into_iter().enumerate() {
        if ordinal >= catalog_bundle::MAX_SOURCES { return Err("representation-budget-exceeded"); }
        let Some(url) = url else { continue; };
        let (source, bytes) = if catalog_bundle::is_stored_url(url) {
            let length = semio_s_plugin_block_exchange::mesh_reference::byte_file_length(url).ok_or("invalid-catalog-byte-file")?;
            let bytes = usize::try_from(length).map_err(|_| "catalog-asset-budget-exceeded")?;
            if bytes > portable_catalog::MESH_BYTES { return Err("catalog-asset-budget-exceeded"); }
            stored = true;
            (AssetSource::Reference(url), bytes)
        } else if let Some(encoded) = url.strip_prefix(catalog_bundle::GLB_DATA_PREFIX) {
            if encoded.len() > catalog_bundle::MAX_INLINE_GLB_BYTES.div_ceil(3) * 4 { return Err("catalog-asset-budget-exceeded"); }
            let bytes = semio_framework_value::base64_standard_decode(encoded).map_err(|_| "invalid-catalog-glb")?;
            catalog_bundle::validate_glb(&bytes)?;
            if catalog_bundle::mesh_data_url(&bytes)? != url { return Err("invalid-catalog-glb"); }
            let length = bytes.len();
            (AssetSource::Base64(encoded), length)
        } else {
            catalog_bundle::validate_unattached_url(url)?;
            continue;
        };
        total = total.checked_add(bytes).filter(|n| *n <= portable_catalog::STREAMED_ARCHIVE_BYTES).ok_or("catalog-archive-budget-exceeded")?;
        rows.push(Asset { ordinal, source, bytes });
    }
    if !stored { return Err("no-catalog-byte-file"); }
    Ok(Assets { rows })
}

/// 📦️ Emits the manifest-first plan only when its eventual ZIP fits the archive budget, including native data descriptors.
pub fn finish(catalog: String, catalog_limit: usize, assets: Assets<'_>, revision: [u8; 32]) -> Result<Value, &'static str> {
    if catalog.len() > catalog_limit { return Err("encoded-budget-exceeded"); }
    let entry_size = |name: &str, body: usize| body.checked_add(92 + 2 * name.len());
    let mut extent = entry_size("catalog.json", catalog.len()).and_then(|n| n.checked_add(22)).ok_or("catalog-archive-budget-exceeded")?;
    let mut entries = Vec::with_capacity(assets.rows.len() + 1);
    entries.push(json!({"path":"catalog.json", "text":catalog}));
    for row in assets.rows {
        let path = format!("meshes/{}.glb", row.ordinal);
        extent = entry_size(&path, row.bytes).and_then(|n| extent.checked_add(n)).filter(|n| *n <= portable_catalog::STREAMED_ARCHIVE_BYTES).ok_or("catalog-archive-budget-exceeded")?;
        entries.push(match row.source {
            AssetSource::Reference(reference) => json!({"path":path, "reference":reference}),
            AssetSource::Base64(base64) => json!({"path":path, "base64":base64}),
        });
    }
    if extent > portable_catalog::STREAMED_ARCHIVE_BYTES { return Err("catalog-archive-budget-exceeded"); }
    let mut stamp = String::with_capacity(64);
    for byte in revision { use std::fmt::Write; write!(&mut stamp, "{byte:02x}").map_err(|_| "invalid-catalog-revision")?; }
    Ok(json!({"version":1, "revision":stamp, "entries":array(entries)}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_export_preserves_full_mesh_and_enforces_exact_zip_extent() {
        let catalog = "{}";
        let names = ["catalog.json", "meshes/0.glb", "meshes/1.glb"];
        let overhead = 22 + names.iter().map(|name| 92 + 2 * name.len()).sum::<usize>();
        let maximum_mesh = portable_catalog::MESH_BYTES;
        let remaining = portable_catalog::STREAMED_ARCHIVE_BYTES - maximum_mesh - overhead - catalog.len();
        let byte_file = |length| format!("semio-blob:{}:{length}b", "a".repeat(64));
        let full = byte_file(maximum_mesh);
        let second = byte_file(remaining);
        let accepted = collect([Some(full.as_str()), Some(second.as_str())]).unwrap();
        let plan = finish(catalog.into(), portable_catalog::MANIFEST_5D_BYTES, accepted, [1; 32]).unwrap();
        assert_eq!(plan["entries"][1]["reference"].as_str(), Some(full.as_str()));
        assert_eq!(plan["entries"][2]["path"].as_str(), Some(names[2]));
        let too_much = byte_file(remaining + 1);
        let assets = collect([Some(full.as_str()), Some(too_much.as_str())]).unwrap();
        assert!(matches!(finish(catalog.into(), portable_catalog::MANIFEST_5D_BYTES, assets, [1; 32]), Err("catalog-archive-budget-exceeded")));
        let oversized_mesh = byte_file(maximum_mesh + 1);
        assert!(collect([Some(oversized_mesh.as_str())]).is_err());
    }
}
