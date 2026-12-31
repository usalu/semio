//! 📥️ Inspects and stages one bounded native portable catalog.

use std::{collections::BTreeMap, io::{Read, Seek, SeekFrom}, ops::Range};
use semio_framework_deflate::checksum::crc32_update;
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};
use semio_framework_replication_mutation::{address_text, parse_byte_file_url, ByteReference, ByteTreeWriter};
use super::{native_byte_staging::{stage_validated_model, stage_validated_stream}, native_stored_zip::GlbFrame};

const MAX_ARCHIVE: usize = 3 * 1024 * 1024;
const MAX_MANIFEST: usize = 256 * 1024;
const MAX_MEMBERS: usize = 32;
const CHUNK: usize = 65_536;

/// 📦️ Original catalog text and the byte roots staged for its exact mesh ordinals.
pub struct NativePortableCatalog { pub manifest: String, pub assets: BTreeMap<usize, String> }

struct Member { ordinal: usize, range: Range<usize>, reference: ByteReference }
struct Validated { manifest: String, members: Vec<Member>, total_work: u64 }
struct Entry { ordinal: Option<usize>, range: Range<usize>, crc: u32 }

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> { Some(u16::from_le_bytes(bytes.get(at..at.checked_add(2)?)?.try_into().ok()?)) }
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> { Some(u32::from_le_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?)) }
fn invalid() -> String { "portable-catalog.invalid".into() }
fn slot(name: &str) -> Option<usize> {
    let digits = name.strip_prefix("meshes/")?.strip_suffix(".glb")?;
    let value = digits.parse::<usize>().ok()?;
    (value < MAX_MEMBERS && digits == value.to_string()).then_some(value)
}

fn read_at<R: Read + Seek>(reader: &mut R, source_len: usize, at: usize, bytes: &mut [u8], cancelled: &dyn Fn() -> bool) -> Result<(), String> {
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    if at.checked_add(bytes.len()).is_none_or(|end| end > source_len) { return Err(invalid()); }
    reader.seek(SeekFrom::Start(at as u64)).map_err(|_| invalid())?;
    let mut filled = 0;
    while filled < bytes.len() {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        let count = match reader.read(&mut bytes[filled..]) {
            Ok(0) => return Err(invalid()),
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(invalid()),
        };
        filled += count;
    }
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    Ok(())
}

