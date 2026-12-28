//! 📦️ Opens a document delivered as several files or a `.zip`: relative buffer and image URIs are resolved inside the
//! package and the result is a self-contained snapshot. A path that leaves the package is refused.

use super::body::sniffed_mime;
use super::{GltfFinding, GltfSeverity};
use crate::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use crate::standards::v2_0::subsets::any::io::{encode_data_uri, percent_decode};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;
use semio_framework_deflate::zip_archive::ZipArchive;
use std::collections::BTreeMap;

/// 🧱️ The most bytes all archive entries of one package may unpack to.
const MAX_UNPACKED_BYTES: usize = 1 << 30;
/// 🗂️ The most files one package may hold.
const MAX_FILES: usize = 4096;

fn refusal(code: &'static str, pointer: &str, en: &str, de: &str) -> GltfFinding {
    GltfFinding::new(GltfSeverity::Error, code, pointer, en, de)
}

/// 🚧️ The normal form of a path below the package root; `None` when it is absolute or climbs above the root.
fn normalise(base: &str, path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || path.contains(':') || path.contains('\0') {
        return None;
    }
    let mut segments: Vec<&str> = base.split('/').filter(|segment| !segment.is_empty()).collect();
    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                segments.pop()?;
            }
            segment => segments.push(segment),
        }
    }
    Some(segments.join("/"))
}

fn unpack(files: &[(String, Vec<u8>)]) -> Result<BTreeMap<String, Vec<u8>>, GltfFinding> {
    let unsafe_path = |name: &str| refusal("package-unsafe-path", name, "The package contains a path that leaves it.", "Das Paket enthält einen Pfad, der aus ihm hinausführt.");
    let too_large = |name: &str| refusal("package-too-large", name, "The package holds too much data.", "Das Paket enthält zu viele Daten.");
    let mut out = BTreeMap::new();
    let mut budget = MAX_UNPACKED_BYTES;
    for (name, bytes) in files {
        if !name.to_ascii_lowercase().ends_with(".zip") {
            out.insert(normalise("", name).ok_or_else(|| unsafe_path(name))?, bytes.clone());
            continue;
        }
        let broken = |_| refusal("package-invalid-archive", name, "The archive cannot be read.", "Das Archiv ist nicht lesbar.");
        let archive = ZipArchive::parse(bytes).map_err(broken)?;
        for entry in archive.entries().iter().filter(|entry| !entry.name.ends_with('/')) {
            let path = normalise("", &entry.name).ok_or_else(|| unsafe_path(&entry.name))?;
            let content = archive.read_entry(entry, budget).map_err(broken)?;
            budget -= content.len();
            out.insert(path, content);
            if out.len() > MAX_FILES {
                return Err(too_large(name));
            }
        }
    }
    if out.len() > MAX_FILES {
        return Err(too_large(""));
    }
    Ok(out)
}

/// 🔎️ The packaged file a relative URI names; `None` for data and remote URIs and for files that are not packaged.
fn find<'a>(entries: &'a BTreeMap<String, Vec<u8>>, base: &str, uri: &str) -> Result<Option<&'a Vec<u8>>, GltfFinding> {
    if uri.starts_with("data:") || uri.contains("://") {
        return Ok(None);
    }
    let decoded = percent_decode(uri).ok().and_then(|bytes| String::from_utf8(bytes).ok()).unwrap_or_else(|| uri.to_string());
    let path = normalise(base, &decoded).ok_or_else(|| refusal("package-unsafe-path", uri, "The document refers to a file outside the package.", "Das Dokument verweist auf eine Datei außerhalb des Pakets."))?;
    Ok(entries.get(&path))
}

/// 📂️ Opens `.glb`, `.gltf` with its files, or a `.zip` of these. A referenced file that is not in the package stays an
/// external URI, which the assembly reports.
pub fn import_package(files: &[(String, Vec<u8>)]) -> Result<GltfSnapshot, GltfFinding> {
    let entries = unpack(files)?;
    let (name, bytes) = entries
        .iter()
        .filter(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            (lower.ends_with(".gltf") || lower.ends_with(".glb")) && !name.starts_with("__MACOSX/")
        })
        .min_by_key(|(name, _)| (name.matches('/').count(), name.as_str()))
        .ok_or_else(|| refusal("package-without-document", "", "The files contain no .glb or .gltf document.", "Die Dateien enthalten kein .glb- oder .gltf-Dokument."))?;
    let parsed = if bytes.starts_with(b"glTF") { decode_glb(bytes) } else { parse_gltf_document(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)) };
    let mut snapshot = parsed.map_err(|error| refusal("invalid-document", name, &format!("The document cannot be read: {error}"), &format!("Das Dokument ist nicht lesbar: {error}")))?;
    let base = name.rsplit_once('/').map_or("", |(base, _)| base);
    for (index, buffer) in snapshot.document.buffers.iter_mut().enumerate() {
        let Some(uri) = buffer.uri.as_deref() else { continue };
        if let Some(bytes) = find(&entries, base, uri)? {
            snapshot.buffers[index] = bytes.clone();
            buffer.uri = None;
        }
    }
    for image in &mut snapshot.document.images {
        let Some(uri) = image.uri.as_deref() else { continue };
        if let Some(bytes) = find(&entries, base, uri)? {
            let mime = sniffed_mime(bytes).map(str::to_string).or_else(|| image.mime_type.clone()).unwrap_or_else(|| "application/octet-stream".into());
            image.uri = Some(encode_data_uri(&mime, bytes));
        }
    }
    Ok(snapshot)
}
