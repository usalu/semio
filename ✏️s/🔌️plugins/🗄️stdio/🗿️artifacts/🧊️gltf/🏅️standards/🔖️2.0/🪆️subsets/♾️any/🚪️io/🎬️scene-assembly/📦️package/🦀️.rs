//! 📦️ Opens a document delivered as several files or a `.zip`: relative buffer and image URIs are resolved inside the
//! package and the result is a self-contained snapshot. A path that leaves the package is refused.

use super::body::sniffed_mime;
use super::{GltfFinding, GltfSeverity};
use crate::standards::v2_0::subsets::any::io::data_uri::{decode_data_uri_at_most, has_scheme};
use crate::standards::v2_0::subsets::any::io::import::{BufferSource, read_glb_document, read_gltf_document};
use crate::standards::v2_0::subsets::any::io::{data_uri_encoded_len, percent_decode, try_encode_data_uri};
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm;
use crate::standards::v2_0::subsets::any::schema::snapshot_root::{GltfSnapshot, STDIO_GLTF_DOCUMENT_SCHEMA};
use semio_framework_deflate::zip_archive::{ZipArchive, ZipArchiveError};
use std::collections::BTreeMap;

#[cfg(any(test, feature = "testing"))]
#[path = "🧵️intake/🦀️.rs"]
mod intake;
#[cfg(any(test, feature = "testing"))]
#[path = "uri-key.rs"]
pub(crate) mod uri_key;
#[cfg(feature = "testing")]
pub use intake::{PackageMemberBytes, SourceArchive, SourceArchiveSet, SourceExclusive, SourcePreflight, StableSource, retirement_step};
#[cfg(any(test, feature = "testing"))]
#[path = "🎯️root-policy/🦀️.rs"]
mod root_policy;
#[cfg(any(test, feature = "testing"))]
#[path = "🎞️range-read/🦀️.rs"]
mod range_read;
#[cfg(any(test, feature = "testing"))]
#[path = "🪟️glb-layout/🦀️.rs"]
mod glb_layout;
#[cfg(test)]
#[path = "🧷️verified-member/🦀️.rs"]
mod verified_member;

/// 🧱️ The most bytes all archive entries of one package may unpack to.
const MAX_UNPACKED_BYTES: usize = 1 << 30;
/// 🗂️ The most files one package may hold.
const MAX_FILES: usize = 4096;

fn refusal(code: &'static str, pointer: &str, en: &str, de: &str) -> GltfFinding {
    GltfFinding::new(GltfSeverity::Error, code, pointer, en, de)
}

fn too_large(name: &str) -> GltfFinding {
    refusal("package-too-large", name, "The package holds too much data.", "Das Paket enthält zu viele Daten.")
}

fn claim_resource_bytes(remaining: &mut usize, bytes: usize, name: &str) -> Result<(), GltfFinding> {
    *remaining = remaining.checked_sub(bytes).ok_or_else(|| too_large(name))?;
    Ok(())
}

