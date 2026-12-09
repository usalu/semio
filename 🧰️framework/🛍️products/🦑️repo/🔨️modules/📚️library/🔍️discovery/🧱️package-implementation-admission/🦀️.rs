//! 🧱️ Package implementation and directory admission: which implementation a package boundary admits because its build tool addresses code by
//! directory, and which directories may exist below a package root (build units, manifest-declared entries, fixed-contract trees).
//! @see 🧱️package-implementation-admission/🟦️.ts

use serde_json::Value;
use std::collections::HashSet;

/// 🧱️ The nested build-unit form a package boundary admits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImplementationAdmission { NestedSourceUnit { unit_source_file_kind_id: String }, NestedManifestUnit { unit_manifest_contract_id: String } }

impl ImplementationAdmission {
    /// 📥️ Reads `packageBoundaryRules[*].implementationAdmission`; absent or unknown forms admit nothing.
    pub fn from_value(row: &Value) -> Option<Self> {
        match row["form"].as_str()? {
            "nested-source-unit" => Some(Self::NestedSourceUnit { unit_source_file_kind_id: row["unitSourceFileKindId"].as_str()?.to_owned() }),
            "nested-manifest-unit" => Some(Self::NestedManifestUnit { unit_manifest_contract_id: row["unitManifestContractId"].as_str()?.to_owned() }),
            _ => None,
        }
    }
}

/// 📂️ How a package boundary admits directories besides its semantic directory kinds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectoryAdmission { ManifestDeclaredEntries { manifest_contract_id: String, entry_fields: Vec<String> }, FixedContractTrees }

impl DirectoryAdmission {
    /// 📥️ Reads one `directoryAdmissions` row.
    pub fn from_value(row: &Value) -> Option<Self> {
        match row["form"].as_str()? {
            "manifest-declared-entries" => Some(Self::ManifestDeclaredEntries { manifest_contract_id: row["manifestContractId"].as_str()?.to_owned(), entry_fields: row["entryFields"].as_array()?.iter().filter_map(|field| field.as_str().map(str::to_owned)).collect() }),
            "fixed-contract-trees" => Some(Self::FixedContractTrees),
            _ => None,
        }
    }
}

/// 📦️ Whether a package file inside a nested unit directory may hold implementation; the package root itself is never a nested unit.
pub fn package_implementation_admitted(admission: Option<&ImplementationAdmission>, relative_path: &str, kind_id: Option<&str>, directory_has_file: &dyn Fn(&str) -> bool, manifest_filename: &dyn Fn(&str) -> Option<String>) -> bool {
    let Some(admission) = admission else { return false };
    if !relative_path.contains('/') { return false; }
    match admission {
        ImplementationAdmission::NestedSourceUnit { unit_source_file_kind_id } => kind_id == Some(unit_source_file_kind_id.as_str()),
        ImplementationAdmission::NestedManifestUnit { unit_manifest_contract_id } => manifest_filename(unit_manifest_contract_id).is_some_and(|manifest| directory_has_file(&manifest)),
    }
}

/// 🗂️ Whether a directory below a package root may exist.
pub fn package_directory_admitted(admission: Option<&ImplementationAdmission>, directory_admissions: &[DirectoryAdmission], relative_path: &str, unit_below: bool, declared_entry_directories: &HashSet<String>, contract_tree_below: bool) -> bool {
    if admission.is_some() && unit_below { return true; }
    directory_admissions.iter().any(|row| match row { DirectoryAdmission::ManifestDeclaredEntries { .. } => declared_entry_directories.contains(relative_path), DirectoryAdmission::FixedContractTrees => contract_tree_below })
}

/// 🌲️ The fixed-contract patterns, relative to the package root, that describe a file below it.
pub fn package_contract_tree_patterns(patterns: &[String], package_prefix: &str) -> Vec<String> {
    let anchor = format!("/{package_prefix}/");
    patterns.iter().filter_map(|pattern| {
        let relative = pattern.find(&anchor).map_or("", |at| &pattern[at + anchor.len()..]);
        relative.contains('/').then(|| relative.to_owned())
    }).collect()
}

/// 🧭️ Every directory on the way to a file target of the given manifest fields; targets that leave the package root declare none.
pub fn declared_entry_directories(manifest: &Value, entry_fields: &[String]) -> HashSet<String> {
    fn visit(value: &Value, directories: &mut HashSet<String>) {
        match value {
            Value::String(text) => {
                if !text.starts_with("./") || text.split('/').any(|part| part == "..") { return; }
                let parts: Vec<&str> = text.split('/').collect();
                let mut kept: Vec<&str> = Vec::new();
                for part in &parts[..parts.len() - 1] {
                    if part.is_empty() || *part == "." { continue; }
                    kept.push(part);
                    directories.insert(kept.join("/"));
                }
            }
            Value::Array(rows) => rows.iter().for_each(|row| visit(row, directories)),
            Value::Object(rows) => rows.values().for_each(|row| visit(row, directories)),
            _ => {}
        }
    }
    let mut directories = HashSet::new();
    if manifest.is_object() { for field in entry_fields { visit(&manifest[field.as_str()], &mut directories); } }
    directories
}
