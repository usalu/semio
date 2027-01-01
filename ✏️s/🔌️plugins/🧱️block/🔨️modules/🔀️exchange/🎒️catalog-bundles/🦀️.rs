//! 🎒️ Portable Block-to-Puzzle catalogs with stored GLB attachments.

use semio_s_artifact_stdio_zip::schema::snapshot::{ZipEntry, ZipEntryMetadata};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{close_zip_directory, crc32, encode_zip, open_zip_directory, plan_zip_entry};
use semio_s_artifact_stdio_zip::ZipSnapshot;
pub(super) use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::portable_catalog;
use std::collections::BTreeMap;

pub const PUZZLE3D_MANIFEST_BYTES: usize = portable_catalog::MANIFEST_3D_BYTES;
pub const BLOCK5D_SCHEMA: &str = "block5d.catalog.geometry.bundle.v1";
pub const MAX_BYTES: usize = portable_catalog::BUFFERED_ARCHIVE_BYTES;
pub const MAX_INLINE_GLB_BYTES: usize = 750_000;
pub const MAX_ARCHIVE_GLB_BYTES: usize = MAX_BYTES;
pub const MAX_SOURCES: usize = portable_catalog::MESH_COUNT;
pub const JSON_ENTRY: &str = "catalog.json";
pub const GLB_DATA_PREFIX: &str = "data:model/gltf-binary;base64,";
const REFERENCE_PREFIX: &str = "semio-catalog:";

pub struct CatalogBundle {
    pub catalog: String,
    pub meshes: BTreeMap<usize, Vec<u8>>,
}

/// 🪟️ Views validated stored members in the original ZIP without copying their payloads.
pub struct CatalogBundleView<'a> {
    pub catalog: &'a str,
    pub meshes: BTreeMap<usize, &'a [u8]>,
}

fn mesh_name(index: usize) -> String { format!("meshes/{index}.glb") }

fn member_index(path: &str) -> Option<usize> {
    let index = path.strip_prefix("meshes/")?.strip_suffix(".glb")?.parse::<usize>().ok()?;
    (index < MAX_SOURCES && path == mesh_name(index)).then_some(index)
}

/// 🔗️ Names an attachment slot whose index matches the catalog representation ordinal.
pub fn reference(index: usize) -> String { format!("{REFERENCE_PREFIX}{}", mesh_name(index)) }

/// 📎️ Distinguishes ordinary URLs from well-formed or malformed archive references.
pub fn referenced_slot(url: &str) -> Result<Option<usize>, &'static str> {
    if let Some(name) = url.strip_prefix(REFERENCE_PREFIX) {
        return member_index(name).map(Some).ok_or("invalid-catalog-asset-reference");
    }
    if url.split_once(':').is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("semio-catalog")) {
        return Err("invalid-catalog-asset-reference");
    }
    Ok(None)
}

pub(super) fn is_stored_url(url: &str) -> bool {
    url.split_once(':').is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("semio-blob"))
}

/// 🌐️ Validates an authored URL that will be written without a portable attachment.
pub fn validate_unattached_url(url: &str) -> Result<(), &'static str> {
    if is_stored_url(url) { return Err("unavailable-catalog-byte-file"); }
    if referenced_slot(url)?.is_some() { return Err("unbound-catalog-asset-reference"); }
    Ok(())
}

/// 📎️ Extracts canonical embedded GLBs in representation order under the shared archive bounds.
pub fn inline_meshes<'a>(urls: impl IntoIterator<Item = Option<&'a str>>) -> Result<BTreeMap<usize, Vec<u8>>, &'static str> {
    resolved_meshes(urls, |_, _| Err("unavailable-catalog-byte-file"))
}

