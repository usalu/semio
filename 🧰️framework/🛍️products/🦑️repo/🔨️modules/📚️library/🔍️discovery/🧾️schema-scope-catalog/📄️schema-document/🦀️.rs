//! 📄️ Reads one JSON Schema leaf of a schema module into its scope identity, exports and `$ref` occurrences, and reports the findings of the document itself.
//! @see ../../🧾️schema-scope-catalog/🟦️.ts (`readSchemaDocument`)

use crate::corpus::schema_test_corpus_definition;
use crate::json::{self, Json};
use crate::taxonomy::Taxonomy;
use crate::Diagnostic;
use semio_framework_repo_js_regex::Regex;
use std::path::Path;

/// 🔗️ One `$ref` occurrence, classified against the catalog addressing rules.
#[derive(Debug, Clone)]
pub struct Reference {
    pub pointer: String,
    pub reference: String,
    pub target_export_id: Option<String>,
    pub local: bool,
}

/// 📄️ One JSON Schema document inside a schema module.
#[derive(Debug, Clone)]
pub struct Document {
    pub path: String,
    pub scope_id: Option<String>,
    pub scope_path: Option<Vec<String>>,
    pub id: Option<String>,
    pub facet_filename: Option<String>,
    pub exports: Vec<String>,
    pub export_formats: Vec<(String, Vec<String>)>,
    pub references: Vec<Reference>,
}

/// 📐️ The compiled addressing rules of one taxonomy.
pub struct Rules<'a> {
    pub taxonomy: &'a Taxonomy,
    facet_filename: Regex,
    scope_id: Regex,
    export_id: Regex,
    format_keys: Vec<String>,
}

fn compile(source: &str) -> Result<Regex, String> { Regex::new(source, "u").map_err(|error| format!("[taxonomy] invalid pattern {}: {error}", json::quote(source))) }

/// 🎯️ Splits the `#` fragment of a `$ref` into the export it enters and whether it goes deeper.
fn fragment_export(fragment: &str, keyword: &str) -> (Option<String>, bool) {
    let prefix = format!("/{keyword}/");
    let Some(rest) = fragment.strip_prefix(&prefix) else { return (None, false) };
    let mut parts = rest.split('/');
    let export = parts.next().unwrap_or_default();
    if export.is_empty() { (None, false) } else { (Some(export.to_owned()), parts.next().is_some()) }
}

fn escape_pointer(key: &str) -> String { key.replace('~', "~0").replace('/', "~1") }

fn ref_occurrences(value: &Json, pointer: &str, out: &mut Vec<(String, String)>) {
    match value {
        Json::Array(items) => for (index, item) in items.iter().enumerate() { ref_occurrences(item, &format!("{pointer}/{index}"), out); },
        Json::Object(object) => for (key, child) in object.iter() {
            match (key, child) {
                ("$ref", Json::String(reference)) => out.push((format!("{pointer}/$ref"), reference.clone())),
                _ => ref_occurrences(child, &format!("{pointer}/{}", escape_pointer(key)), out),
            }
        },
        _ => {}
    }
}

fn empty_enum_pointers(value: &Json, pointer: &str, out: &mut Vec<String>) {
    match value {
        Json::Array(items) => for (index, item) in items.iter().enumerate() { empty_enum_pointers(item, &format!("{pointer}/{index}"), out); },
        Json::Object(object) => for (key, child) in object.iter() {
            let next = format!("{pointer}/{}", escape_pointer(key));
            if key == "enum" && child.as_array().is_some_and(<[Json]>::is_empty) { out.push(next); } else { empty_enum_pointers(child, &next, out); }
        },
        _ => {}
    }
}

fn pointer_resolves(root: &Json, pointer: &str) -> bool {
    if pointer.is_empty() { return true; }
    let Some(rest) = pointer.strip_prefix('/') else { return false };
    let mut current = root;
    for raw in rest.split('/') {
        let key = raw.replace("~1", "/").replace("~0", "~");
        match current {
            Json::Array(items) => {
                let canonical = key == "0" || (key.starts_with(|first: char| ('1'..='9').contains(&first)) && key.bytes().all(|byte| byte.is_ascii_digit()));
                match key.parse::<usize>().ok().filter(|_| canonical).and_then(|index| items.get(index)) { Some(next) => current = next, None => return false }
            }
            Json::Object(object) => match object.get(&key) { Some(next) => current = next, None => return false },
            _ => return false,
        }
    }
    true
}

fn read_failure(path: &Path, error: &std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::NotFound { format!("ENOENT: no such file or directory, open '{}'", path.display()) } else { error.to_string() }
}

fn byte_sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values.dedup();
    values
}

