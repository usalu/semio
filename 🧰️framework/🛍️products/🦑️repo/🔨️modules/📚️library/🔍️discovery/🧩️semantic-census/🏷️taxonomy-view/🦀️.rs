//! 🏷️ Order-preserving read of the workspace taxonomy for the census: file kinds, collections, contracts and exclusions. Iteration order of
//! the document is part of the census contract (candidate order of import resolution), so the document is parsed with its key order.
//! @see ../🟦️.ts

use crate::paths::{basename, compare};
use semio_framework_io_ordered_json::Json;
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// 🧬️ One declared semantic collection suffix and what it admits.
pub struct Collection { pub suffix: Vec<String>, pub kind: String, pub direction: Option<String> }

/// 🏷️ The taxonomy facts the census reads, resolved once.
pub struct Model {
    pub document: Json,
    pub extensions: Vec<String>,
    pub component_filenames: Vec<String>,
    pub component_kinds: Vec<(String, String)>,
    pub collections: Vec<Collection>,
    pub exclusions: HashSet<String>,
    pub filename_kinds: HashMap<String, Vec<String>>,
    pub areas: Vec<String>,
    pub packages_dir: String,
    pub extension_key: String,
    pub consumer_minimum: usize,
    pub banned_stems: Vec<String>,
    pub owner_levels: Vec<String>,
    pub manifest_overrides: HashMap<String, String>,
    pub manifest_filename: String,
    pub configurable_filenames: Vec<String>,
    pub node_manifest: Option<String>,
    pub go_manifest: Option<String>,
    pub python_manifest: Option<String>,
    pub ts_config: Option<String>,
    pub ts_entry: Option<String>,
}

fn text(value: Option<&Json>) -> String { value.and_then(Json::as_str).unwrap_or_default().to_owned() }