/// 🚧️ The normal form of a path below the package root; `None` when it is absolute or climbs above the root.
fn normalise(base: &str, path: &str) -> Option<String> {
    if path.starts_with(['/', '\\']) || path.contains(':') || path.contains('\0') {
        return None;
    }
    let mut segments: Vec<&str> = base.split('/').filter(|segment| !segment.is_empty()).collect();
    for segment in path.split(['/', '\\']) {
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

fn unpack(files: impl IntoIterator<Item = (String, Vec<u8>)>) -> Result<BTreeMap<String, Vec<u8>>, GltfFinding> {
    let unsafe_path = |name: &str| refusal("package-unsafe-path", name, "The package contains a path that leaves it.", "Das Paket enthält einen Pfad, der aus ihm hinausführt.");
    let duplicate = |name: &str| refusal("package-duplicate-path", name, "The package contains more than one file at this path.", "Das Paket enthält mehrere Dateien unter diesem Pfad.");
    let mut out = BTreeMap::new();
    let mut budget = MAX_UNPACKED_BYTES;
    for (name, bytes) in files {
        if !name.to_ascii_lowercase().ends_with(".zip") {
            let path = normalise("", &name).ok_or_else(|| unsafe_path(&name))?;
            if out.contains_key(&path) { return Err(duplicate(&name)); }
            if out.len() >= MAX_FILES || bytes.len() > budget { return Err(too_large(&name)); }
            budget -= bytes.len();
            out.insert(path, bytes);
            continue;
        }
        let broken = |_| refusal("package-invalid-archive", &name, "The archive cannot be read.", "Das Archiv ist nicht lesbar.");
        let archive = ZipArchive::parse_with_entry_limit(&bytes, MAX_FILES).map_err(|error| match error {
            ZipArchiveError::EntryLimit { .. } => too_large(&name),
            error => broken(error),
        })?;
        let members = archive.entries().iter().filter(|entry| !entry.name.ends_with('/'));
        let (member_count, declared_bytes) = members.clone().fold((0, 0usize), |(count, total), entry| (count + 1, total.saturating_add(entry.raw_len as usize)));
        if member_count > MAX_FILES - out.len() || declared_bytes > budget { return Err(too_large(&name)); }
        for entry in members {
            let path = normalise("", &entry.name).ok_or_else(|| unsafe_path(&entry.name))?;
            if out.contains_key(&path) { return Err(duplicate(&entry.name)); }
            let content = archive.read_entry(entry, budget).map_err(broken)?;
            budget -= content.len();
            out.insert(path, content);
        }
    }
    Ok(out)
}

/// 🔎️ The normalized path named by a package-relative URI.
fn resource_path(base: &str, uri: &str) -> Result<Option<String>, GltfFinding> {
    let path_end = uri.find(['?', '#']).unwrap_or(uri.len());
    let path = &uri[..path_end];
    if path.is_empty() || has_scheme(path) || path.contains("://") {
        return Ok(None);
    }
    let decoded = path.contains('%').then(|| percent_decode(path)).and_then(Result::ok).and_then(|bytes| String::from_utf8(bytes).ok());
    normalise(base, decoded.as_deref().unwrap_or(path)).map(Some).ok_or_else(|| refusal("package-unsafe-path", uri, "The document refers to a file outside the package.", "Das Dokument verweist auf eine Datei außerhalb des Pakets."))
}

/// 📂️ Opens `.glb`, `.gltf` with its files, or a `.zip` of these. A referenced file that is not in the package stays an
/// external URI, which the assembly reports.
pub fn import_package(files: impl IntoIterator<Item = (String, Vec<u8>)>) -> Result<GltfSnapshot, GltfFinding> {
    assemble(unpack(files)?, MAX_UNPACKED_BYTES)
}

fn assemble(mut entries: BTreeMap<String, Vec<u8>>, mut resource_bytes: usize) -> Result<GltfSnapshot, GltfFinding> {
    let (name, bytes) = entries
        .iter()
        .filter(|(name, _)| {
            let lower = name.to_ascii_lowercase();
            (lower.ends_with(".gltf") || lower.ends_with(".glb")) && !name.starts_with("__MACOSX/")
        })
        .min_by_key(|(name, _)| (name.matches('/').count(), name.as_str()))
        .ok_or_else(|| refusal("package-without-document", "", "The files contain no .glb or .gltf document.", "Die Dateien enthalten kein .glb- oder .gltf-Dokument."))?;
    let parsed = if bytes.starts_with(b"glTF") {
        read_glb_document(bytes).map(|glb| (glb.document, glb.bin, GltfSourceForm::Glb, glb.omitted_opaque_glb_chunks))
    } else {
        read_gltf_document(bytes).map(|document| (document, None, GltfSourceForm::Json, false))
    };
    let (document, bin, source_form, omitted_opaque_glb_chunks) = parsed.map_err(|error| refusal("invalid-document", name, &format!("The document cannot be read: {error}"), &format!("Das Dokument ist nicht lesbar: {error}")))?;
    let embedded_uris = document.buffers.iter().filter_map(|buffer| buffer.uri.as_deref())
        .chain(document.images.iter().filter_map(|image| image.uri.as_deref()))
        .filter(|uri| has_scheme(uri));
    for uri in embedded_uris {
        claim_resource_bytes(&mut resource_bytes, uri.len(), name)?;
    }
    let mut buffers = Vec::new();
    buffers.try_reserve_exact(document.buffers.len()).map_err(|_| too_large(name))?;
    for (ordinal, buffer) in document.buffers.iter().enumerate() {
        let resolved = match BufferSource::for_buffer(buffer, ordinal) {
            BufferSource::DataUri(uri) => {
                let bytes = decode_data_uri_at_most(uri, resource_bytes).map_err(|_| too_large(name))?.unwrap_or_default();
                claim_resource_bytes(&mut resource_bytes, bytes.len(), name)?;
                bytes
            }
            BufferSource::GlbBin => {
                let embedded = bin.unwrap_or_default();
                claim_resource_bytes(&mut resource_bytes, embedded.len(), name)?;
                let mut bytes = Vec::new();
                bytes.try_reserve_exact(embedded.len()).map_err(|_| too_large(name))?;
                bytes.extend_from_slice(embedded);
                bytes
            }
            BufferSource::External(_) | BufferSource::Missing => Vec::new(),
        };
        buffers.push(resolved);
    }
    let mut snapshot = GltfSnapshot { schema: STDIO_GLTF_DOCUMENT_SCHEMA.into(), document, buffers, source_form, omitted_opaque_glb_chunks };
    let base = name.rsplit_once('/').map_or("", |(base, _)| base);
    let mut last_buffer = BTreeMap::new();
    for (index, buffer) in snapshot.document.buffers.iter_mut().enumerate() {
        let Some(uri) = buffer.uri.as_deref() else { continue };
        let Some(path) = resource_path(base, uri)? else { continue };
        let Some(bytes) = entries.get(&path) else { continue };
        claim_resource_bytes(&mut resource_bytes, bytes.len(), &path)?;
        if let Some(previous) = last_buffer.insert(path, index) {
            let buffer = &mut snapshot.buffers[previous];
            buffer.try_reserve_exact(bytes.len()).map_err(|_| too_large(name))?;
            buffer.extend_from_slice(bytes);
        }
        buffer.uri = None;
    }
    for image in &mut snapshot.document.images {
        let Some(uri) = image.uri.as_deref() else { continue };
        let Some(path) = resource_path(base, uri)? else { continue };
        if let Some(bytes) = entries.get(&path) {
            let mime = sniffed_mime(bytes).or(image.mime_type.as_deref()).unwrap_or("application/octet-stream");
            let size = data_uri_encoded_len(mime, bytes.len()).ok_or_else(|| too_large(&path))?;
            claim_resource_bytes(&mut resource_bytes, size, &path)?;
            image.uri = Some(try_encode_data_uri(mime, bytes).map_err(|_| too_large(&path))?);
        }
    }
    for (path, index) in last_buffer {
        snapshot.buffers[index] = entries.remove(&path).expect("a resolved buffer source is still staged");
    }
    Ok(snapshot)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