impl<'a> Rules<'a> {
    /// 🧱️ Compiles the taxonomy patterns once.
    pub fn new(taxonomy: &'a Taxonomy) -> Result<Self, String> {
        let resolution = &taxonomy.resolution;
        let mut format_keys: Vec<String> = taxonomy.formats.iter().map(|(id, _)| id.clone()).collect();
        format_keys.sort();
        Ok(Self { taxonomy, facet_filename: compile(&resolution.id_facet_filename_pattern)?, scope_id: compile(&resolution.scope_id_pattern)?, export_id: compile(&resolution.export_id_pattern)?, format_keys })
    }

    /// 🔩️ Splits one document `$id` into its scope path segments and facet filename, `None` when it is not addressable.
    pub fn document_id_parts(&self, document_id: &str) -> Option<(Vec<String>, String)> {
        let resolution = &self.taxonomy.resolution;
        let rest = document_id.strip_prefix(resolution.id_base.as_str())?;
        let mut segments: Vec<String> = rest.split('/').map(str::to_owned).collect();
        let facet = segments.pop()?;
        if facet.is_empty() || !self.facet_filename.is_match(&facet) || segments.is_empty() { return None; }
        self.scope_id.is_match(&segments.join(&resolution.scope_id_separator)).then_some((segments, facet))
    }

    /// 🆔️ The dotted scope id one document `$id` derives.
    pub fn scope_id_from_document_id(&self, document_id: &str) -> Option<String> { self.document_id_parts(document_id).map(|(segments, _)| segments.join(&self.taxonomy.resolution.scope_id_separator)) }

    /// 🔤️ Whether a string is a PascalCase export id.
    pub fn is_export_id(&self, text: &str) -> bool { self.export_id.is_match(text) }