fn validate<R: Read + Seek>(reader: &mut R, source_len: usize, schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<Validated, String> {
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    if !(22..=MAX_ARCHIVE).contains(&source_len) { return Err(invalid()); }
    let tail_start = source_len.saturating_sub(22 + u16::MAX as usize);
    let mut tail = vec![0; source_len - tail_start];
    read_at(reader, source_len, tail_start, &mut tail, cancelled)?;
    let relative_end = (0..=tail.len() - 22).rev().find(|at| u32_at(&tail, *at) == Some(0x0605_4b50)).ok_or_else(invalid)?;
    let end = tail_start + relative_end;
    if u16_at(&tail, relative_end + 20).is_none_or(|n| end + 22 + n as usize != source_len) { return Err(invalid()); }
    let count = u16_at(&tail, relative_end + 10).ok_or_else(invalid)? as usize;
    let central = u32_at(&tail, relative_end + 16).ok_or_else(invalid)? as usize;
    let central_size = u32_at(&tail, relative_end + 12).ok_or_else(invalid)? as usize;
    if u16_at(&tail, relative_end + 4) != Some(0) || u16_at(&tail, relative_end + 6) != Some(0) || u16_at(&tail, relative_end + 8) != Some(count as u16)
        || !(2..=MAX_MEMBERS + 1).contains(&count) || central.checked_add(central_size) != Some(end) { return Err(invalid()); }
    let mut at = central;
    let mut local = 0usize;
    let mut entries = Vec::with_capacity(count);
    let mut previous = None;
    let mut asset_total = 0u64;
    for index in 0..count {
        let mut header = [0; 46]; read_at(reader, source_len, at, &mut header, cancelled)?;
        if u32_at(&header, 0) != Some(0x0201_4b50) { return Err(invalid()); }
        let flags = u16_at(&header, 8).ok_or_else(invalid)?;
        let method = u16_at(&header, 10).ok_or_else(invalid)?;
        let crc = u32_at(&header, 16).ok_or_else(invalid)?;
        let compressed = u32_at(&header, 20).ok_or_else(invalid)?;
        let size = u32_at(&header, 24).ok_or_else(invalid)?;
        let name_len = u16_at(&header, 28).ok_or_else(invalid)? as usize;
        let extra = u16_at(&header, 30).ok_or_else(invalid)? as usize;
        let comment = u16_at(&header, 32).ok_or_else(invalid)? as usize;
        let next = at.checked_add(46).and_then(|n| n.checked_add(name_len + extra + comment)).filter(|n| *n <= end).ok_or_else(invalid)?;
        if flags & !0x0808 != 0 || u16_at(&header, 34) != Some(0) || method != 0 || compressed != size || size == u32::MAX
            || u32_at(&header, 42) != Some(local as u32) || name_len > 16 { return Err(invalid()); }
        let mut name = vec![0; name_len]; read_at(reader, source_len, at + 46, &mut name, cancelled)?;
        let name = std::str::from_utf8(&name).map_err(|_| invalid())?;
        let ordinal = if index == 0 {
            if name != "catalog.json" || size as usize > MAX_MANIFEST { return Err(invalid()); }
            None
        } else {
            let ordinal = slot(name).ok_or_else(invalid)?;
            if previous.is_some_and(|value| ordinal <= value) || size == 0 { return Err(invalid()); }
            previous = Some(ordinal);
            asset_total = asset_total.checked_add(u64::from(size)).filter(|value| *value <= MAX_ARCHIVE as u64).ok_or_else(invalid)?;
            Some(ordinal)
        };
        let mut own = [0; 30]; read_at(reader, source_len, local, &mut own, cancelled)?;
        if u32_at(&own, 0) != Some(0x0403_4b50) || u16_at(&own, 6) != Some(flags) || u16_at(&own, 8) != Some(0) || u16_at(&own, 26) != Some(name_len as u16) { return Err(invalid()); }
        let local_extra = u16_at(&own, 28).ok_or_else(invalid)? as usize;
        let mut local_name = vec![0; name_len]; read_at(reader, source_len, local + 30, &mut local_name, cancelled)?;
        if local_name.as_slice() != name.as_bytes() { return Err(invalid()); }
        let start = local.checked_add(30 + name_len + local_extra).ok_or_else(invalid)?;
        let end_data = start.checked_add(size as usize).filter(|end_data| *end_data <= central).ok_or_else(invalid)?;
        if flags & 8 == 0 {
            if u32_at(&own, 14) != Some(crc) || u32_at(&own, 18) != Some(size) || u32_at(&own, 22) != Some(size) { return Err(invalid()); }
            local = end_data;
        } else {
            let values = (u32_at(&own, 14), u32_at(&own, 18), u32_at(&own, 22));
            if values != (Some(0), Some(0), Some(0)) && values != (Some(crc), Some(size), Some(size)) { return Err(invalid()); }
            let mut descriptor = [0; 16];
            if end_data.checked_add(12).is_none_or(|end| end > central) { return Err(invalid()); }
            read_at(reader, source_len, end_data, &mut descriptor[..12], cancelled)?;
            let signed = if u32_at(&descriptor, 0) == Some(0x0807_4b50) && end_data.checked_add(16).is_some_and(|end| end <= central) {
                read_at(reader, source_len, end_data + 12, &mut descriptor[12..], cancelled)?;
                u32_at(&descriptor, 4) == Some(crc) && u32_at(&descriptor, 8) == Some(size) && u32_at(&descriptor, 12) == Some(size)
            } else { false };
            let offset = if signed { 4 } else if u32_at(&descriptor, 0) == Some(crc) && u32_at(&descriptor, 4) == Some(size) && u32_at(&descriptor, 8) == Some(size) { 0 } else { return Err(invalid()); };
            local = end_data.checked_add(offset + 12).filter(|n| *n <= central).ok_or_else(invalid)?;
        }
        entries.push(Entry { ordinal, range: start..end_data, crc });
        at = next;
    }
    if at != end || local != central { return Err(invalid()); }
    let total_work = source_len as u64 + asset_total;
    let mut checked = 0u64;
    let mut members = Vec::new();
    let mut manifest = Vec::new();
    let mut buffer = [0u8; CHUNK];
    for entry in entries {
        let mut crc = 0;
        let mut frame = if entry.ordinal.is_some() { Some(GlbFrame::new(entry.range.len() as u64)?) } else { None };
        let mut tree = entry.ordinal.map(|_| ByteTreeWriter::default());
        let mut discard = |_: [u8; 32], _: Vec<u8>| {};
        let mut offset = entry.range.start;
        while offset < entry.range.end {
            let length = (entry.range.end - offset).min(CHUNK);
            read_at(reader, source_len, offset, &mut buffer[..length], cancelled)?;
            let chunk = &buffer[..length];
            crc = crc32_update(crc, chunk);
            if let Some(frame) = frame.as_mut() { frame.feed(chunk)?; }
            if let Some(tree) = tree.as_mut() { tree.push(chunk, &mut discard).map_err(|_| invalid())?; } else { manifest.extend_from_slice(chunk); }
            offset += length; checked += length as u64; progress(checked, total_work);
        }
        if crc != entry.crc { return Err(invalid()); }
        if let Some(frame) = frame { frame.finish()?; }
        if let (Some(ordinal), Some(tree)) = (entry.ordinal, tree) {
            let reference = tree.finish(&mut discard).map_err(|_| invalid())?;
            members.push(Member { ordinal, range: entry.range, reference });
        }
    }
    let manifest = String::from_utf8(manifest).map_err(|_| invalid())?;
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
        } else if url.split_once(':').is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("semio-blob") || scheme.eq_ignore_ascii_case("semio-catalog")) { return Err(invalid()); }
    }
    if bindings.len() != members.len() || !bindings.iter().zip(&members).all(|(ordinal, member)| *ordinal == member.ordinal) { return Err(invalid()); }
    progress(source_len as u64, total_work);
    Ok(Validated { manifest, members, total_work })
}

