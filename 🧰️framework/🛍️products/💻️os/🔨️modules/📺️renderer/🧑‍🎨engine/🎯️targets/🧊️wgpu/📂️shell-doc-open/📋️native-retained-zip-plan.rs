//! 📋 Admits a bounded retained ZIP plan before an owner-bound native transaction.

use super::native_stored_download::{StoredDownloadContent, StoredDownloadEntry};
use super::native_stored_zip::{stage_current_stored_zip, StagedStoredZip};
use semio_framework_blob_port::scoped_byte_read::ByteReadScope;
use semio_framework_deflate::zip_archive::bundle::{portable_catalog, BundleBudget};
use semio_framework_replication_mutation::{parse_address_text, parse_byte_file_url, ByteReference};
use std::{future::Future, path::Path};

const MAXIMUM_PLAN: usize = 256 * 1024;
const MAXIMUM_ARCHIVE: usize = portable_catalog::STREAMED_ARCHIVE_BYTES;
const MAXIMUM_INLINE_MEMBER: u64 = 750_000;

enum Content { Text(String), Bytes(Vec<u8>), Reference(ByteReference) }
struct Entry { path: String, content: Content }

/// 🗂 A fully bounded plan whose byte references still require current-actor authorization.
pub struct NativeRetainedZipPlan { revision: [u8; 32], entries: Vec<Entry>, archive_bytes: usize }

fn safe_path(path: &str) -> bool {
    if path.is_empty() || path.len() > 256 || !path.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'/' | b'-')) { return false; }
    path.split('/').all(|part| {
        if part.is_empty() || part == "." || part == ".." || part.ends_with('.') { return false; }
        let name = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if matches!(name.as_str(), "CON" | "PRN" | "AUX" | "NUL") { return false; }
        let bytes = name.as_bytes();
        !(bytes.len() == 4 && (bytes.starts_with(b"COM") || bytes.starts_with(b"LPT")) && matches!(bytes[3], b'1'..=b'9'))
    })
}