    /// 📖️ Reads one schema document and appends its own findings.
    pub fn read_document(&self, root: &Path, path: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<Document> {
        let absolute = root.join(path);
        let parsed = match std::fs::read(&absolute) {
            Err(error) => { diagnostics.push(Diagnostic::new("schema-document-unparseable", path, read_failure(&absolute, &error))); return None; }
            Ok(bytes) => match json::parse(&String::from_utf8_lossy(&bytes)) {
                Ok(value) => value,
                Err(message) => { diagnostics.push(Diagnostic::new("schema-document-unparseable", path, message)); return None; }
            },
        };
        let Some(record) = parsed.as_record() else {
            diagnostics.push(Diagnostic::new("schema-document-not-object", path, "A schema module leaf must be a JSON Schema object."));
            return None;
        };
        let resolution = &self.taxonomy.resolution;
        let id = record.get("$id").and_then(Json::as_str).map(str::to_owned);
        let dialect = record.get("$schema").and_then(Json::as_str).map(str::to_owned);
        let parts = id.as_deref().filter(|text| !text.is_empty()).and_then(|text| self.document_id_parts(text));
        let scope_id = parts.as_ref().map(|(segments, _)| segments.join(&resolution.scope_id_separator));
        if let Some(text) = id.as_deref().filter(|text| !text.is_empty()) {
            if scope_id.is_none() { diagnostics.push(Diagnostic::new("schema-document-id-unaddressable", path, format!("$id {} does not resolve to a dotted scope id under {}.", json::quote(text), resolution.id_base))); }
        }
        if dialect.as_deref() != Some(self.taxonomy.json_dialect.as_str()) {
            let shown = dialect.as_deref().map_or_else(|| "null".to_owned(), json::quote);
            diagnostics.push(Diagnostic::new("schema-dialect-not-draft-07", path, format!("$schema must be {}, got {shown}.", self.taxonomy.json_dialect)));
        }
        if record.has("x-semio-mutationKinds") {
            diagnostics.push(Diagnostic::new("schema-mutation-aggregate-kinds-redundant", path, "x-semio-mutationKinds restates the oneOf $ref union and has no reader; the aggregate's $refs are the identity."));
        }
        let mut exports: Vec<String> = Vec::new();
        let mut export_formats: Vec<(String, Vec<String>)> = Vec::new();
        let mut restriction = |subject: &Json, export_id: &str, diagnostics: &mut Vec<Diagnostic>| {
            let Some(declared) = subject.field("x-semio-formats") else { return };
            let valid = declared.as_array().filter(|items| !items.is_empty() && items.iter().all(|entry| entry.as_str().is_some_and(|text| self.format_keys.iter().any(|key| key == text))));
            match valid {
                None => diagnostics.push(Diagnostic::new("schema-export-formats-annotation-invalid", path, format!("{export_id} declares x-semio-formats {}; restricted support is a non-empty subset of {}.", json::compact(declared), self.format_keys.join(", ")))),
                Some(items) => {
                    let formats = byte_sorted(items.iter().filter_map(|entry| entry.as_str().map(str::to_owned)).collect());
                    export_formats.retain(|(name, _)| name != export_id);
                    export_formats.push((export_id.to_owned(), formats));
                }
            }
        };
        let root_export = record.get(&resolution.root_export_keyword).and_then(Json::as_str).map(str::to_owned);
        let root_is_object = match record.get("type") {
            Some(Json::String(kind)) => kind == "object",
            Some(_) => false,
            None => record.get("properties").is_some_and(Json::is_object_like),
        };
        let root_is_corpus = schema_test_corpus_definition(root_export.as_deref().unwrap_or_default(), &parsed, &parsed);
        if root_is_corpus {
            diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{} defines a test corpus contract. Examples use actual domain contracts and cannot own separate schemas.", root_export.as_deref().unwrap_or("The document root"))));
        }
        if let (Some(name), true, false) = (root_export.as_deref().filter(|name| !name.is_empty()), root_is_object, root_is_corpus) {
            if self.is_export_id(name) {
                exports.push(name.to_owned());
                restriction(&parsed, name, diagnostics);
            } else {
                diagnostics.push(Diagnostic::new("schema-export-id-invalid", path, format!("Root {} {} is not a PascalCase export id.", resolution.root_export_keyword, json::quote(name))));
            }
        }
        if let Some(definitions) = record.get("definitions").and_then(Json::as_record) {
            for (key, value) in definitions.iter() {
                if schema_test_corpus_definition(key, value, &parsed) {
                    diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{key} defines a test corpus contract. Examples use actual domain contracts and cannot own separate schemas.")));
                }
            }
        }
        if let Some(rows) = record.get(&resolution.exports_keyword).and_then(Json::as_record) {
            for (key, value) in rows.iter() {
                if schema_test_corpus_definition(key, value, &parsed) {
                    diagnostics.push(Diagnostic::new("schema-fixture-defines-schema", path, format!("{key} defines a test corpus contract. Examples use actual domain contracts and cannot own separate schemas.")));
                } else if !self.is_export_id(key) {
                    diagnostics.push(Diagnostic::new("schema-export-id-invalid", path, format!("{} key {} is not a PascalCase export id.", resolution.exports_keyword, json::quote(key))));
                } else if !exports.iter().any(|existing| existing == key) {
                    exports.push(key.to_owned());
                    restriction(value, key, diagnostics);
                }
            }
        }
        let mut empty_enums = Vec::new();
        empty_enum_pointers(&parsed, "", &mut empty_enums);
        for pointer in empty_enums {
            diagnostics.push(Diagnostic::new("schema-enum-empty", path, format!("{pointer} declares enum: [], which no instance can satisfy. State the intent instead: propertyNames: false or maxProperties: 0 for \"no member is admitted\", or delete the keyword.")));
        }
        let mut occurrences = Vec::new();
        ref_occurrences(&parsed, "", &mut occurrences);
        let mut references = Vec::new();
        for (pointer, reference) in occurrences {
            if let Some(local) = reference.strip_prefix('#') {
                let (entered, deep) = fragment_export(local, &resolution.exports_keyword);
                if !pointer_resolves(&parsed, local) {
                    diagnostics.push(Diagnostic::new("schema-ref-unresolved", path, format!("{pointer} references {}, which this document does not declare.", json::quote(&reference))));
                }
                references.push(Reference { pointer, target_export_id: if deep { None } else { entered }, reference, local: true });
                continue;
            }
            if !reference.starts_with(resolution.id_base.as_str()) {
                diagnostics.push(Diagnostic::new("schema-ref-unresolved", path, format!("{pointer} uses {}; a cross-scope reference names the target $id under {}.", json::quote(&reference), resolution.id_base)));
                continue;
            }
            let mut pieces = reference.split('#');
            let base = pieces.next().unwrap_or_default().to_owned();
            let fragment = pieces.next().unwrap_or_default().to_owned();
            let target_scope = self.scope_id_from_document_id(&base);
            let (export_id, _) = fragment_export(&fragment, &resolution.exports_keyword);
            if target_scope.is_none() || (!fragment.is_empty() && export_id.is_none()) {
                diagnostics.push(Diagnostic::new("schema-ref-unresolved", path, format!("{pointer} uses {}; a cross-scope reference is <target $id>#/{}/<ExportId>[/<pointer inside the export>].", json::quote(&reference), resolution.exports_keyword)));
                continue;
            }
            references.push(Reference { pointer, reference, target_export_id: export_id, local: false });
        }
        Some(Document {
            path: path.to_owned(),
            scope_id,
            scope_path: parts.as_ref().map(|(segments, _)| segments.clone()),
            id,
            facet_filename: parts.as_ref().map(|(_, facet)| facet.strip_suffix(".json").unwrap_or(facet).to_owned()),
            exports,
            export_formats,
            references,
        })
    }
}