fn checked_url(url: &str, expected_size: u64) -> Result<ByteReference, String> {
    let reference = parse_byte_file_url(url).filter(|reference| reference.byte_size == expected_size).ok_or_else(invalid)?;
    if url != format!("semio-blob:{}:{}b", address_text(&reference.root), reference.byte_size) { return Err(invalid()); }
    Ok(reference)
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
    let length = bytes.len();
    let validated = validate(&mut std::io::Cursor::new(bytes), length, schema, cancelled, progress)?;
    let mut completed = 0u64;
    let mut assets = BTreeMap::new();
    for member in validated.members {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        let size = member.range.len() as u64;
        let url = stage(&bytes[member.range], MAX_ARCHIVE as u64, cancelled, &mut |done, _| { let value = length as u64 + completed + done.min(size); if value < validated.total_work { progress(value, validated.total_work); } })?;
        checked_url(&url, size)?;
        completed += size;
        assets.insert(member.ordinal, url);
    }
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    progress(validated.total_work, validated.total_work);
    Ok(NativePortableCatalog { manifest: validated.manifest, assets })
}

/// 🚰️ Validates a seekable catalog and stages only exact spans whose byte-tree identities remain unchanged.
pub fn inspect_native_catalog_reader<R: Read + Seek>(
    reader: &mut R, length: usize, schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
    stage: &mut dyn FnMut(&mut dyn Read, u64, u64, &dyn Fn() -> bool, &mut dyn FnMut(u64, u64)) -> Result<String, String>,
) -> Result<NativePortableCatalog, String> {
    let validated = validate(reader, length, schema, cancelled, progress)?;
    let mut completed = 0u64;
    let mut assets = BTreeMap::new();
    for member in validated.members {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        reader.seek(SeekFrom::Start(member.range.start as u64)).map_err(|_| invalid())?;
        let size = member.range.len() as u64;
        let mut span = (&mut *reader).take(size);
        let url = stage(&mut span, size, MAX_ARCHIVE as u64, cancelled, &mut |done, _| { let value = length as u64 + completed + done.min(size); if value < validated.total_work { progress(value, validated.total_work); } })?;
        if span.limit() != 0 || checked_url(&url, size)? != member.reference { return Err("portable-catalog.changed".into()); }
        completed += size;
        assets.insert(member.ordinal, url);
    }
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    progress(validated.total_work, validated.total_work);
    Ok(NativePortableCatalog { manifest: validated.manifest, assets })
}

