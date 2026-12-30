//! 📥️ Inspects and stages one bounded native portable catalog.

use std::{collections::BTreeMap, ops::Range};
use semio_framework_deflate::{checksum::crc32_update, zip_archive::ZipArchive};
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};
use semio_framework_replication_mutation::{address_text, parse_byte_file_url};
use super::{native_byte_staging::stage_validated_model, native_stored_zip::GlbFrame};

const MAX_ARCHIVE: usize = 3 * 1024 * 1024;
const MAX_MANIFEST: usize = 256 * 1024;
const MAX_MEMBERS: usize = 32;
const CHUNK: usize = 65_536;

/// 📦️ Original catalog text and the byte roots staged for its exact mesh ordinals.
pub struct NativePortableCatalog { pub manifest: String, pub assets: BTreeMap<usize, String> }

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> { Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?)) }
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?)) }
fn slot(name: &str) -> Option<usize> {
    let digits = name.strip_prefix("meshes/")?.strip_suffix(".glb")?;
    let value = digits.parse::<usize>().ok()?;
    (value < MAX_MEMBERS && digits == value.to_string()).then_some(value)
}

/// 📥️ Validates the complete archive and stages each exact stored GLB in the native blob folder.
pub fn stage_native_catalog(bytes: &[u8], schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<NativePortableCatalog, String> {
    inspect_native_catalog(bytes, schema, cancelled, progress, &mut stage_validated_model)
}

/// 🧪️ Uses a caller-owned stager after the whole roster, manifest, CRCs and GLB framing are validated.
pub fn inspect_native_catalog(
    bytes: &[u8], schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
    stage: &mut dyn FnMut(&[u8], u64, &dyn Fn() -> bool, &mut dyn FnMut(u64, u64)) -> Result<String, String>,
) -> Result<NativePortableCatalog, String> {
    let invalid = || "portable-catalog.invalid".to_string();
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    if !(22..=MAX_ARCHIVE).contains(&bytes.len()) { return Err(invalid()); }
    let end = (bytes.len().saturating_sub(22 + u16::MAX as usize)..=bytes.len() - 22).rev()
        .find(|at| u32_at(bytes, *at) == Some(0x0605_4b50) && u16_at(bytes, *at + 20).is_some_and(|n| *at + 22 + n as usize == bytes.len())).ok_or_else(invalid)?;
    let count = u16_at(bytes, end + 10).ok_or_else(invalid)? as usize;
    let central = u32_at(bytes, end + 16).ok_or_else(invalid)? as usize;
    let central_size = u32_at(bytes, end + 12).ok_or_else(invalid)? as usize;
    if u16_at(bytes, end + 4) != Some(0) || u16_at(bytes, end + 6) != Some(0) || u16_at(bytes, end + 8) != Some(count as u16)
        || !(2..=MAX_MEMBERS + 1).contains(&count) || central.checked_add(central_size) != Some(end) { return Err(invalid()); }
    let archive = ZipArchive::parse_with_entry_limit(bytes, MAX_MEMBERS + 1).map_err(|_| invalid())?;
    if archive.entries().len() != count { return Err(invalid()); }
    let asset_total = archive.entries().iter().skip(1).try_fold(0u64, |sum, entry| sum.checked_add(entry.raw_len as u64)).filter(|total| *total <= MAX_ARCHIVE as u64).ok_or_else(invalid)?;
    let total_work = bytes.len() as u64 + asset_total;
    let mut checked = 0u64;
    let mut at = central;
    let mut local = 0usize;
    let mut members: Vec<(usize, Range<usize>)> = Vec::new();
    let mut manifest = None;
    for (index, entry) in archive.entries().iter().enumerate() {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        if u32_at(bytes, at) != Some(0x0201_4b50) { return Err(invalid()); }
        let flags = u16_at(bytes, at + 8).ok_or_else(invalid)?;
        let name_len = u16_at(bytes, at + 28).ok_or_else(invalid)? as usize;
        let extra = u16_at(bytes, at + 30).ok_or_else(invalid)? as usize;
        let comment = u16_at(bytes, at + 32).ok_or_else(invalid)? as usize;
        let next = at.checked_add(46).and_then(|n| n.checked_add(name_len + extra + comment)).filter(|n| *n <= end).ok_or_else(invalid)?;
        if flags & !0x0808 != 0 || u16_at(bytes, at + 34) != Some(0) || entry.method != 0 || entry.compressed_len != entry.raw_len
            || u32_at(bytes, at + 42) != Some(local as u32) || bytes.get(at + 46..at + 46 + name_len) != Some(entry.name.as_bytes()) { return Err(invalid()); }
        if u32_at(bytes, local) != Some(0x0403_4b50) || u16_at(bytes, local + 6) != Some(flags) || u16_at(bytes, local + 8) != Some(0)
            || u16_at(bytes, local + 26) != Some(name_len as u16) { return Err(invalid()); }
        let local_extra = u16_at(bytes, local + 28).ok_or_else(invalid)? as usize;
        if bytes.get(local + 30..local + 30 + name_len) != Some(entry.name.as_bytes()) { return Err(invalid()); }
        let range = archive.data_range(entry).map_err(|_| invalid())?;
        if local.checked_add(30 + name_len + local_extra) != Some(range.start) || range.end > central { return Err(invalid()); }
        let size = entry.raw_len;
        if flags & 8 == 0 {
            if u32_at(bytes, local + 14) != Some(entry.crc) || u32_at(bytes, local + 18) != Some(size) || u32_at(bytes, local + 22) != Some(size) { return Err(invalid()); }
            local = range.end;
        } else {
            let header = (u32_at(bytes, local + 14), u32_at(bytes, local + 18), u32_at(bytes, local + 22));
            if header != (Some(0), Some(0), Some(0)) && header != (Some(entry.crc), Some(size), Some(size)) { return Err(invalid()); }
            let descriptor = |offset| u32_at(bytes, range.end + offset) == Some(entry.crc)
                && u32_at(bytes, range.end + offset + 4) == Some(size) && u32_at(bytes, range.end + offset + 8) == Some(size);
            let offset = if u32_at(bytes, range.end) == Some(0x0807_4b50) && descriptor(4) { 4 } else if descriptor(0) { 0 } else { return Err(invalid()); };
            local = range.end.checked_add(offset + 12).filter(|n| *n <= central).ok_or_else(invalid)?;
        }
        if index == 0 {
            if entry.name != "catalog.json" || range.len() > MAX_MANIFEST { return Err(invalid()); }
            manifest = Some(range.clone());
        } else {
            let ordinal = slot(&entry.name).ok_or_else(invalid)?;
            if members.last().is_some_and(|(previous, _)| ordinal <= *previous) || range.is_empty() { return Err(invalid()); }
            members.push((ordinal, range.clone()));
        }
        let mut crc = 0;
        let mut frame = if index == 0 { None } else { Some(GlbFrame::new(range.len() as u64)?) };
        for chunk in bytes[range].chunks(CHUNK) {
            if cancelled() { return Err("portable-catalog.cancelled".into()); }
            crc = crc32_update(crc, chunk);
            if let Some(frame) = frame.as_mut() { frame.feed(chunk)?; }
            checked += chunk.len() as u64;
            progress(checked, total_work);
        }
        if crc != entry.crc { return Err(invalid()); }
        if let Some(frame) = frame { frame.finish()?; }
        at = next;
    }
    if at != end || local != central { return Err(invalid()); }
    let manifest = std::str::from_utf8(&bytes[manifest.ok_or_else(invalid)?]).map_err(|_| invalid())?.to_owned();
    let parsed = parse(&manifest, JsonMemberPolicy::Reject).map_err(|_| invalid())?;
    if parsed.get("schema").and_then(Value::as_str) != Some(schema) { return Err(invalid()); }
    let rows = match schema {
        "manifest" => {
            let kinds = parsed.get("objectKinds").and_then(Value::as_array).ok_or_else(invalid)?;
            let [kind] = kinds.as_slice() else { return Err(invalid()); };
            kind.get("representations").and_then(Value::as_array).ok_or_else(invalid)?
        },
        "block5d.catalog.geometry.v2" => parsed.get("representations").and_then(Value::as_array).ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    if rows.len() > MAX_MEMBERS { return Err(invalid()); }
    let mut bindings = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let value = row.get("url").ok_or_else(invalid)?;
        let Some(url) = value.as_str() else { if value.is_null() && schema != "manifest" { continue; } return Err(invalid()); };
        if let Some(name) = url.strip_prefix("semio-catalog:") {
            let ordinal = slot(name).ok_or_else(invalid)?;
            if ordinal != index { return Err(invalid()); }
            bindings.push(ordinal);
        } else if url.split_once(':').is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("semio-blob")) { return Err(invalid()); }
    }
    if bindings.len() != members.len() || !bindings.iter().zip(&members).all(|(ordinal, (member, _))| ordinal == member) { return Err(invalid()); }
    progress(bytes.len() as u64, total_work);
    let mut completed = 0;
    let mut assets = BTreeMap::new();
    for (ordinal, range) in members {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        let size = range.len() as u64;
        let url = stage(&bytes[range], MAX_ARCHIVE as u64, cancelled, &mut |done, _| progress(bytes.len() as u64 + completed + done.min(size), total_work))?;
        let reference = parse_byte_file_url(&url).filter(|reference| reference.byte_size == size).ok_or_else(invalid)?;
        if url != format!("semio-blob:{}:{}b", address_text(&reference.root), reference.byte_size) { return Err(invalid()); }
        completed += size;
        assets.insert(ordinal, url);
    }
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    progress(total_work, total_work);
    Ok(NativePortableCatalog { manifest, assets })
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_deflate::zip_archive::stream::StoredZipStream;

    fn glb() -> Vec<u8> {
        let size = 1_440_388u32;
        let mut bytes = Vec::from(&b"glTF"[..]);
        bytes.extend_from_slice(&2u32.to_le_bytes());
        bytes.extend_from_slice(&size.to_le_bytes());
        bytes.extend_from_slice(&(size - 20).to_le_bytes());
        bytes.extend_from_slice(b"JSON");
        bytes.resize(size as usize, b' ');
        bytes
    }
    fn archive(descriptor: bool, manifest: &str, mesh: &[u8]) -> Vec<u8> {
        if !descriptor {
            let mut bytes = Vec::new();
            let mut central = Vec::new();
            for (name, data) in [("catalog.json", manifest.as_bytes()), ("meshes/1.glb", mesh)] {
                let offset = bytes.len() as u32;
                let crc = crc32_update(0, data);
                let size = data.len() as u32;
                bytes.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
                for value in [20u16, 0x0800, 0, 0, 0] { bytes.extend_from_slice(&value.to_le_bytes()); }
                for value in [crc, size, size] { bytes.extend_from_slice(&value.to_le_bytes()); }
                for value in [name.len() as u16, 0] { bytes.extend_from_slice(&value.to_le_bytes()); }
                bytes.extend_from_slice(name.as_bytes()); bytes.extend_from_slice(data);
                central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
                for value in [20u16, 20, 0x0800, 0, 0, 0] { central.extend_from_slice(&value.to_le_bytes()); }
                for value in [crc, size, size] { central.extend_from_slice(&value.to_le_bytes()); }
                for value in [name.len() as u16, 0, 0, 0, 0] { central.extend_from_slice(&value.to_le_bytes()); }
                for value in [0u32, offset] { central.extend_from_slice(&value.to_le_bytes()); }
                central.extend_from_slice(name.as_bytes());
            }
            let offset = bytes.len() as u32;
            bytes.extend_from_slice(&central);
            bytes.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
            for value in [0u16, 0, 2, 2] { bytes.extend_from_slice(&value.to_le_bytes()); }
            bytes.extend_from_slice(&(central.len() as u32).to_le_bytes());
            bytes.extend_from_slice(&offset.to_le_bytes()); bytes.extend_from_slice(&0u16.to_le_bytes());
            return bytes;
        }
        let mut writer = StoredZipStream::default();
        let mut bytes = Vec::new();
        for (name, data) in [("catalog.json", manifest.as_bytes()), ("meshes/1.glb", mesh)] {
            bytes.extend(writer.begin_entry(name).unwrap());
            for chunk in data.chunks(StoredZipStream::MAXIMUM_CHUNK_BYTES) { bytes.extend(writer.write_chunk(chunk).unwrap()); }
            bytes.extend(writer.end_entry().unwrap());
        }
        while let Some(part) = writer.finish_one().unwrap() { bytes.extend(part); }
        bytes
    }
    #[test]
    fn stages_5d_bindings_and_reports_monotonic_progress() {
        let manifest = r#"{"schema":"block5d.catalog.geometry.v2","representations":[{"url":null},{"url":"semio-catalog:meshes/1.glb"}]}"#;
        let mesh = glb();
        let bytes = archive(true, manifest, &mesh);
        let mut marks = Vec::new();
        let result = inspect_native_catalog(&bytes, "block5d.catalog.geometry.v2", &|| false, &mut |done, total| marks.push((done, total)), &mut |input, _, _, progress| {
            progress(input.len() as u64 / 2, input.len() as u64);
            progress(input.len() as u64, input.len() as u64);
            Ok(format!("semio-blob:{}:{}b", "b".repeat(64), input.len()))
        }).unwrap();
        assert_eq!(result.manifest, manifest);
        assert_eq!(result.assets.len(), 1);
        assert!(marks.windows(2).all(|pair| pair[0].0 <= pair[1].0 && pair[0].1 == pair[1].1));
        assert_eq!(marks.last().map(|(done, total)| done == total), Some(true));
        assert!(inspect_native_catalog(&bytes, "block5d.catalog.geometry.v2", &|| false, &mut |_, _| {}, &mut |_, _, _, _| Err("storage failed".into())).is_err());
    }

    #[test]
    fn stages_exact_large_mesh_for_both_zip_writers_and_rejects_tampering() {
        let manifest = r#"{"schema":"manifest","coordinate":-0.0,"objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let mesh = glb();
        for descriptor in [false, true] {
            let bytes = archive(descriptor, manifest, &mesh);
            let mut seen = Vec::new();
            let result = inspect_native_catalog(&bytes, "manifest", &|| false, &mut |_, _| {}, &mut |source, _, _, _| {
                seen.extend_from_slice(source);
                Ok(format!("semio-blob:{}:{}b", "a".repeat(64), source.len()))
            }).unwrap();
            assert_eq!(result.manifest, manifest);
            assert_eq!(result.assets[&1], format!("semio-blob:{}:{}b", "a".repeat(64), mesh.len()));
            assert_eq!(seen, mesh);
            if descriptor {
                let mut malformed = bytes.clone();
                malformed[14] = 1;
                assert!(inspect_native_catalog(&malformed, "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("invalid descriptor staged")).is_err());
                let mut bad_descriptor = bytes.clone();
                let at = bad_descriptor.windows(4).position(|part| part == [0x50, 0x4b, 0x07, 0x08]).unwrap();
                bad_descriptor[at + 4] ^= 1;
                assert!(inspect_native_catalog(&bad_descriptor, "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("invalid descriptor staged")).is_err());
            }
            let mut broken = bytes.clone();
            let at = broken.windows(4).position(|part| part == b"glTF").unwrap() + 21;
            broken[at] ^= 1;
            assert!(inspect_native_catalog(&broken, "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("invalid archive staged")).is_err());
            for bad in [manifest.replace("meshes/1.glb", "meshes/0.glb"), manifest.replace("semio-catalog:meshes/1.glb", "https://example.test/mesh.glb"), manifest.replace("semio-catalog:meshes/1.glb", "semio-blob:forged")] {
                assert!(inspect_native_catalog(&archive(descriptor, &bad, &mesh), "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("unbound mesh staged")).is_err());
            }
            assert!(inspect_native_catalog(&bytes, "other", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("foreign schema staged")).is_err());
            assert!(inspect_native_catalog(&bytes, "manifest", &|| true, &mut |_, _| {}, &mut |_,_,_,_| panic!("cancelled archive staged")).is_err());
        }
    }
}
