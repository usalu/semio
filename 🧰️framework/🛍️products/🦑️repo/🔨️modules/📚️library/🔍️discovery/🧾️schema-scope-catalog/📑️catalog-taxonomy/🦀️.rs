//! 📑️ The slice of the taxonomy document the schema scope catalog reads, in document order (levels, formats and facet kinds are ordered
//! vocabularies). Unlike the TypeScript loader it does not audit the whole document; a missing or malformed field is reported by name.
//! @see ../../🔐️taxonomy-authority/🟦️.ts

use crate::json::{self, Json, Object};
use std::collections::HashMap;
use std::path::Path;

/// 🧭️ Fallback taxonomy location when the root manifest names none.
pub const DEFAULT_TAXONOMY_PATH: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json";

/// 🎚️ One declared owner level: its id and path patterns.
#[derive(Debug, Clone)]
pub struct OwnerLevel {
    pub id: String,
    pub path_patterns: Vec<String>,
}

/// 🧬️ `schemaScopeOwnerLevels`.
#[derive(Debug, Clone)]
pub struct OwnerLevels {
    pub facet_dir_name: String,
    pub module_member_dir_name: String,
    pub fixture_owner_path_patterns: Vec<String>,
    pub excluded_owner_path_patterns: Vec<String>,
    pub levels: Vec<OwnerLevel>,
    pub mutations_facet_dir_name: String,
    pub inert_schema_data_keyword: String,
}

/// 📇️ `schemaExportResolution`.
#[derive(Debug, Clone)]
pub struct Resolution {
    pub catalog_contract_id: String,
    pub catalog_document_path: String,
    pub catalog_path: String,
    pub export_id_pattern: String,
    pub exports_keyword: String,
    pub forbidden_placement_patterns: Vec<String>,
    pub format_ids: Vec<(String, String)>,
    pub generator: String,
    pub id_base: String,
    pub id_facet_filename_pattern: String,
    pub mutation_aggregate_facet_filename: String,
    pub mutation_leaf_facet_filename: String,
    pub mutation_scope_segment: String,
    pub placement_exceptions: Vec<String>,
    pub root_export_keyword: String,
    pub rust_entries_contract_id: String,
    pub scope_id_pattern: String,
    pub scope_id_separator: String,
}

/// 💠️ One declared schema facet kind.
#[derive(Debug, Clone)]
pub struct FacetKind {
    pub id: String,
    pub normative_format: String,
    pub facet_path_identities: Vec<String>,
}

/// 📄️ One file kind: its emoji and extension chains.
#[derive(Debug, Clone)]
pub struct FileKind {
    pub emoji: String,
    pub extension_chains: Vec<String>,
}

/// 📚️ The loaded taxonomy slice.
#[derive(Debug, Clone)]
pub struct Taxonomy {
    pub schema_version: f64,
    pub json_dialect: String,
    pub opaque_paths: Vec<String>,
    pub owner_levels: OwnerLevels,
    pub resolution: Resolution,
    pub formats: Vec<(String, String)>,
    pub facet_kinds: Vec<FacetKind>,
    pub default_facet_kind: String,
    pub child_dirs: Vec<String>,
    pub mutation_descriptor_file_kind_id: String,
    pub file_kinds: HashMap<String, FileKind>,
    pub test_domain_path: Option<String>,
}

type Loaded<T> = Result<T, String>;

fn missing(path: &str) -> String { format!("[taxonomy] field {path} is missing or malformed.") }

fn record<'a>(parent: &'a Object, key: &str, path: &str) -> Loaded<&'a Object> { parent.get(key).and_then(Json::as_record).ok_or_else(|| missing(&format!("{path}{key}"))) }

fn text(parent: &Object, key: &str, path: &str) -> Loaded<String> { parent.get(key).and_then(Json::as_str).map(str::to_owned).ok_or_else(|| missing(&format!("{path}{key}"))) }

fn texts(parent: &Object, key: &str, path: &str) -> Loaded<Vec<String>> {
    let items = parent.get(key).and_then(Json::as_array).ok_or_else(|| missing(&format!("{path}{key}")))?;
    items.iter().map(|item| item.as_str().map(str::to_owned).ok_or_else(|| missing(&format!("{path}{key}")))).collect()
}

fn normalize_exclusion(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    let trimmed = slashed.strip_prefix("./").unwrap_or(&slashed).trim_end_matches('/');
    nfc(trimmed)
}

fn nfc(text: &str) -> String { semio_framework_repo_discovery::emoji_identity::nfc(text) }