/// 📦️ Resolves retained byte files through an authorized bounded reader before portable publication.
pub fn resolved_meshes<'a>(
    urls: impl IntoIterator<Item = Option<&'a str>>,
    mut read: impl FnMut(&str, usize) -> Result<Vec<u8>, &'static str>,
) -> Result<BTreeMap<usize, Vec<u8>>, &'static str> {
    let mut meshes = BTreeMap::new();
    let mut total = 0usize;
    for (index, url) in urls.into_iter().enumerate() {
        if index >= MAX_SOURCES { return Err("representation-budget-exceeded"); }
        let Some(url) = url else { continue; };
        if referenced_slot(url)?.is_some() { return Err("unbound-catalog-asset-reference"); }
        let mesh = if is_stored_url(url) {
            let limit = MAX_ARCHIVE_GLB_BYTES.min(MAX_BYTES - total);
            let mesh = read(url, limit)?;
            if mesh.len() > limit { return Err("catalog-asset-budget-exceeded"); }
            mesh
        } else if let Some(encoded) = url.strip_prefix(GLB_DATA_PREFIX) {
            if encoded.len() > MAX_INLINE_GLB_BYTES.div_ceil(3) * 4 { return Err("catalog-asset-budget-exceeded"); }
            let mesh = semio_framework_value::base64_standard_decode(encoded).map_err(|_| "invalid-catalog-glb")?;
            if mesh.len() > MAX_INLINE_GLB_BYTES { return Err("catalog-asset-budget-exceeded"); }
            mesh
        } else { continue; };
        validate_glb(&mesh)?;
        total = total.checked_add(mesh.len()).filter(|bytes| *bytes <= MAX_BYTES).ok_or("catalog-archive-budget-exceeded")?;
        meshes.insert(index, mesh);
    }
    Ok(meshes)
}

/// 🧷️ Matches an archive reference to its declared ordinal and consumes that member exactly once.
pub fn take_referenced_mesh<'a>(
    index: usize, url: &str, members: &mut BTreeMap<usize, &'a [u8]>,
) -> Result<Option<&'a [u8]>, &'static str> {
    match referenced_slot(url)? {
        Some(slot) if slot != index => Err("misplaced-catalog-asset-reference"),
        Some(slot) => members.remove(&slot).map(Some).ok_or("missing-catalog-asset"),
        None => validate_unattached_url(url).map(|()| None),
    }
}

/// 📡️ Recreates a canonical inline GLB URL using one final allocation.
pub fn mesh_data_url(mesh: &[u8]) -> Result<String, &'static str> {
    let prefix = GLB_DATA_PREFIX.as_bytes();
    if mesh.len() > MAX_INLINE_GLB_BYTES { return Err("catalog-asset-budget-exceeded"); }
    let extent = prefix.len() + mesh.len().div_ceil(3) * 4;
    let mut url = Vec::new();
    url.try_reserve_exact(extent).map_err(|_| "catalog-asset-budget-exceeded")?;
    url.extend_from_slice(prefix);
    url.resize(extent, 0);
    semio_framework_value::base64_standard_encode_into(mesh, &mut url[prefix.len()..])
        .map_err(|_| "invalid-catalog-asset-url")?;
    String::from_utf8(url).map_err(|_| "invalid-catalog-asset-url")
}

pub(super) fn validate_glb(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.len() > MAX_ARCHIVE_GLB_BYTES { return Err("catalog-asset-budget-exceeded"); }
    let Some(header) = bytes.get(..20) else { return Err("invalid-catalog-glb"); };
    if &header[..4] != b"glTF" || header[4..8] != 2u32.to_le_bytes()
        || header[8..12] != (bytes.len() as u32).to_le_bytes() || &header[16..20] != b"JSON" {
        return Err("invalid-catalog-glb");
    }
    let json_bytes = u32::from_le_bytes(header[12..16].try_into().expect("fixed GLB header")) as usize;
    if json_bytes == 0 || json_bytes % 4 != 0 || json_bytes > bytes.len() - 20 { return Err("invalid-catalog-glb"); }
    let mut remaining = &bytes[20 + json_bytes..];
    let mut second_chunk = true;
    while !remaining.is_empty() {
        let header = remaining.get(..8).ok_or("invalid-catalog-glb")?;
        let length = u32::from_le_bytes(header[..4].try_into().expect("fixed GLB chunk header")) as usize;
        if length % 4 != 0 || length > remaining.len() - 8 || &header[4..8] == b"JSON"
            || (&header[4..8] == b"BIN\0" && !second_chunk) {
            return Err("invalid-catalog-glb");
        }
        remaining = &remaining[8 + length..];
        second_chunk = false;
    }
    Ok(())
}

fn stored(name: String, data: Vec<u8>) -> ZipEntry {
    ZipEntry { name, data, metadata: ZipEntryMetadata { compression_method: 0, ..Default::default() } }
}

