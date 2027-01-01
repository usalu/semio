//! 📥️ Inspects and stages one bounded native portable catalog.

use std::{collections::BTreeMap, io::{Read, Seek, SeekFrom}, ops::Range};
use semio_framework_blob_folder::OwnedBlobSource;
use semio_framework_deflate::checksum::crc32_update;
use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};
use semio_framework_replication_mutation::{address_text, parse_byte_file_url, ByteReference, ByteTreeWriter};
use super::{native_byte_staging::{stage_validated_model, stage_validated_owned_stream, stage_validated_stream}, native_stored_zip::GlbFrame};

use semio_framework_deflate::zip_archive::bundle::portable_catalog::{BUFFERED_ARCHIVE_BYTES, STREAMED_ARCHIVE_BYTES, MESH_BYTES, MESH_COUNT, manifest_limit};

const MAX_ARCHIVE: usize = BUFFERED_ARCHIVE_BYTES;
const MAX_MEMBERS: usize = MESH_COUNT;
const CHUNK: usize = 65_536;

/// 📦️ Original catalog text and the byte roots staged for its exact mesh ordinals.
pub struct NativePortableCatalog { pub manifest: String, pub assets: BTreeMap<usize, String> }

/// 📦️ Private attachment source and the exact verified byte roots supplied to the guest.
#[derive(Clone, Debug)]
pub struct NativeCatalogAttachments {
    pub source: OwnedBlobSource,
    pub roots: Vec<ByteReference>,
}

/// 📦️ Validated catalog bindings and their private, independently retained source.
pub struct OwnedNativePortableCatalog {
    pub catalog: NativePortableCatalog,
    pub attachments: NativeCatalogAttachments,
}

type CatalogStage<'a> = dyn FnMut(&mut dyn Read, u64, u64, &dyn Fn() -> bool, &mut dyn FnMut(u64, u64)) -> Result<String, String> + 'a;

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