impl Taxonomy {
    /// 📥️ Reads the taxonomy the root manifest locates.
    pub fn load(root: &Path) -> Loaded<Self> {
        let manifest = std::fs::read_to_string(root.join("📋️project.json")).ok().and_then(|text| json::parse(&text).ok());
        let located = manifest.as_ref().and_then(|value| value.field("metadata")).and_then(|value| value.field("semio")).and_then(|value| value.field("taxonomy")).and_then(Json::as_str);
        let relative = located.unwrap_or(DEFAULT_TAXONOMY_PATH);
        let document = std::fs::read_to_string(root.join(relative)).map_err(|error| format!("[taxonomy] cannot read {relative}: {error}"))?;
        Self::from_text(&document).map_err(|error| format!("{error} ({relative})"))
    }

    /// 🧱️ Builds the slice from taxonomy JSON text.
    pub fn from_text(document: &str) -> Loaded<Self> {
        let parsed = json::parse(document).map_err(|error| format!("[taxonomy] invalid JSON: {error}"))?;
        Self::from_json(&parsed)
    }

    /// 🧩️ Builds the slice from a parsed taxonomy.
    pub fn from_json(document: &Json) -> Loaded<Self> {
        let root = document.as_record().ok_or_else(|| missing("(document)"))?;
        let levels_root = record(root, "schemaScopeOwnerLevels", "")?;
        let levels = record(levels_root, "levels", "schemaScopeOwnerLevels.")?
            .iter()
            .map(|(id, level)| Ok(OwnerLevel { id: id.to_owned(), path_patterns: texts(level.as_record().ok_or_else(|| missing(&format!("schemaScopeOwnerLevels.levels.{id}")))?, "pathPatterns", &format!("schemaScopeOwnerLevels.levels.{id}."))? }))
            .collect::<Loaded<Vec<_>>>()?;
        let owner_levels = OwnerLevels {
            facet_dir_name: text(levels_root, "facetDirName", "schemaScopeOwnerLevels.")?,
            module_member_dir_name: text(levels_root, "moduleMemberDirName", "schemaScopeOwnerLevels.")?,
            fixture_owner_path_patterns: texts(levels_root, "fixtureOwnerPathPatterns", "schemaScopeOwnerLevels.")?,
            excluded_owner_path_patterns: texts(levels_root, "excludedOwnerPathPatterns", "schemaScopeOwnerLevels.")?,
            levels,
            mutations_facet_dir_name: text(levels_root, "mutationsFacetDirName", "schemaScopeOwnerLevels.")?,
            inert_schema_data_keyword: text(levels_root, "inertSchemaDataKeyword", "schemaScopeOwnerLevels.")?,
        };
        let resolution_root = record(root, "schemaExportResolution", "")?;
        let p = "schemaExportResolution.";
        let resolution = Resolution {
            catalog_contract_id: text(resolution_root, "catalogContractId", p)?,
            catalog_document_path: text(resolution_root, "catalogDocumentPath", p)?,
            catalog_path: text(resolution_root, "catalogPath", p)?,
            export_id_pattern: text(resolution_root, "exportIdPattern", p)?,
            exports_keyword: text(resolution_root, "exportsKeyword", p)?,
            forbidden_placement_patterns: texts(resolution_root, "forbiddenPlacementPatterns", p)?,
            format_ids: record(resolution_root, "formatIds", p)?.iter().filter_map(|(key, value)| value.as_str().map(|id| (key.to_owned(), id.to_owned()))).collect(),
            generator: text(resolution_root, "generator", p)?,
            id_base: text(resolution_root, "idBase", p)?,
            id_facet_filename_pattern: text(resolution_root, "idFacetFilenamePattern", p)?,
            mutation_aggregate_facet_filename: text(resolution_root, "mutationAggregateFacetFilename", p)?,
            mutation_leaf_facet_filename: text(resolution_root, "mutationLeafFacetFilename", p)?,
            mutation_scope_segment: text(resolution_root, "mutationScopeSegment", p)?,
            placement_exceptions: record(resolution_root, "placementExceptions", p)?.keys().map(str::to_owned).collect(),
            root_export_keyword: text(resolution_root, "rootExportKeyword", p)?,
            rust_entries_contract_id: text(resolution_root, "rustEntriesContractId", p)?,
            scope_id_pattern: text(resolution_root, "scopeIdPattern", p)?,
            scope_id_separator: text(resolution_root, "scopeIdSeparator", p)?,
        };
        let formats = record(root, "schemaFormats", "")?
            .iter()
            .map(|(id, format)| Ok((id.to_owned(), text(format.as_record().ok_or_else(|| missing(&format!("schemaFormats.{id}")))?, "fileKindId", &format!("schemaFormats.{id}."))?)))
            .collect::<Loaded<Vec<_>>>()?;
        let facet_kinds = record(root, "schemaFacetKinds", "")?
            .iter()
            .map(|(id, kind)| {
                let kind = kind.as_record().ok_or_else(|| missing(&format!("schemaFacetKinds.{id}")))?;
                let at = format!("schemaFacetKinds.{id}.");
                Ok(FacetKind { id: id.to_owned(), normative_format: text(kind, "normativeFormat", &at)?, facet_path_identities: texts(kind, "facetPathIdentities", &at)? })
            })
            .collect::<Loaded<Vec<_>>>()?;
        let file_kinds = record(root, "fileKinds", "")?
            .iter()
            .filter_map(|(id, kind)| {
                let kind = kind.as_record()?;
                let chains = kind.get("extensionChains")?.as_array()?.iter().filter_map(|chain| chain.as_str().map(str::to_owned)).collect();
                Some((id.to_owned(), FileKind { emoji: kind.get("emoji").and_then(Json::as_str).unwrap_or_default().to_owned(), extension_chains: chains }))
            })
            .collect();
        let opaque_paths = record(root, "pathExclusions", "")?.values().filter_map(|row| row.field("path").and_then(Json::as_str)).map(normalize_exclusion).collect();
        Ok(Self {
            schema_version: root.get("schemaVersion").and_then(Json::as_number).ok_or_else(|| missing("schemaVersion"))?,
            json_dialect: text(root, "schemaJsonDialect", "")?,
            opaque_paths,
            owner_levels,
            resolution,
            formats,
            facet_kinds,
            default_facet_kind: text(root, "schemaDefaultFacetKind", "")?,
            child_dirs: texts(root, "schemaChildDirs", "")?,
            mutation_descriptor_file_kind_id: text(root, "mutationDescriptorFileKindId", "")?,
            file_kinds,
            test_domain_path: root.get("testDomainPath").and_then(Json::as_str).map(str::to_owned),
        })
    }