impl CatalogBundle {
    /// 📦️ Writes a deterministic ZIP of the manifest and ordered GLB files within the picker budget.
    pub fn encode(self, catalog_limit: usize) -> Result<Vec<u8>, &'static str> {
        if self.catalog.len() > catalog_limit || self.meshes.is_empty() || self.meshes.len() > MAX_SOURCES {
            return Err("catalog-archive-budget-exceeded");
        }
        let mut extent = self.catalog.len();
        for (&index, mesh) in &self.meshes {
            if index >= MAX_SOURCES { return Err("invalid-catalog-asset-reference"); }
            validate_glb(mesh)?;
            extent = extent.checked_add(mesh.len()).filter(|bytes| *bytes <= MAX_BYTES).ok_or("catalog-archive-budget-exceeded")?;
        }
        let mut archive = ZipSnapshot::default();
        archive.entries.push(stored(JSON_ENTRY.into(), self.catalog.into_bytes()));
        archive.entries.extend(self.meshes.into_iter().map(|(index, mesh)| stored(mesh_name(index), mesh)));
        let bytes = encode_zip(&archive).map_err(|_| "invalid-catalog-archive")?;
        if bytes.len() > MAX_BYTES { return Err("catalog-archive-budget-exceeded"); }
        Ok(bytes)
    }

    /// 📥️ Validates stored members and returns views tied to the original archive.
    pub fn decode(bytes: &[u8], catalog_limit: usize) -> Result<CatalogBundleView<'_>, &'static str> {
        Self::decode_members(bytes, catalog_limit, MAX_ARCHIVE_GLB_BYTES)
    }

    /// 📡️ Admits stored members only when each can be converted to an inline GLB URL.
    pub fn decode_inline(bytes: &[u8], catalog_limit: usize) -> Result<CatalogBundleView<'_>, &'static str> {
        Self::decode_members(bytes, catalog_limit, MAX_INLINE_GLB_BYTES)
    }

    fn decode_members(bytes: &[u8], catalog_limit: usize, asset_limit: usize) -> Result<CatalogBundleView<'_>, &'static str> {
        if bytes.len() > MAX_BYTES { return Err("catalog-archive-budget-exceeded"); }
        let directory = open_zip_directory(bytes).map_err(|_| "invalid-catalog-archive")?;
        if !(2..=MAX_SOURCES + 1).contains(&directory.count) { return Err("invalid-catalog-archive-members"); }
        let mut position = directory.offset;
        let mut catalog = None;
        let mut meshes = BTreeMap::new();
        let mut extent = 0usize;
        let mut previous = None;
        for ordinal in 0..directory.count {
            let (entry, next) = plan_zip_entry(bytes, position).map_err(|_| "invalid-catalog-archive")?;
            position = next;
            let index = if entry.name == JSON_ENTRY { None } else {
                Some(member_index(&entry.name).ok_or("invalid-catalog-archive-member")?)
            };
            if index.is_none() != (ordinal == 0) || index.zip(previous).is_some_and(|(next, prior)| next <= prior) {
                return Err("invalid-catalog-archive-order");
            }
            previous = index;
            let limit = index.map_or(catalog_limit, |_| asset_limit);
            if entry.deflated || entry.payload.end > directory.offset || entry.payload.len() != entry.uncompressed_size
                || entry.uncompressed_size > limit { return Err("invalid-catalog-archive-member"); }
            extent = extent.checked_add(entry.uncompressed_size).filter(|bytes| *bytes <= MAX_BYTES).ok_or("catalog-archive-budget-exceeded")?;
            let payload = &bytes[entry.payload.clone()];
            if crc32(payload) != entry.crc { return Err("invalid-catalog-archive-checksum"); }
            if let Some(index) = index {
                validate_glb(payload)?;
                if meshes.insert(index, payload).is_some() { return Err("duplicate-catalog-archive-member"); }
            } else {
                let manifest = std::str::from_utf8(payload).map_err(|_| "invalid-catalog-archive-manifest")?;
                if catalog.replace(manifest).is_some() { return Err("duplicate-catalog-archive-member"); }
            }
        }
        close_zip_directory(&directory, position).map_err(|_| "invalid-catalog-archive")?;
        let catalog = catalog.ok_or("missing-catalog-archive-manifest")?;
        if meshes.is_empty() { return Err("invalid-catalog-archive-members"); }
        Ok(CatalogBundleView { catalog, meshes })
    }
}