fn validate<R: Read + Seek>(reader: &mut R, source_len: usize, schema: &str, archive_limit: usize, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64)) -> Result<Validated, String> {
    if cancelled() { return Err("portable-catalog.cancelled".into()); }
    if !(22..=archive_limit).contains(&source_len) { return Err(invalid()); }
    let max_manifest = manifest_limit(schema).ok_or_else(invalid)?;
    let last = source_len - 22;
    let admits_end = |bytes: &[u8], at: usize, offset: usize| {
        let count = u16_at(bytes, at + 10)? as usize;
        let central = u32_at(bytes, at + 16)? as usize;
        let central_size = u32_at(bytes, at + 12)? as usize;
        (u32_at(bytes, at) == Some(0x0605_4b50)
            && u16_at(bytes, at + 20) == Some((last - offset) as u16)
            && u16_at(bytes, at + 4) == Some(0) && u16_at(bytes, at + 6) == Some(0)
            && u16_at(bytes, at + 8) == Some(count as u16)
            && (2..=MAX_MEMBERS + 1).contains(&count) && central.checked_add(central_size) == Some(offset))
            .then_some((offset, count, central))
    };
    let mut end_record = [0; 22];
    read_at(reader, source_len, last, &mut end_record, cancelled)?;
    let (end, count, central) = if let Some(record) = admits_end(&end_record, 0, last) {
        record
    } else {
        let start = last.saturating_sub(u16::MAX as usize);
        let mut tail = vec![0; source_len - start];
        read_at(reader, source_len, start, &mut tail, cancelled)?;
        (0..=last - start).rev().find_map(|at| admits_end(&tail, at, start + at)).ok_or_else(invalid)?
    };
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
            if name != "catalog.json" || size as usize > max_manifest { return Err(invalid()); }
            None
        } else {
            let ordinal = slot(name).ok_or_else(invalid)?;
            if previous.is_some_and(|value| ordinal <= value) || size == 0 || size as usize > MESH_BYTES { return Err(invalid()); }
            previous = Some(ordinal);
            asset_total = asset_total.checked_add(u64::from(size)).filter(|value| *value <= archive_limit as u64).ok_or_else(invalid)?;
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
    let (manifest_entry, attachments) = entries.split_first().ok_or_else(invalid)?;
    let mut checked = 0u64;
    let mut manifest = vec![0; manifest_entry.range.len()];
    let mut crc = 0;
    for (index, chunk) in manifest.chunks_mut(CHUNK).enumerate() {
        read_at(reader, source_len, manifest_entry.range.start + index * CHUNK, chunk, cancelled)?;
        crc = crc32_update(crc, chunk);
        checked += chunk.len() as u64;
        progress(checked, total_work);
    }
    if crc != manifest_entry.crc { return Err(invalid()); }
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
    if bindings.len() != attachments.len() || !bindings.into_iter().zip(attachments).all(|(ordinal, entry)| Some(ordinal) == entry.ordinal) {
        return Err(invalid());
    }
    let mut members = Vec::with_capacity(attachments.len());
    let mut buffer = [0u8; CHUNK];
    let mut discard = |_: [u8; 32], _: Vec<u8>| {};
    for entry in attachments {
        let ordinal = entry.ordinal.ok_or_else(invalid)?;
        let mut frame = GlbFrame::new(entry.range.len() as u64)?;
        let mut tree = ByteTreeWriter::default();
        let mut crc = 0;
        let mut offset = entry.range.start;
        while offset < entry.range.end {
            let length = (entry.range.end - offset).min(CHUNK);
            read_at(reader, source_len, offset, &mut buffer[..length], cancelled)?;
            let chunk = &buffer[..length];
            crc = crc32_update(crc, chunk);
            frame.feed(chunk)?;
            tree.push(chunk, &mut discard).map_err(|_| invalid())?;
            offset += length;
            checked += length as u64;
            progress(checked, total_work);
        }
        if crc != entry.crc { return Err(invalid()); }
        frame.finish()?;
        let reference = tree.finish(&mut discard).map_err(|_| invalid())?;
        members.push(Member { ordinal, range: entry.range.clone(), reference });
    }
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
    let validated = validate(&mut std::io::Cursor::new(bytes), length, schema, MAX_ARCHIVE, cancelled, progress)?;
    let mut completed = 0u64;
    let mut assets = BTreeMap::new();
    for member in validated.members {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        let size = member.range.len() as u64;
        let url = stage(&bytes[member.range], MAX_ARCHIVE as u64, cancelled, &mut |done, _| { let value = length as u64 + completed + done.min(size); if value < validated.total_work { progress(value, validated.total_work); } })?;
        if checked_url(&url, size)? != member.reference { return Err("portable-catalog.changed".into()); }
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
    stage: &mut CatalogStage<'_>,
) -> Result<NativePortableCatalog, String> {
    inspect_native_catalog_reader_with_limit(reader, length, schema, MAX_ARCHIVE, cancelled, progress, stage)
}

fn inspect_native_catalog_reader_with_limit<R: Read + Seek>(
    reader: &mut R, length: usize, schema: &str, archive_limit: usize, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64), stage: &mut CatalogStage<'_>,
) -> Result<NativePortableCatalog, String> {
    let validated = validate(reader, length, schema, archive_limit, cancelled, progress)?;
    let mut completed = 0u64;
    let mut assets = BTreeMap::new();
    for member in validated.members {
        if cancelled() { return Err("portable-catalog.cancelled".into()); }
        reader.seek(SeekFrom::Start(member.range.start as u64)).map_err(|_| invalid())?;
        let size = member.range.len() as u64;
        let mut span = (&mut *reader).take(size);
        let url = stage(&mut span, size, MESH_BYTES as u64, cancelled, &mut |done, _| { let value = length as u64 + completed + done.min(size); if value < validated.total_work { progress(value, validated.total_work); } })?;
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
    let mut file = super::native_regular_file::open_regular_read(path).map_err(|_| "import-failed")?;
    stage_native_catalog_file(&mut file, maximum, schema, cancelled, progress)
}

/// 🗝️ Stages the exact already-open selected file while its picker witness remains live.
pub fn stage_native_catalog_file(
    file: &mut std::fs::File, maximum: u32, schema: &str, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<NativePortableCatalog, &'static str> {
    stage_native_catalog_file_with(file, maximum, schema, MAX_ARCHIVE, cancelled, progress, &mut stage_validated_stream)
}

/// 📦️ Stages one validated file into its own source, releasing partial bytes on any refusal.
pub fn stage_native_catalog_owned_file(
    file: &mut std::fs::File, staging_parent: &std::path::Path, maximum: u32, schema: &str,
    cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64),
) -> Result<OwnedNativePortableCatalog, &'static str> {
    let mut source = None;
    let catalog = stage_native_catalog_file_with(file, maximum, schema, STREAMED_ARCHIVE_BYTES, cancelled, progress, &mut |reader, size, maximum, cancelled, progress| {
        if source.is_none() {
            source = Some(OwnedBlobSource::create(staging_parent).map_err(|error| error.to_string())?);
        }
        let source = source.as_ref().ok_or("model.staging-unavailable")?;
        stage_validated_owned_stream(source, reader, size, maximum, cancelled, progress)
    })?;
    let roots = catalog.assets.values().map(|url| parse_byte_file_url(url).ok_or("import-failed")).collect::<Result<Vec<_>, _>>()?;
    let attachments = NativeCatalogAttachments { source: source.ok_or("import-failed")?, roots };
    Ok(OwnedNativePortableCatalog { catalog, attachments })
}

