//! 🦀️ The Rust registry dump `schema verify` joins to the catalog: its production-schema validation, the `(scope, export, format)` cross-check and
//! the external producer behind a cancellable interface.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts (`schemaRustEntryDiagnostics`) and ../../📤️schema-registry/🟦️.ts (`loadProductionSchemaEntriesV1`)

use crate::inventory::Catalog;
use crate::json::{self, Json};
use crate::taxonomy::Taxonomy;
use crate::Diagnostic;
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use std::collections::HashSet;
use std::path::Path;

/// 🦀️ One `(scope, export, format)` triple the Rust registry resolves to a non-empty leaf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub scope: String,
    pub export: String,
    pub format: String,
}

/// ✅️ The dump `schema verify` consumes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dump {
    pub contract_id: String,
    pub generator: String,
    pub entries: Vec<Entry>,
}

/// 🏭️ Produces the registry dump text behind a tool-independent interface; `stopped` is polled so a cancellation kills the producer.
pub trait Producer {
    fn produce(&self, root: &Path, stopped: &dyn Fn() -> bool) -> Result<String, String>;
}

/// 🧬️ The production schema of the dump: the module schema's `SchemaExportEntries` definition as the root `$ref`.
pub fn production_schema(module_schema: &Json) -> Result<String, String> {
    let definitions = module_schema.field("$defs").ok_or_else(|| "[schema] the production schema declares no $defs.".to_owned())?;
    Ok(json::compact(&Json::object([("$ref", Json::text("#/$defs/SchemaExportEntries")), ("$defs", definitions.clone())])))
}

/// 📥️ Receives a producer result through the canonical production schema; the dump is refused when it violates it.
pub fn load_production_entries(text: &str, module_schema: &Json) -> Result<Dump, String> {
    let value = json::parse(text)?;
    let validator = OwnedJsonSchemaValidator::compile(&production_schema(module_schema)?).map_err(|error| format!("{error}"))?;
    validator.validate_json(text).map_err(|error| format!("Native schema registry output violates its production Schema: {error}"))?;
    let text_of = |holder: &Json, key: &str| holder.field(key).and_then(Json::as_str).map(str::to_owned).ok_or_else(|| format!("Native schema registry output violates its production Schema: {key} is required."));
    let entries = value.field("entries").and_then(Json::as_array).ok_or_else(|| "Native schema registry output violates its production Schema: entries is required.".to_owned())?;
    Ok(Dump {
        contract_id: text_of(&value, "contractId")?,
        generator: text_of(&value, "generator")?,
        entries: entries.iter().map(|entry| Ok(Entry { scope: text_of(entry, "scope")?, export: text_of(entry, "export")?, format: text_of(entry, "format")? })).collect::<Result<_, String>>()?,
    })
}

/// ✖️ Cross-checks the generated catalog against the Rust registry dump on the `(scope, export, format)` key.
pub fn rust_entry_diagnostics(catalog: &Catalog, dump: &Dump, taxonomy: &Taxonomy, complete: bool) -> Vec<Diagnostic> {
    let resolution = &taxonomy.resolution;
    let path = resolution.catalog_path.as_str();
    if dump.contract_id != resolution.rust_entries_contract_id {
        return vec![Diagnostic::new("rust-entries-contract-unknown", path, format!("The dump declares contractId {}; {} is the declared shape.", json::quote(&dump.contract_id), resolution.rust_entries_contract_id))];
    }
    let ascii = |format_key: &str| resolution.format_ids.iter().find(|(key, _)| key == format_key).map(|(_, id)| id.as_str());
    let mut known: Vec<&str> = resolution.format_ids.iter().map(|(_, id)| id.as_str()).collect();
    known.sort_unstable();
    known.dedup();
    let declared: HashSet<&str> = dump.entries.iter().map(|entry| entry.scope.as_str()).collect();
    let mut catalog_triples: HashSet<String> = HashSet::new();
    for (scope_id, scope) in &catalog.scopes {
        if !declared.contains(scope_id.as_str()) { continue; }
        for (export_id, _) in &scope.exports { for (format_key, _) in &scope.formats { if let Some(id) = ascii(format_key) { catalog_triples.insert(format!("{scope_id}\0{export_id}\0{id}")); } } }
    }
    let mut rust_triples: HashSet<String> = HashSet::new();
    let mut diagnostics = Vec::new();
    for entry in &dump.entries {
        rust_triples.insert(format!("{}\0{}\0{}", entry.scope, entry.export, entry.format));
        let row = catalog.scope(&entry.scope);
        if !known.contains(&entry.format.as_str()) {
            diagnostics.push(Diagnostic::new("rust-entry-format-unknown", path, format!("{}/{} registers format {}; the declared ids are {}.", entry.scope, entry.export, json::quote(&entry.format), known.join(", "))));
        } else if row.is_none() {
            diagnostics.push(Diagnostic::new("rust-scope-unknown", path, format!("The registry declares scope {}, which the catalog does not contain.", entry.scope)));
        } else if let Some(row) = row.filter(|row| !row.exports.iter().any(|(id, _)| *id == entry.export)) {
            diagnostics.push(Diagnostic::new("rust-export-unknown", path, format!("The registry declares {}/{}, which {} does not export.", entry.scope, entry.export, row.path)));
        } else if !catalog_triples.contains(&format!("{}\0{}\0{}", entry.scope, entry.export, entry.format)) {
            diagnostics.push(Diagnostic::new("rust-entry-format-absent", path, format!("The registry resolves {}/{} in {}; {} declares no leaf for that format.", entry.scope, entry.export, entry.format, row.map_or("", |row| row.path.as_str()))));
        }
    }
    let mut missing: Vec<&String> = catalog_triples.iter().filter(|key| !rust_triples.contains(*key)).collect();
    missing.sort();
    for key in missing {
        let mut parts = key.split('\0');
        let (scope_id, export_id, format) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
        diagnostics.push(Diagnostic::new("rust-entry-missing", path, format!("The catalog declares {scope_id}/{export_id} in {format}; the registry of that scope does not register it.")));
    }
    if complete {
        for (scope_id, scope) in &catalog.scopes {
            if !declared.contains(scope_id.as_str()) {
                diagnostics.push(Diagnostic::new("rust-scope-unregistered", path, format!("{} declares scope {scope_id}; no register_scope_schema_exports call publishes it.", scope.path)));
            }
        }
    }
    diagnostics.sort_by(|left, right| left.code.cmp(&right.code).then_with(|| left.detail.cmp(&right.detail)));
    diagnostics
}