fn texts(value: Option<&Json>) -> Vec<String> { value.map(|list| list.as_array().iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default() }

/// 🧭️ The last segment of a fixed contract's path pattern.
fn last_segment(pattern: &str) -> String { pattern[pattern.rfind('/').map_or(0, |index| index + 1)..].to_owned() }

impl Model {
    /// 📖️ Reads the document named by the root project's `metadata.semio.taxonomy`.
    pub fn load(root: &Path) -> Result<Self, String> {
        let manifest = std::fs::read_to_string(root.join("📋️project.json")).map_err(|error| format!("Workspace taxonomy project manifest is unreadable: {error}"))?;
        let manifest = Json::parse(&manifest).ok_or("Workspace taxonomy project manifest is not valid JSON.")?;
        let locator = manifest.get("metadata").and_then(|value| value.get("semio")).and_then(|value| value.get("taxonomy")).and_then(Json::as_str)
            .ok_or("Workspace taxonomy locator metadata.semio.taxonomy must be a string.")?;
        let document = std::fs::read_to_string(root.join(locator)).map_err(|error| format!("Workspace taxonomy taxonomy file is unreadable: {error}"))?;
        Ok(Self::from_document(Json::parse(&document).ok_or("Workspace taxonomy document is not valid JSON.")?))
    }

    /// 🧱️ Resolves the census facts from a parsed taxonomy document.
    pub fn from_document(document: Json) -> Self {
        let get = |key: &str| document.get(key);
        let kinds: Vec<(String, Json)> = get("fileKinds").map(|kinds| kinds.entries().to_vec()).unwrap_or_default();
        let filenames = |kind: &str| -> Vec<String> {
            kinds.iter().find(|(id, _)| id == kind).map(|(_, value)| texts(value.get("extensionChains")).iter().map(|chain| format!("{}{chain}", text(value.get("emoji")))).collect()).unwrap_or_default()
        };
        let mut extensions: Vec<String> = Vec::new();
        for (_, kind) in kinds.iter().filter(|(_, kind)| kind.get("role").and_then(Json::as_str) == Some("source")) {
            for chain in texts(kind.get("extensionChains")) { push_unique(&mut extensions, crate::paths::extname(&format!("source{chain}"))); }
        }
        for fixed in [".c", ".cc", ".cpp", ".h", ".hpp", ".csproj"] { push_unique(&mut extensions, fixed.to_owned()); }
        let component_kinds: Vec<(String, String)> = get("componentFileKinds").map(|rows| rows.entries().iter().map(|(lang, kind)| (lang.clone(), text(Some(kind)))).collect()).unwrap_or_default();
        let mut component_filenames: Vec<String> = Vec::new();
        for (_, kind) in &component_kinds { for name in filenames(kind) { push_unique(&mut component_filenames, name); } }
        let mut filename_kinds: HashMap<String, Vec<String>> = HashMap::new();
        for (id, _) in &kinds { for name in filenames(id) { filename_kinds.entry(name).or_default().push(id.clone()); } }
        let mut collections: Vec<(String, Json)> = get("semanticCollections").map(|rows| rows.entries().to_vec()).unwrap_or_default();
        collections.sort_by(|(left, _), (right, _)| right.split('/').count().cmp(&left.split('/').count()).then_with(|| compare(left, right)));
        let collections = collections.into_iter().map(|(key, spec)| Collection { suffix: key.split('/').map(str::to_owned).collect(), kind: text(spec.get("kind")), direction: spec.get("direction").and_then(Json::as_str).map(str::to_owned) }).collect();
        let exclusions = get("pathExclusions").map(|rows| rows.entries().iter().map(|(_, row)| text(row.get("path")).trim_start_matches("./").trim_end_matches('/').to_owned()).collect()).unwrap_or_default();
        let contract = |id: Option<&str>| -> Option<String> {
            let id = id?;
            document.get("fixedFilenameContracts").and_then(|rows| rows.get(id)).map(|row| last_segment(&text(row.get("pathPattern"))))
                .or_else(|| document.get("configurableEntryContracts").and_then(|rows| rows.get(id)).and_then(|row| row.get("filename")).and_then(Json::as_str).map(str::to_owned))
        };
        let ecosystem = |name: &str| document.get("ecosystems").and_then(|rows| rows.get(name));
        let typescript = ecosystem("🟦️typescript");
        let first_entry = |ecosystem: Option<&Json>| ecosystem.and_then(|row| texts(row.get("entryContractIds")).iter().find_map(|id| contract(Some(id))));
        Self {
            extensions, component_filenames, component_kinds, collections, exclusions, filename_kinds,
            areas: get("areas").map(|rows| rows.entries().iter().map(|(path, _)| path.clone()).collect()).unwrap_or_default(),
            packages_dir: text(get("packagesDirName")),
            extension_key: text(get("semanticExtensionKey")),
            consumer_minimum: get("semanticConsumerMinimum").and_then(Json::as_f64).unwrap_or(0.0) as usize,
            banned_stems: texts(get("bannedNameStems")),
            owner_levels: texts(get("semanticAllowedOwnerLevels")),
            manifest_overrides: get("semanticManifestFilenameOverrides").map(|rows| rows.entries().iter().map(|(owner, name)| (owner.clone(), text(Some(name)))).collect()).unwrap_or_default(),
            manifest_filename: filenames(&text(get("semanticManifestFileKindId"))).into_iter().next().unwrap_or_default(),
            configurable_filenames: get("configurableEntryContracts").map(|rows| rows.entries().iter().map(|(_, row)| text(row.get("filename"))).collect()).unwrap_or_default(),
            node_manifest: contract(typescript.and_then(|row| row.get("manifestContractId")).and_then(Json::as_str)),
            go_manifest: contract(ecosystem("🐹️go").and_then(|row| row.get("moduleRootContractId")).and_then(Json::as_str)),
            python_manifest: contract(ecosystem("🐍️python").and_then(|row| row.get("manifestContractId")).and_then(Json::as_str)),
            ts_config: document.get("fixedFilenameContracts").and_then(|rows| rows.get("typescript-config")).map(|row| last_segment(&text(row.get("pathPattern")))),
            ts_entry: first_entry(typescript),
            document,
        }
    }

    /// 🚫️ Tests a repository-relative path against the opaque prefixes without touching it.
    pub fn excluded(&self, relative: &str) -> bool {
        if relative == ".." || relative.starts_with("..") { return false; }
        let mut end = relative.find('/');
        loop {
            if self.exclusions.contains(end.map_or(relative, |index| &relative[..index])) { return true; }
            match end { None => return false, Some(index) => end = relative[index + 1..].find('/').map(|next| index + 1 + next) }
        }
    }

    /// 🧭️ The most specific declared collection that ends the given absolute path.
    pub fn collection(&self, path: &str) -> Option<&Collection> {
        let segments: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
        self.collections.iter().find(|spec| spec.suffix.len() <= segments.len() && spec.suffix.iter().enumerate().all(|(index, part)| segments[segments.len() - spec.suffix.len() + index] == part))
    }

    /// 📇️ The manifest filename of one collection owner.
    pub fn manifest_for(&self, collection_path: &str) -> String {
        let owner = collection_path.replace('\\', "/");
        self.manifest_overrides.get(owner.trim_end_matches('/')).cloned().unwrap_or_else(|| self.manifest_filename.clone())
    }

    /// 🧭️ Resolves an exact canonical filename to its single file kind.
    pub fn file_kind_for(&self, filename: &str) -> Option<&str> {
        self.filename_kinds.get(filename).filter(|matches| matches.len() == 1).map(|matches| matches[0].as_str())
    }

    /// 🌐️ The package-export condition names: import, default, types and the registered runtimes.
    pub fn export_conditions() -> [&'static str; 5] { ["import", "default", "types", "bun", "node"] }

    /// 🗂️ The component language whose file kind owns the filename.
    pub fn language_of(&self, filename: &str) -> Option<&str> {
        let kind = self.file_kind_for(&basename(filename))?;
        self.component_kinds.iter().find(|(_, candidate)| candidate == kind).map(|(lang, _)| lang.as_str())
    }

    /// 📏️ Sorts clean areas shallow-first.
    pub fn area_order(&self) -> Vec<String> {
        let mut areas = self.areas.clone();
        areas.sort_by(|left, right| left.split('/').count().cmp(&right.split('/').count()).then_with(|| compare(left, right)));
        areas
    }
}

fn push_unique(list: &mut Vec<String>, value: String) { if !list.contains(&value) { list.push(value); } }