fn stage_native_catalog_file_with(
    file: &mut std::fs::File, maximum: u32, schema: &str, archive_limit: usize, cancelled: &dyn Fn() -> bool,
    progress: &mut dyn FnMut(u64, u64), stage: &mut CatalogStage<'_>,
) -> Result<NativePortableCatalog, &'static str> {
    if cancelled() { return Err("import-cancelled"); }
    let before = file.metadata().map_err(|_| "import-failed")?;
    if !before.is_file() { return Err("import-failed"); }
    let length = before.len();
    if length > u64::from(maximum).min(archive_limit as u64) { return Err("import-size-limit"); }
    let size = usize::try_from(length).map_err(|_| "import-size-limit")?;
    let modified = before.modified().ok();
    let mut total_work = 0;
    let result = inspect_native_catalog_reader_with_limit(file, size, schema, archive_limit, cancelled, &mut |done, total| {
        total_work = total;
        if done < total { progress(done, total); }
    }, stage).map_err(|_| if cancelled() { "import-cancelled" } else { "import-failed" })?;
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

    #[test]
    fn private_file_staging_binds_exact_catalog_and_retires_on_refusal() {
        use semio_framework_blob_folder::BlobRead;
        use semio_framework_replication_mutation::ByteTreeReader;
        use std::{cell::Cell, fs, time::{SystemTime, UNIX_EPOCH}};

        let id = (std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
        let root = std::env::temp_dir().join(format!("semio-catalog-{}-{:x}", id.0, id.1));
        fs::create_dir(&root).unwrap();
        struct Clean(std::path::PathBuf);
        impl Drop for Clean {
            fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
        }
        let _cleanup = Clean(root.clone());
        let path = root.join("catalog.zip");
        let staging = root.join("private");
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let mesh = glb();
        let package = archive(true, manifest, &mesh);
        fs::write(&path, &package).unwrap();

        let mut file = fs::File::open(&path).unwrap();
        let result = stage_native_catalog_owned_file(&mut file, &staging, MAX_ARCHIVE as u32, "manifest", &|| false, &mut |_, _| {}).unwrap();
        assert_eq!(result.catalog.manifest, manifest);
        let reference = parse_byte_file_url(&result.catalog.assets[&1]).unwrap();
        assert_eq!(result.attachments.roots.as_slice(), &[reference]);
        let mut read = ByteTreeReader::new(&reference).unwrap();
        while let Some(link) = read.next() {
            let BlobRead::Present(bytes) = result.attachments.source.read(&link.hash).unwrap() else { panic!("catalog span missing") };
            read.accept(&bytes).unwrap();
        }
        assert_eq!(read.into_bytes().unwrap(), mesh);
        assert_eq!(fs::read_dir(&staging).unwrap().count(), 1);
        drop(result);
        assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);

        let cancelled = Cell::new(false);
        let refused = stage_native_catalog_owned_file(&mut file, &staging, MAX_ARCHIVE as u32, "manifest", &|| cancelled.get(), &mut |done, _| {
            if done > package.len() as u64 { cancelled.set(true); }
        });
        assert_eq!(refused.err(), Some("import-cancelled"));
        assert_eq!(fs::read_dir(&staging).unwrap().count(), 0);
    }

    #[test]
    fn five_dimensional_manifest_limit_is_checked_before_staging() {
        let prefix = r#"{"schema":"block5d.catalog.geometry.v2","representations":[null,{"url":"semio-catalog:meshes/1.glb"}],"padding":""#;
        let suffix = r#""}"#;
        let manifest = format!("{}{}{}", prefix, "x".repeat(manifest_limit("block5d.catalog.geometry.v2").unwrap()), suffix);
        let bytes = archive(true, &manifest, &glb());
        let mut reader = std::io::Cursor::new(&bytes);
        assert!(inspect_native_catalog_reader(&mut reader, bytes.len(), "block5d.catalog.geometry.v2", &|| false, &mut |_, _| {}, &mut |_, _, _, _, _| panic!("oversized manifest staged")).is_err());
    }

    #[test]
    fn owned_file_admits_above_buffered_cap_and_retires_its_source() {
        use semio_framework_blob_folder::BlobRead;
        use semio_framework_replication_mutation::ByteTreeReader;
        use std::{fs, time::{SystemTime, UNIX_EPOCH}};
        let law: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️catalog-cap.json")).unwrap();
        let id = (std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
        let root = std::env::temp_dir().join(format!("semio-catalog-cap-{}-{:x}", id.0, id.1));
        fs::create_dir(&root).unwrap();
        struct Clean(std::path::PathBuf);
        impl Drop for Clean { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
        let _cleanup = Clean(root.clone());
        let staging = root.join("private");
        let mesh = glb_sized(law["meshBytes"].as_u64().unwrap() as u32);
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let package = archive(true, manifest, &mesh);
        assert!(package.len() > BUFFERED_ARCHIVE_BYTES);
        let path = root.join("catalog.zip"); fs::write(&path, package).unwrap();
        let mut file = fs::File::open(path).unwrap();
        let maximum = law["streamedBytes"].as_u64().unwrap() as u32;
        assert_eq!(stage_native_catalog_file(&mut file, maximum, "manifest", &|| false, &mut |_, _| {}).err(), Some("import-size-limit"));
        let result = stage_native_catalog_owned_file(&mut file, &staging, maximum, "manifest", &|| false, &mut |_, _| {}).unwrap();
        let reference = parse_byte_file_url(&result.catalog.assets[&1]).unwrap();
        let mut read = ByteTreeReader::new(&reference).unwrap();
        while let Some(link) = read.next() {
            let BlobRead::Present(bytes) = result.attachments.source.read(&link.hash).unwrap() else { panic!("catalog span missing") };
            read.accept(&bytes).unwrap();
        }
        assert_eq!(read.into_bytes().unwrap(), mesh);
        drop(result);
        assert_eq!(fs::read_dir(staging).unwrap().count(), 0);
    }

    fn glb() -> Vec<u8> { glb_sized(1_440_388) }

    fn glb_sized(size: u32) -> Vec<u8> {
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
        let result = inspect_native_catalog(&bytes, "block5d.catalog.geometry.v2", &|| false, &mut |done, total| marks.push((done, total)), &mut |input, maximum, cancelled, progress| {
            stage_tree(&mut std::io::Cursor::new(input), input.len() as u64, maximum, cancelled, progress)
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
            let expected = stage_tree(&mut std::io::Cursor::new(&mesh), mesh.len() as u64, MAX_ARCHIVE as u64, &|| false, &mut |_, _| {}).unwrap();
            let result = inspect_native_catalog(&bytes, "manifest", &|| false, &mut |_, _| {}, &mut |source, maximum, cancelled, progress| {
                seen.extend_from_slice(source);
                stage_tree(&mut std::io::Cursor::new(source), source.len() as u64, maximum, cancelled, progress)
            }).unwrap();
            assert_eq!(result.manifest, manifest);
            assert_eq!(result.assets[&1], expected);
            assert_eq!(seen, mesh);
            let wrong_root = inspect_native_catalog(&bytes, "manifest", &|| false, &mut |_, _| {}, &mut |source, _, _, _| {
                Ok(format!("semio-blob:{}:{}b", "a".repeat(64), source.len()))
            });
            assert_eq!(wrong_root.err().as_deref(), Some("portable-catalog.changed"));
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
    fn seekable_archive_rejects_unbound_mesh_without_reading_its_payload() {
        struct CountReads { inner: std::io::Cursor<Vec<u8>>, bytes: usize }
        impl Read for CountReads {
            fn read(&mut self, data: &mut [u8]) -> std::io::Result<usize> {
                let read = self.inner.read(data)?;
                self.bytes += read;
                Ok(read)
            }
        }
        impl Seek for CountReads {
            fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> { self.inner.seek(position) }
        }
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":"semio-catalog:meshes/0.glb"}]}]}"#;
        for descriptor in [false, true] {
            let bytes = archive(descriptor, manifest, &glb());
            let length = bytes.len();
            let mut reader = CountReads { inner: std::io::Cursor::new(bytes), bytes: 0 };
            assert!(inspect_native_catalog_reader(&mut reader, length, "manifest", &|| false, &mut |_, _| {}, &mut |_, _, _, _, _| panic!("unbound member staged")).is_err());
            assert!(reader.bytes < 1024);
        }
    }

    #[test]
    fn seekable_archive_skips_false_directory_end_inside_archive_comment() {
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let mut bytes = archive(true, manifest, &glb());
        let end = bytes.len();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🔣️stored.json")).unwrap();
        let hex = fixture["commentWithFalseEndRecord"].as_str().unwrap();
        let comment = (0..hex.len()).step_by(2).map(|offset| u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap()).collect::<Vec<_>>();
        bytes[end - 2..end].copy_from_slice(&(comment.len() as u16).to_le_bytes());
        bytes.extend(comment);
        let length = bytes.len();
        let parsed = inspect_native_catalog_reader(&mut std::io::Cursor::new(bytes), length, "manifest", &|| false, &mut |_, _| {}, &mut stage_tree).unwrap();
        assert_eq!(parsed.manifest, manifest);
        assert_eq!(parsed.assets.len(), 1);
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
    fn seekable_inspector_cancels_after_staging_begins_without_completing() {
        use std::cell::Cell;
        let manifest = r#"{"schema":"manifest","objectKinds":[{"representations":[{"url":""},{"url":"semio-catalog:meshes/1.glb"}]}]}"#;
        let bytes = archive(true, manifest, &glb());
        let mut reader = std::io::Cursor::new(&bytes);
        let cancelled = Cell::new(false);
        let mut marks = Vec::new();
        let result = inspect_native_catalog_reader(&mut reader, bytes.len(), "manifest", &|| cancelled.get(), &mut |done, total| marks.push((done, total)), &mut |span, size, maximum, check, progress| {
            let result = stage_tree(span, size, maximum, check, progress);
            cancelled.set(true);
            result
        });
        assert_eq!(result.err().as_deref(), Some("portable-catalog.cancelled"));
        assert!(marks.iter().any(|(done, _)| *done > bytes.len() as u64));
        assert!(marks.iter().all(|(done, total)| done < total));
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