#[cfg(test)]
pub fn fixture_mesh() -> Vec<u8> {
    use semio_framework_pack_json::{JsonMemberPolicy, parse};
    let fixture = parse(include_str!("../🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
    fixture_triangle(&fixture["bundle"]["mesh"])
}

#[cfg(test)]
pub fn fixture_triangle(law: &semio_framework_pack_json::Value) -> Vec<u8> {
    use semio_framework_pack_json::json;
    let positions: Vec<_> = law["vertices"].as_array().unwrap().iter().map(|number| number.as_f64().unwrap()).collect();
    let min: [f64; 3] = std::array::from_fn(|axis| positions.chunks_exact(3).map(|point| point[axis]).fold(f64::INFINITY, f64::min));
    let max: [f64; 3] = std::array::from_fn(|axis| positions.chunks_exact(3).map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max));
    let buffer: Vec<_> = positions.iter().flat_map(|&number| (number as f32).to_le_bytes()).collect();
    let metadata = json!({
        "asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
        "nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":min,"max":max}],
        "bufferViews":[{"buffer":0,"byteLength":buffer.len(),"target":34962}],"buffers":[{"byteLength":buffer.len()}],
        "extras":{"padding":"x".repeat(law["paddingBytes"].as_u64().unwrap() as usize)}
    });
    let mut text = metadata.to_string().into_bytes();
    text.resize(text.len().next_multiple_of(4), b' ');
    let mut bytes = b"glTF".to_vec();
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&((28 + text.len() + buffer.len()) as u32).to_le_bytes());
    bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"JSON");
    bytes.extend_from_slice(&text);
    bytes.extend_from_slice(&(buffer.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"BIN\0");
    bytes.extend_from_slice(&buffer);
    bytes
}

#[cfg(test)]
#[test]
fn retained_mesh_resolution_preserves_ordinal_and_refuses_unavailable_or_invalid_bytes() {
    let url = "semio-blob:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef:100b";
    let mesh = fixture_mesh();
    let mut calls = Vec::new();
    let resolved = resolved_meshes([None, Some(url)], |source, limit| {
        calls.push((source.to_owned(), limit));
        Ok(mesh.clone())
    }).unwrap();
    assert_eq!(calls, vec![(url.to_owned(), MAX_ARCHIVE_GLB_BYTES)]);
    assert_eq!(resolved.get(&1), Some(&mesh));
    assert_eq!(inline_meshes([Some(url)]).unwrap_err(), "unavailable-catalog-byte-file");
    assert_eq!(resolved_meshes([Some(url)], |_, _| Err("unauthorized-byte-file")).unwrap_err(), "unauthorized-byte-file");
    assert_eq!(resolved_meshes([Some(url)], |_, _| Ok(vec![0; 20])).unwrap_err(), "invalid-catalog-glb");
    assert_eq!(resolved_meshes([Some(url)], |_, _| Ok(vec![0; MAX_ARCHIVE_GLB_BYTES + 1])).unwrap_err(), "catalog-asset-budget-exceeded");
}

#[cfg(test)]
#[test]
fn stored_catalog_bundle_validates_boundaries_and_original_mesh_bytes() {
    let mesh = fixture_mesh();
    let bytes = CatalogBundle { catalog: "{}".into(), meshes: BTreeMap::from([(1, mesh.clone())]) }.encode(4096).unwrap();
    let decoded = CatalogBundle::decode(&bytes, 4096).unwrap();
    assert_eq!(decoded.catalog, "{}");
    assert_eq!(decoded.meshes[&1], mesh.as_slice());
    let directory = open_zip_directory(&bytes).unwrap();
    let (manifest, next) = plan_zip_entry(&bytes, directory.offset).unwrap();
    let (member, _) = plan_zip_entry(&bytes, next).unwrap();
    assert_eq!(decoded.catalog.as_ptr(), bytes[manifest.payload].as_ptr());
    assert_eq!(decoded.meshes[&1].as_ptr(), bytes[member.payload].as_ptr());
    assert_eq!(referenced_slot(&reference(1)), Ok(Some(1)));
    assert!(referenced_slot("semio-catalog:meshes/01.glb").is_err());
    assert!(referenced_slot("SEMIO-CATALOG:meshes/1.glb").is_err());
    let mut damaged = bytes;
    let at = damaged.windows(4).position(|bytes| bytes == b"glTF").unwrap();
    damaged[at] ^= 1;
    assert_eq!(CatalogBundle::decode(&damaged, 4096).err(), Some("invalid-catalog-archive-checksum"));
}