/// 📂️ Streams one opened, bounded file through validation and content-addressed staging.
pub fn stage_native_catalog_reader<R: Read + Seek>(reader: &mut R, length: usize, schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<NativePortableCatalog, String> {
    inspect_native_catalog_reader(reader, length, schema, cancelled, progress, &mut stage_validated_stream)
}

/// 📂️ Opens one selected file and rejects changes in its length or metadata before publishing a result.
pub fn stage_native_catalog_path(
    path: &std::path::Path, maximum: u32, schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<NativePortableCatalog, &'static str> {
    if cancelled() { return Err("import-cancelled"); }
    let mut file = std::fs::File::open(path).map_err(|_| "import-failed")?;
    if cancelled() { return Err("import-cancelled"); }
    let before = file.metadata().map_err(|_| "import-failed")?;
    let length = before.len();
    if length > u64::from(maximum).min(MAX_ARCHIVE as u64) { return Err("import-size-limit"); }
    let size = usize::try_from(length).map_err(|_| "import-size-limit")?;
    let modified = before.modified().ok();
    let mut total_work = 0;
    let result = stage_native_catalog_reader(&mut file, size, schema, cancelled, &mut |done, total| {
        total_work = total;
        if done < total { progress(done, total); }
    }).map_err(|_| if cancelled() { "import-cancelled" } else { "import-failed" })?;
    if cancelled() { return Err("import-cancelled"); }
    let after = file.metadata().map_err(|_| "import-failed")?;
    if after.len() != length || after.modified().ok() != modified { return Err("import-failed"); }
    progress(total_work, total_work);
    Ok(result)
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
            for bad in [manifest.replace("meshes/1.glb", "meshes/0.glb"), manifest.replace("semio-catalog:meshes/1.glb", "https://example.test/mesh.glb"), manifest.replace("semio-catalog:meshes/1.glb", "semio-blob:forged"), manifest.replace(r#"{"url":""}"#, r#"{"url":"SEMIO-CATALOG:meshes/0.glb"}"#)] {
                assert!(inspect_native_catalog(&archive(descriptor, &bad, &mesh), "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("unbound mesh staged")).is_err());
            }
            assert!(inspect_native_catalog(&bytes, "other", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("foreign schema staged")).is_err());
            assert!(inspect_native_catalog(&bytes, "manifest", &|| true, &mut |_, _| {}, &mut |_,_,_,_| panic!("cancelled archive staged")).is_err());
        }
    }

    fn stage_tree(reader: &mut dyn Read, size: u64, _: u64, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<String, String> {
        let mut writer = ByteTreeWriter::default();
        let mut discard = |_: [u8; 32], _: Vec<u8>| {};
        let mut chunk = [0; CHUNK]; let mut done = 0;
        while done < size {
            if cancelled() { return Err("test.cancelled".into()); }
            let length = (size - done).min(CHUNK as u64) as usize;
            let count = reader.read(&mut chunk[..length]).map_err(|_| "test.read")?;
            if count == 0 { return Err("test.truncated".into()); }
            writer.push(&chunk[..count], &mut discard).map_err(|_| "test.tree")?;
            done += count as u64; progress(done, size);
        }
        let reference = writer.finish(&mut discard).map_err(|_| "test.tree")?;
        Ok(format!("semio-blob:{}:{}b", address_text(&reference.root), reference.byte_size))
    }

    #[test]
    fn seekable_inspector_matches_memory_and_uses_bounded_reads() {
        struct Counting { inner: std::io::Cursor<Vec<u8>>, largest: usize }
        impl Read for Counting { fn read(&mut self, data: &mut [u8]) -> std::io::Result<usize> { self.largest = self.largest.max(data.len()); self.inner.read(data) } }
        impl Seek for Counting { fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> { self.inner.seek(position) } }
        let manifest = r#"{"schema":"manifest","coordinate":-0.0,"objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        for descriptor in [false, true] {
            let bytes = archive(descriptor, manifest, &glb()); let len = bytes.len();
            let mut reader = Counting { inner: std::io::Cursor::new(bytes.clone()), largest: 0 };
            let mut progress = Vec::new();
            let parsed = inspect_native_catalog_reader(&mut reader, len, "manifest", &|| false, &mut |done, total| progress.push((done, total)), &mut stage_tree).unwrap();
            let from_memory = inspect_native_catalog(&bytes, "manifest", &|| false, &mut |_, _| {}, &mut |data, max, cancelled, report| stage_tree(&mut std::io::Cursor::new(data), data.len() as u64, max, cancelled, report)).unwrap();
            assert_eq!(parsed.manifest, from_memory.manifest); assert_eq!(parsed.assets, from_memory.assets);
            assert!(reader.largest <= 22 + u16::MAX as usize);
            assert!(progress.windows(2).all(|pair| pair[0].0 <= pair[1].0 && pair[0].1 == pair[1].1));
            assert_eq!(progress.last().map(|(done, total)| done == total), Some(true));
        }
    }

    #[test]
    fn seekable_inspector_rejects_mutated_staging_span_and_cancellation() {
        use std::{cell::{Cell, RefCell}, rc::Rc};
        struct Shared { bytes: Rc<RefCell<Vec<u8>>>, at: usize }
        impl Read for Shared {
            fn read(&mut self, target: &mut [u8]) -> std::io::Result<usize> {
                let bytes = self.bytes.borrow(); let count = target.len().min(bytes.len().saturating_sub(self.at));
                target[..count].copy_from_slice(&bytes[self.at..self.at + count]); self.at += count; Ok(count)
            }
        }
        impl Seek for Shared {
            fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
                let next = match position { SeekFrom::Start(value) => value as i128, SeekFrom::End(value) => self.bytes.borrow().len() as i128 + value as i128, SeekFrom::Current(value) => self.at as i128 + value as i128 };
                if next < 0 || next > usize::MAX as i128 { return Err(std::io::ErrorKind::InvalidInput.into()); }
                self.at = next as usize; Ok(self.at as u64)
            }
        }
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let original = archive(true, manifest, &glb()); let len = original.len();
        let bytes = Rc::new(RefCell::new(original.clone())); let target = bytes.borrow().windows(4).position(|part| part == b"glTF").unwrap() + 21;
        let mut reader = Shared { bytes: bytes.clone(), at: 0 }; let mut marks = Vec::new();
        let result = inspect_native_catalog_reader(&mut reader, len, "manifest", &|| false, &mut |done, total| marks.push((done, total)), &mut |span, size, maximum, cancelled, progress| {
            bytes.borrow_mut()[target] ^= 1;
            stage_tree(span, size, maximum, cancelled, progress)
        });
        assert_eq!(result.err().as_deref(), Some("portable-catalog.changed"));
        assert!(marks.iter().all(|(done, total)| done < total));
        let checks = Cell::new(0); let mut source = std::io::Cursor::new(original);
        let result = inspect_native_catalog_reader(&mut source, len, "manifest", &|| { checks.set(checks.get() + 1); checks.get() > 5 }, &mut |_, _| {}, &mut |_,_,_,_,_| panic!("cancelled archive staged"));
        assert_eq!(result.err().as_deref(), Some("portable-catalog.cancelled"));
    }


    #[test]
    fn invalid_headers_have_memory_and_seekable_parity_before_staging() {
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let input = archive(true, manifest, &glb());
        let central = input.windows(4).position(|bytes| bytes == [0x50, 0x4b, 0x01, 0x02]).unwrap();
        let descriptor = input.windows(4).position(|bytes| bytes == [0x50, 0x4b, 0x07, 0x08]).unwrap();
        let end = input.len() - 22;
        for (at, mask) in [(0usize, 1u8), (6, 1), (30, 1), (descriptor + 4, 1), (central + 8, 1), (central + 10, 8), (central + 34, 1), (central + 42, 1), (end + 4, 1), (end + 12, 1), (end + 20, 1)] {
            let mut corrupted = input.clone(); corrupted[at] ^= mask;
            let memory = inspect_native_catalog(&corrupted, "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_| panic!("invalid memory staged"));
            let mut reader = std::io::Cursor::new(&corrupted);
            let ranged = inspect_native_catalog_reader(&mut reader, corrupted.len(), "manifest", &|| false, &mut |_, _| {}, &mut |_,_,_,_,_| panic!("invalid range staged"));
            assert!(memory.is_err() && ranged.is_err(), "header offset {at}");
        }
        let mut reader = std::io::Cursor::new(&input);
        let result = inspect_native_catalog_reader(&mut reader, input.len(), "manifest", &|| false, &mut |_, _| {}, &mut |_, size, _, _, _| Ok(format!("semio-blob:{}:{}b", "a".repeat(64), size)));
        assert_eq!(result.err().as_deref(), Some("portable-catalog.changed"));
    }

}
