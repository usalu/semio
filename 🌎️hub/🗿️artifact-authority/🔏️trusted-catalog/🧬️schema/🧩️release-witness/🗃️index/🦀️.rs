//! 🗃️ Generation binding for private package-committed release witnesses.

use serde::Deserialize;
use crate::schema::TrustedBundleFileV1;

/// 🧬️ The private generation index schema.
pub const TRUSTED_RELEASE_WITNESS_INDEX_SCHEMA_V1: &str = include_str!("🔣️.json");

/// 📦️ One expected witness reference derived from the verified selected closure.
pub struct ExpectedReleaseWitnessIndexEntryV1<'a> { pub plugin_id: &'a str, pub package_id: &'a str, pub release_witness: &'a TrustedBundleFileV1 }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Entry { plugin_id: String, package_id: String, release_witness: TrustedBundleFileV1 }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Index { version: u8, generation_id: String, source_cut_digest: String, groups: Vec<Entry> }

/// 🔗️ Compares an index to the already verified mixed generation and its ordered package records.
pub fn verify_release_witness_index_v1(bytes: &[u8], generation: &str, source_cut: &str, expected: &[ExpectedReleaseWitnessIndexEntryV1<'_>]) -> Result<(), &'static str> {
    if bytes.is_empty() || bytes.len() > 4_194_304 || expected.is_empty() || expected.len() > 4096 || crate::decode_digest(generation, "generation").is_err() || crate::decode_digest(source_cut, "source cut").is_err() { return Err("witness index bounds"); }
    let index: Index = serde_json::from_slice(bytes).map_err(|_| "closed witness index")?;
    if index.version != 1 || index.generation_id != generation || index.source_cut_digest != source_cut || index.groups.len() != expected.len() { return Err("witness index generation"); }
    let mut names = std::collections::BTreeSet::new();
    for (row, want) in index.groups.iter().zip(expected) {
        let actual = &row.release_witness; let file = want.release_witness;
        if row.plugin_id != want.plugin_id || row.package_id != want.package_id || !names.insert(&row.plugin_id) || actual.path != file.path || actual.byte_length != file.byte_length || actual.sha256 != file.sha256 { return Err("witness index package reference"); }
    }
    Ok(())
}