#[cfg(test)]
#[test]
fn catalog_bundle_checks_every_glb_chunk_before_handoff() {
    use semio_framework_pack_json::{JsonMemberPolicy, parse};
    let fixture = parse(include_str!("../🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
    let original = fixture_mesh();
    let bin = 20 + u32::from_le_bytes(original[12..16].try_into().unwrap()) as usize;
    for law in fixture["bundle"]["glbFraming"].as_array().unwrap() {
        let case = law["case"].as_str().unwrap();
        let mut mesh = original.clone();
        match case {
            "original" => {}
            "extension-chunk" => mesh.extend_from_slice(b"\x04\0\0\0TESTabcd"),
            "partial-header" => mesh.extend_from_slice(b"\x04\0\0\0"),
            "partial-bin" => { mesh.pop(); }
            "unaligned-bin" => mesh[bin..bin + 4].copy_from_slice(&35u32.to_le_bytes()),
            "duplicate-json" => mesh[bin + 4..bin + 8].copy_from_slice(b"JSON"),
            "duplicate-bin" => mesh.extend_from_slice(&original[bin..]),
            "late-bin" => drop(mesh.splice(bin..bin, b"\x04\0\0\0TESTabcd".iter().copied())),
            _ => panic!("unknown GLB framing fixture"),
        }
        let size = (mesh.len() as u32).to_le_bytes();
        mesh[8..12].copy_from_slice(&size);
        let mut unchecked = ZipSnapshot::default();
        unchecked.entries.push(stored(JSON_ENTRY.into(), b"{}".to_vec()));
        unchecked.entries.push(stored(mesh_name(1), mesh.clone()));
        let archive = encode_zip(&unchecked).unwrap();
        let decoded = CatalogBundle::decode(&archive, 4096);
        let encoded = CatalogBundle { catalog: "{}".into(), meshes: BTreeMap::from([(1, mesh.clone())]) }.encode(4096);
        if law["accepted"].as_bool().unwrap() {
            assert_eq!(decoded.unwrap().meshes[&1], mesh.as_slice(), "{case}");
            assert!(encoded.is_ok(), "{case}");
        } else {
            assert_eq!(decoded.err(), Some("invalid-catalog-glb"), "{case}");
            assert_eq!(encoded.err(), Some("invalid-catalog-glb"), "{case}");
        }
    }
}


#[cfg(test)]
#[test]
fn retained_members_cross_inline_bounds_without_expanding_inline_urls() {
    use semio_framework_pack_json::{JsonMemberPolicy, Value, parse};
    let law = parse(include_str!("../🖐️5d/🎒️bundle/🔣️.json"), JsonMemberPolicy::Reject).unwrap();
    assert_eq!(law["asset"]["maximumInlineBytes"].as_u64().unwrap() as usize, MAX_INLINE_GLB_BYTES);
    assert_eq!(law["asset"]["maximumBytes"].as_u64().unwrap() as usize, MAX_ARCHIVE_GLB_BYTES);
    assert_eq!(law["maximumArchiveBytes"].as_u64().unwrap() as usize, MAX_BYTES);
    let fixture = parse(include_str!("../🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
    let mut triangle = fixture["bundle"]["mesh"].clone();
    triangle.as_object_mut().unwrap().insert("paddingBytes".into(), Value::from(MAX_INLINE_GLB_BYTES as u64));
    let mesh = fixture_triangle(&triangle);
    assert!(mesh.len() > MAX_INLINE_GLB_BYTES && mesh.len() < MAX_ARCHIVE_GLB_BYTES);
    let url = format!("semio-blob:{}:{}b", "a".repeat(64), mesh.len());
    let meshes = resolved_meshes([Some(url.as_str())], |source, limit| {
        assert_eq!(source, url.as_str());
        assert_eq!(limit, MAX_ARCHIVE_GLB_BYTES);
        Ok(mesh.clone())
    }).unwrap();
    let zip = CatalogBundle { catalog: "{}".into(), meshes }.encode(4096).unwrap();
    let decoded = CatalogBundle::decode(&zip, 4096).unwrap();
    assert_eq!(decoded.meshes[&0], mesh.as_slice());
    assert_eq!(mesh_data_url(decoded.meshes[&0]), Err("catalog-asset-budget-exceeded"));
    assert_eq!(CatalogBundle::decode_inline(&zip, 4096).err(), Some("invalid-catalog-archive-member"));
}