impl NativeRetainedZipPlan {
    /// 📥 Rejects malformed plans and computes the exact ZIP32 stored size before any I/O.
    pub fn parse(data: &str, filename: &str, mime: &str) -> Result<Self, &'static str> {
        let invalid = "retained-zip.invalid-plan";
        if mime != "application/zip" || filename.len() <= 4 || filename.len() > 255 || !filename.to_ascii_lowercase().ends_with(".zip")
            || filename.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':')) { return Err("retained-zip.invalid-download"); }
        if data.len() > MAXIMUM_PLAN { return Err(invalid); }
        let value: serde_json::Value = serde_json::from_str(data).map_err(|_| invalid)?;
        let object = value.as_object().filter(|value| value.len() == 3).ok_or(invalid)?;
        if object.get("version").and_then(serde_json::Value::as_u64) != Some(1) { return Err(invalid); }
        let revision = object.get("revision").and_then(serde_json::Value::as_str).and_then(parse_address_text).ok_or(invalid)?;
        let rows = object.get("entries").and_then(serde_json::Value::as_array).filter(|rows| !rows.is_empty() && rows.len() <= portable_catalog::MESH_COUNT + 1).ok_or(invalid)?;
        let mut entries = Vec::with_capacity(rows.len());
        let mut names: Vec<String> = Vec::new();
        let mut budget = BundleBudget::default();
        for row in rows {
            let row = row.as_object().filter(|row| row.len() == 2).ok_or(invalid)?;
            let path = row.get("path").and_then(serde_json::Value::as_str).filter(|path| safe_path(path)).ok_or(invalid)?;
            let folded = path.to_ascii_lowercase();
            if names.iter().any(|prior| prior == &folded || prior.strip_prefix(folded.as_str()).is_some_and(|tail| tail.starts_with('/')) || folded.strip_prefix(prior.as_str()).is_some_and(|tail| tail.starts_with('/'))) { return Err(invalid); }
            names.push(folded);
            let (content, size) = if let Some(text) = row.get("text").and_then(serde_json::Value::as_str) {
                (Content::Text(text.to_owned()), text.len() as u64)
            } else if let Some(encoded) = row.get("base64").and_then(serde_json::Value::as_str) {
                let bytes = semio_framework_io_base64::base64_standard_decode(encoded).map_err(|_| invalid)?;
                if semio_framework_io_base64::base64_standard_encode(&bytes) != encoded { return Err(invalid); }
                let size = bytes.len() as u64; (Content::Bytes(bytes), size)
            } else if let Some(url) = row.get("reference").and_then(serde_json::Value::as_str) {
                let reference = parse_byte_file_url(url).ok_or(invalid)?;
                if reference.byte_size > portable_catalog::MESH_BYTES as u64 { return Err("retained-zip.member-size"); }
                (Content::Reference(reference), reference.byte_size)
            } else { return Err(invalid); };
            if !matches!(&content, Content::Reference(_)) && size > MAXIMUM_INLINE_MEMBER { return Err("retained-zip.extent"); }
            let size = usize::try_from(size).map_err(|_| "retained-zip.extent")?;
            budget.admit(path.len(), size, MAXIMUM_ARCHIVE).map_err(|_| "retained-zip.extent")?;
            entries.push(Entry { path: path.to_owned(), content });
        }
        Ok(Self { revision, entries, archive_bytes: budget.archive_bytes() })
    }

    /// 🔐 Stages only after the caller's exact actor query authorizes this plan's current revision.
    pub async fn stage<F, Fut>(&self, directory: &Path, scope: ByteReadScope, current: &dyn Fn() -> Option<ByteReadScope>, cancelled: &dyn Fn() -> bool, progress: &mut dyn FnMut(u64, u64), query: F) -> Result<StagedStoredZip, String>
    where F: FnMut(String) -> Fut, Fut: Future<Output = Result<Vec<u8>, String>> {
        if scope.revision != self.revision { return Err("current-byte-references.changed".into()); }
        let entries: Vec<_> = self.entries.iter().map(|entry| StoredDownloadEntry { path: &entry.path, content: match &entry.content {
            Content::Text(text) => StoredDownloadContent::Text(text), Content::Bytes(bytes) => StoredDownloadContent::Bytes(bytes), Content::Reference(reference) => StoredDownloadContent::Reference(*reference),
        }}).collect();
        stage_current_stored_zip(directory, &entries, scope, current, MAXIMUM_ARCHIVE as u64, self.archive_bytes as u64, 2048, cancelled, progress, query).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_canonical_entries_and_refuses_unsafe_or_ambiguous_names() {
        let revision = "04".repeat(32);
        let plan = |entries| serde_json::json!({"version":1,"revision":revision,"entries":entries}).to_string();
        let valid = plan(serde_json::json!([{"path":"catalog.json","text":"{}"},{"path":"meshes/1.glb","base64":"AQID"}]));
        assert!(NativeRetainedZipPlan::parse(&valid, "catalog.zip", "application/zip").is_ok());
        let aliases = plan(serde_json::json!([{"path":"A","text":"x"},{"path":"a/b","text":"y"}]));
        assert!(NativeRetainedZipPlan::parse(&aliases, "catalog.zip", "application/zip").is_err());
        let device = plan(serde_json::json!([{"path":"CON.txt","text":"x"}]));
        assert!(NativeRetainedZipPlan::parse(&device, "catalog.zip", "application/zip").is_err());
        let noncanonical = plan(serde_json::json!([{"path":"x","base64":"AB=="}]));
        assert!(NativeRetainedZipPlan::parse(&noncanonical, "catalog.zip", "application/zip").is_err());
    }
    #[test]
    fn retained_members_can_use_the_archive_budget_with_descriptors() {
        let limits: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/📚️bundle/🎒️catalog/🔣️.json")).unwrap();
        let limits = &limits["const"];
        assert_eq!(portable_catalog::STREAMED_ARCHIVE_BYTES, limits["streamedArchiveBytes"].as_u64().unwrap() as usize);
        assert_eq!(portable_catalog::MESH_BYTES, limits["meshBytes"].as_u64().unwrap() as usize);
        assert_eq!(portable_catalog::BUFFERED_ARCHIVE_BYTES, limits["bufferedArchiveBytes"].as_u64().unwrap() as usize);
        assert_eq!(portable_catalog::manifest_limit("manifest"), Some(limits["manifest3dBytes"].as_u64().unwrap() as usize));
        assert_eq!(portable_catalog::manifest_limit("block5d.catalog.geometry.v2"), Some(limits["manifest5dBytes"].as_u64().unwrap() as usize));

        let first = "meshes/0.glb";
        let second = "meshes/1.glb";
        let plan = |large, small| serde_json::json!({
            "version":1,"revision":"04".repeat(32),
            "entries":[
                {"path":"catalog.json","text":"{}"},
                {"path":first,"reference":format!("semio-blob:{}:{large}b","a".repeat(64))},
                {"path":second,"reference":format!("semio-blob:{}:{small}b","b".repeat(64))}
            ]
        }).to_string();
        let whole_mesh = portable_catalog::MESH_BYTES;
        let remaining = MAXIMUM_ARCHIVE - whole_mesh - 22 - 3 * 92 - 2 * (first.len() + second.len() + "catalog.json".len()) - 2;
        assert_eq!(NativeRetainedZipPlan::parse(&plan(whole_mesh, remaining), "catalog.zip", "application/zip").unwrap().archive_bytes, MAXIMUM_ARCHIVE);
        assert!(matches!(NativeRetainedZipPlan::parse(&plan(whole_mesh, remaining + 1), "catalog.zip", "application/zip"), Err("retained-zip.extent")));
        assert!(matches!(NativeRetainedZipPlan::parse(&plan(whole_mesh + 1, 1), "catalog.zip", "application/zip"), Err("retained-zip.member-size")));
    }
}
