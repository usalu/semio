//! 🔐️ The taxonomy document: the one schema-owned vocabulary of file kinds, contracts, package ecosystems and area states. Loaded
//! once per command from `📚️library/🔣️taxonomy.json`; accessors read the raw document so each consumer asks only for the fields it
//! needs. Unlike the TypeScript loader it does not audit the document (that is the schema audit's job).
//! @see 🔐️taxonomy-authority/🟦️.ts

use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

/// 📍️ The taxonomy document, relative to the repository root.
pub const TAXONOMY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";
const POLICY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json";

/// 📚️ The loaded taxonomy and the policy-declared generated directory names.
#[derive(Debug)]
pub struct Taxonomy {
    document: Value,
    generated: HashSet<String>,
    opaque: HashSet<String>,
}

impl Taxonomy {
    /// 📥️ Reads the taxonomy and generated-directory policy of the repository at `root`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let read = |relative: &str| -> Result<Value, String> {
            let text = std::fs::read_to_string(root.join(relative)).map_err(|error| format!("[taxonomy] cannot read {relative}: {error}"))?;
            serde_json::from_str(&text).map_err(|error| format!("[taxonomy] invalid JSON in {relative}: {error}"))
        };
        Ok(Self::from_documents(read(TAXONOMY_PATH)?, &read(POLICY_PATH)?))
    }

    /// 🧱️ Builds a taxonomy from already parsed documents.
    pub fn from_documents(document: Value, policy: &Value) -> Self {
        let generated = policy["generatedDirectories"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
        let opaque = document["pathExclusions"].as_object().into_iter().flat_map(|rows| rows.values()).filter_map(|row| row["path"].as_str())
            .map(|path| path.trim_start_matches("./").trim_end_matches('/').to_owned()).collect();
        Self { document, generated, opaque }
    }

    /// 📄️ The raw document.
    pub fn document(&self) -> &Value { &self.document }

    /// 🔎️ One top-level field, `null` when absent.
    pub fn get(&self, key: &str) -> &Value { &self.document[key] }

    /// 🔤️ A top-level string field, empty when absent.
    pub fn text(&self, key: &str) -> &str { self.document[key].as_str().unwrap_or_default() }

    /// 📋️ A top-level string array, empty when absent.
    pub fn list(&self, key: &str) -> Vec<&str> { self.document[key].as_array().into_iter().flatten().filter_map(Value::as_str).collect() }

    /// 🗂️ The string value of `document[table][key]`.
    pub fn table_text(&self, table: &str, key: &str) -> Option<&str> { self.document[table][key].as_str() }

    /// 🗑️ True for a policy-declared generated directory name.
    pub fn is_generated_directory(&self, name: &str) -> bool { self.generated.contains(name) }

    /// 🧾️ Every canonical kind-only filename of one file kind: its emoji joined with each extension chain.
    pub fn file_kind_filenames(&self, kind: &str) -> Vec<String> {
        let row = &self.document["fileKinds"][kind];
        let emoji = row["emoji"].as_str().unwrap_or_default();
        row["extensionChains"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|chain| format!("{emoji}{chain}")).collect()
    }

    /// 🍃️ The schema-ordered primary filename of a file kind.
    pub fn canonical_primary_filename(&self, kind: &str) -> Result<String, String> {
        self.file_kind_filenames(kind).into_iter().next().ok_or_else(|| format!("File kind {} must declare a primary extension chain.", serde_json::json!(kind)))
    }

    /// 🧭️ The primary filename of the file kind a mapping such as `exampleFileKinds` assigns to `key`.
    pub fn mapped_filename(&self, mapping: &str, key: &str) -> Result<String, String> {
        let kind = self.document[mapping][key].as_str().ok_or_else(|| format!("[taxonomy] no file-kind mapping for {}.", serde_json::json!(key)))?;
        self.canonical_primary_filename(kind)
    }

    /// 📛️ The exact filename a fixed or configurable entry contract declares.
    pub fn contract_filename(&self, id: Option<&str>) -> Option<String> {
        let id = id?;
        if let Some(pattern) = self.document["fixedFilenameContracts"][id]["pathPattern"].as_str() {
            return Some(pattern[pattern.rfind('/').map_or(0, |index| index + 1)..].to_owned());
        }
        self.document["configurableEntryContracts"][id]["filename"].as_str().map(str::to_owned)
    }

    /// 🚫️ True when a repository-relative path lies in or below an opaque exclusion.
    pub fn is_excluded_rel(&self, rel: &str) -> bool {
        let rel = rel.replace('\\', "/");
        let rel = rel.trim_start_matches("./");
        if rel.starts_with("..") { return false; }
        let mut end = 0;
        loop {
            match rel[end..].find('/') {
                Some(offset) => { end += offset; if self.opaque.contains(&rel[..end]) { return true; } end += 1; }
                None => return self.opaque.contains(rel),
            }
        }
    }

    /// 🚫️ Like [`Taxonomy::is_excluded_rel`] for an absolute path below `root`.
    pub fn is_excluded(&self, root: &Path, candidate: &Path) -> bool {
        candidate.strip_prefix(root).map_or(false, |rel| self.is_excluded_rel(&rel.to_string_lossy()))
    }

    /// 🏞️ The declared state of the longest `areas` key covering a repository-relative path.
    pub fn area_of(&self, rel: &str) -> Option<&str> {
        let rel = rel.replace('\\', "/");
        let rel = rel.trim_start_matches("./");
        self.document["areas"].as_object()?.iter().filter(|(key, _)| rel == key.as_str() || rel.starts_with(&format!("{key}/"))).max_by_key(|(key, _)| key.len()).and_then(|(_, state)| state.as_str())
    }
}