    /// 🍃️ The schema-ordered primary physical leaf of one file kind.
    pub fn canonical_primary_filename(&self, kind_id: &str) -> Loaded<String> {
        self.file_kinds
            .get(kind_id)
            .and_then(|kind| kind.extension_chains.first().map(|chain| format!("{}{chain}", kind.emoji)))
            .ok_or_else(|| format!("File kind {} must declare a primary extension chain.", json::quote(kind_id)))
    }

    /// 💠️ The facet kind row of an id.
    pub fn facet_kind(&self, id: &str) -> Option<&FacetKind> { self.facet_kinds.iter().find(|kind| kind.id == id) }

    /// 🧭️ The file kind id of a declared format.
    pub fn format_file_kind(&self, format_id: &str) -> Option<&str> { self.formats.iter().find(|(id, _)| id == format_id).map(|(_, kind)| kind.as_str()) }

    /// ⚖️ Resolves the declared facet kind of one module path (`resolveSchemaFacetKind`): a kind claims a module by listing its identity, everything else is the default.
    pub fn resolve_facet_kind(&self, facet_rel: &str) -> String {
        let slashed = facet_rel.replace('\\', "/");
        let trimmed = slashed.strip_prefix("./").unwrap_or(&slashed).trim_end_matches('/');
        let normalized = nfc(trimmed);
        self.facet_kinds.iter().find(|kind| kind.facet_path_identities.contains(&normalized)).map_or_else(|| self.default_facet_kind.clone(), |kind| kind.id.clone())
    }

    /// 📜️ The primary JSON leaf name of a facet kind's normative format.
    pub fn normative_leaf(&self, facet_kind_id: &str) -> Loaded<String> {
        let kind = self.facet_kind(facet_kind_id).ok_or_else(|| missing(&format!("schemaFacetKinds.{facet_kind_id}")))?;
        let file_kind = self.format_file_kind(&kind.normative_format).ok_or_else(|| missing(&format!("schemaFormats.{}", kind.normative_format)))?;
        self.canonical_primary_filename(file_kind)
    }

    /// 🎯️ The default facet kind's normative format id.
    pub fn default_normative_format(&self) -> Loaded<String> { self.facet_kind(&self.default_facet_kind).map(|kind| kind.normative_format.clone()).ok_or_else(|| missing("schemaFacetKinds")) }
}
