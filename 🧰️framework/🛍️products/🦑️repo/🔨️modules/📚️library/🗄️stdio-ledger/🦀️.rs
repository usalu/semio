//! 📒️ Stdio artifact ledger: definition catalog, support ledger and structural assertions, ported from the retired TypeScript ledger; its vectors live in `🎛️commands/🗄️stdio/🧫️fixtures`.
//! Every failure is a `[stdio] ...` message; objects keep the key order of their definition files.
//! @see 🧪️tests/🦀️.rs

use semio_framework_io_ordered_json::Json;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

const ROOT: &str = "✏️s/🔌️plugins/🗄️stdio";
const ARTIFACTS: &str = "🗿️artifacts";
const CATALOG: &str = "📇️registry/🔣️.json";
const DEFINITION: &str = "📜️artifact-definition.json";
/// 🧭️ Optional representation fields a definition may add: content sniffing, owning artifact and owning package.
const OPTIONAL_REPRESENTATION_FIELDS: [&str; 3] = ["sniff", "owner", "package"];

const NAMESPACES: [&str; 10] = ["schema", "schema-export", "codec", "codec-extension", "extension", "mime", "dialect", "validated-dialect", "composition-route", "grammar"];
const CATEGORIES: [&str; 7] = ["schema", "inference", "codec", "representation", "grammar", "composer", "subset-validator"];
const STATUSES: [&str; 3] = ["unimplemented", "implemented", "verified"];
const SUPPORT: [&str; 3] = ["unimplemented", "opaque", "implemented"];
const FACTORY: [&str; 6] = ["factory_id", "artifact_kind", "artifact_schema", "extension", "pack_schema_hash", "runtime_capability_id"];

type Checked<T = ()> = Result<T, String>;

fn fail<T>(text: String) -> Checked<T> { Err(format!("[stdio] {text}")) }

fn record<'a>(value: &'a Json, label: &str) -> Checked<&'a [(String, Json)]> {
    match value { Json::Obj(rows) => Ok(rows), _ => fail(format!("{label} must be an object.")) }
}

fn exact<'a>(value: &'a Json, label: &str, fields: &[&str]) -> Checked<&'a Json> {
    let rows = record(value, label)?;
    let missing: Vec<&str> = fields.iter().copied().filter(|field| !rows.iter().any(|row| row.0 == *field)).collect();
    let unknown: Vec<&str> = rows.iter().map(|row| row.0.as_str()).filter(|name| !fields.contains(name)).collect();
    if missing.is_empty() && unknown.is_empty() { return Ok(value); }
    let left = if missing.is_empty() { String::new() } else { format!("missing fields {}", missing.join(", ")) };
    let middle = if !missing.is_empty() && !unknown.is_empty() { "; " } else { "" };
    let right = if unknown.is_empty() { String::new() } else { format!("unknown fields {}", unknown.join(", ")) };
    fail(format!("{label} has {left}{middle}{right}."))
}

fn field<'a>(value: &'a Json, name: &str) -> &'a Json { value.get(name).unwrap_or(&Json::Null) }

fn string<'a>(value: &'a Json, label: &str) -> Checked<&'a str> {
    match value { Json::Str(text) if !text.is_empty() => Ok(text), _ => fail(format!("{label} must be a non-empty string.")) }
}

fn strings<'a>(value: &'a Json, label: &str) -> Checked<Vec<&'a str>> {
    match value {
        Json::Arr(items) if items.iter().all(|item| matches!(item, Json::Str(text) if !text.is_empty())) => Ok(items.iter().filter_map(Json::as_str).collect()),
        _ => fail(format!("{label} must be a string array.")),
    }
}

fn nullable(value: &Json, label: &str) -> Checked<Option<String>> {
    match value { Json::Null => Ok(None), Json::Str(text) => Ok(Some(text.clone())), _ => fail(format!("{label} must be a string or null.")) }
}

fn array<'a>(value: &'a Json, label: &str) -> Checked<&'a [Json]> {
    match value { Json::Arr(items) => Ok(items), _ => fail(format!("{label} must be an array.")) }
}

fn boolean(value: &Json, label: &str) -> Checked {
    if matches!(value, Json::Bool(_)) { Ok(()) } else { fail(format!("{label} must be boolean.")) }
}

fn unique<S: AsRef<str>>(label: &str, values: &[S]) -> Checked {
    let mut seen = BTreeSet::new();
    let mut duplicates = BTreeSet::new();
    for value in values { if !seen.insert(value.as_ref()) { duplicates.insert(value.as_ref()); } }
    if duplicates.is_empty() { Ok(()) } else { fail(format!("duplicate {label}: {}", duplicates.into_iter().collect::<Vec<_>>().join(", "))) }
}

fn slug(text: &str, dots: bool) -> bool {
    let word = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-'));
    if dots { text.split('.').all(word) } else { word(text) }
}

fn identity(id: &str, suffix: &str) -> Checked {
    if !id.strip_prefix("s.stdio.").is_some_and(|rest| slug(rest, true)) { return fail(format!("non-canonical definition identity {}.", Json::str(id).compact())); }
    if !suffix.is_empty() && !id.contains(suffix) { return fail(format!("definition identity {} is missing {suffix}.", Json::str(id).compact())); }
    Ok(())
}

fn versioned_leaf(id: &str, prefix: &str) -> Checked {
    let leaf = id.strip_prefix(prefix).and_then(|rest| rest.split_once(".v")).filter(|(name, number)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') && number.chars().next().is_some_and(|c| ('1'..='9').contains(&c)) && number.chars().all(|c| c.is_ascii_digit())
    });
    if leaf.is_none() { return fail(format!("{} must be a canonical vN leaf below {}.", Json::str(id).compact(), Json::str(prefix).compact())); }
    identity(id, "")
}

fn walk(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if entry.file_name() != "dist" { walk(&entry.path(), files)?; }
        } else { files.push(entry.path()); }
    }
    Ok(())
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} other => out.push(other) }
    }
    out
}

fn listed(items: &[Json], key: &str) -> Vec<String> { items.iter().filter_map(|item| item.get(key).and_then(Json::as_str).map(str::to_owned)).collect() }

fn definition_ids(definition: &Json) -> Vec<String> {
    let mut ids = vec![field(definition, "id").as_str().unwrap_or_default().to_owned()];
    for key in ["standards", "profiles", "source_dialects", "representations", "codecs", "mutations", "inferences", "resources", "localized_descriptors", "conformance_suites", "runtime_capabilities"] {
        ids.extend(listed(field(definition, key).as_array(), "id"));
    }
    ids
}

fn check_standards(definition: &Json, id: &str, artifact_id: &str) -> Checked<Vec<String>> {
    let items = array(field(definition, "standards"), &format!("{id}.standards"))?;
    let mut ids = Vec::new();
    for (index, standard) in items.iter().enumerate() {
        let label = format!("{id}.standards[{index}]");
        exact(standard, &label, &["id", "revision", "normative_source", "publication_date", "source_checksum", "redistribution_status", "clauses_or_features", "status"])?;
        string(field(standard, "id"), &format!("{label}.id"))?;
        let revision = string(field(standard, "revision"), &format!("{label}.revision"))?;
        if !slug(revision, true) { return fail(format!("{id} standard revision {} is not a canonical identity fragment.", Json::str(revision).compact())); }
        for key in ["normative_source", "publication_date", "source_checksum"] { nullable(field(standard, key), &format!("{label}.{key}"))?; }
        string(field(standard, "redistribution_status"), &format!("{label}.redistribution_status"))?;
        strings(field(standard, "clauses_or_features"), &format!("{label}.clauses_or_features"))?;
        string(field(standard, "status"), &format!("{label}.status"))?;
        ids.push((field(standard, "id").as_str().unwrap_or_default().to_owned(), revision.to_owned()));
    }
    if ids.is_empty() { return fail(format!("{id} has no standards.")); }
    for (standard, revision) in &ids {
        let expected = format!("{artifact_id}.standard.{revision}");
        if *standard != expected { return fail(format!("standard {standard} must be {expected}.")); }
        identity(standard, ".standard.")?;
    }
    Ok(ids.into_iter().map(|row| row.0).collect())
}

fn check_owned(definition: &Json, key: &str, artifact_id: &str, fields: &[&str], standards: &[String], infix: &str, noun: &str) -> Checked {
    let items = array(field(definition, key), &format!("{artifact_id}.{key}"))?;
    for (index, item) in items.iter().enumerate() {
        let label = format!("{artifact_id}.{key}[{index}]");
        let optional: Vec<&str> = if key == "representations" { OPTIONAL_REPRESENTATION_FIELDS.iter().copied().filter(|name| item.get(name).is_some()).collect() } else { Vec::new() };
        let all: Vec<&str> = fields.iter().copied().chain(optional.iter().copied()).collect();
        exact(item, &label, &all)?;
        for name in fields { if !matches!(*name, "mimes" | "extensions" | "aliases" | "registered_code_points") && !matches!(field(item, name), Json::Bool(_)) { string(field(item, name), &format!("{label}.{name}"))?; } }
        let id = field(item, "id").as_str().unwrap_or_default();
        let standard = field(item, "standard").as_str().unwrap_or_default();
        let leaf = field(item, noun).as_str().unwrap_or_default();
        if !standards.iter().any(|candidate| candidate == standard) || id != format!("{standard}.{infix}.{leaf}") { return fail(format!("invalid {} identity {id}.", match key { "profiles" => "profile", "source_dialects" => "source dialect", _ => "representation" })); }
        if key == "source_dialects" { strings(field(item, "registered_code_points"), &format!("{label}.registered_code_points"))?; }
        if key == "representations" {
            let mimes = strings(field(item, "mimes"), &format!("{label}.mimes"))?;
            let extensions = strings(field(item, "extensions"), &format!("{label}.extensions"))?;
            strings(field(item, "aliases"), &format!("{label}.aliases"))?;
            boolean(field(item, "is_binary"), &format!("{label}.is_binary"))?;
            boolean(field(item, "neutral"), &format!("{label}.neutral"))?;
            if extensions.is_empty() || extensions.iter().any(|extension| !extension.starts_with('.')) { return fail(format!("{id} has no file extension.")); }
            unique(&format!("MIME claim for {id}"), &mimes)?;
            unique(&format!("extension claim for {id}"), &extensions)?;
        }
        identity(id, &format!(".{infix}."))?;
    }
    if items.is_empty() { return fail(format!("{artifact_id} has no {}.", match key { "profiles" => "profiles", "source_dialects" => "source dialects", _ => "representations" })); }
    Ok(())
}

fn check_executable(definition: &Json, key: &str, artifact_id: &str, artifact: &str, kind: &str) -> Checked {
    for (index, item) in array(field(definition, key), &format!("{artifact_id}.{key}"))?.iter().enumerate() {
        let label = format!("{artifact_id}.{key}[{index}]");
        exact(item, &label, &["id", "status", "executable_registration"])?;
        let id = string(field(item, "id"), &format!("{label}.id"))?;
        string(field(item, "status"), &format!("{label}.status"))?;
        boolean(field(item, "executable_registration"), &format!("{label}.executable_registration"))?;
        versioned_leaf(id, &format!("{artifact_id}.{kind}."))?;
        if kind == "mutation" && artifact == "gltf" && (id.contains(".no-mutation.") || id.contains(".set-snapshot.") || id.contains(".set-")) { return fail(format!("GLTF mutation {id} is not semantically specific.")); }
        let status = field(item, "status").as_str().unwrap_or_default();
        if !STATUSES.contains(&status) { return fail(format!("{kind} {id} has an invalid implementation status.")); }
    }
    Ok(())
}

fn claims_of(capability: &Json) -> Vec<String> {
    field(capability, "claims").as_array().iter().map(|claim| format!("{}:{}", field(claim, "namespace").as_str().unwrap_or_default(), field(claim, "value").as_str().unwrap_or_default())).collect()
}

fn runtime_identity(id: &str, artifact_id: &str, category: &str, standards: &[String]) -> Checked {
    let owned = category == "codec" || category == "representation";
    let prefix = if owned { standards.iter().map(|standard| format!("{standard}.{category}.")).find(|candidate| id.starts_with(candidate)) } else { Some(format!("{artifact_id}.{category}.")) };
    let Some(prefix) = prefix else { return fail(format!("runtime capability {} is not owned by a declared standard.", Json::str(id).compact())) };
    if category == "representation" { identity(id, &prefix) } else { versioned_leaf(id, &prefix) }
}

fn check_runtime(definition: &Json, artifact_id: &str, standards: &[String]) -> Checked {
    let items = array(field(definition, "runtime_capabilities"), &format!("{artifact_id}.runtime_capabilities"))?;
    let (mut ids, mut categories) = (Vec::new(), Vec::new());
    for (index, capability) in items.iter().enumerate() {
        let label = format!("{artifact_id}.runtime_capabilities[{index}]");
        exact(capability, &label, &["id", "category", "descriptor", "claims"])?;
        let category = string(field(capability, "category"), &format!("{label}.category"))?;
        if !CATEGORIES.contains(&category) { return fail(format!("invalid runtime capability category {category}.")); }
        let id = string(field(capability, "id"), &format!("{label}.id"))?;
        runtime_identity(id, artifact_id, category, standards)?;
        string(field(capability, "descriptor"), &format!("{label}.descriptor"))?;
        let claims = array(field(capability, "claims"), &format!("{label}.claims"))?;
        for (at, claim) in claims.iter().enumerate() {
            let claim_label = format!("{label}.claims[{at}]");
            exact(claim, &claim_label, &["namespace", "value"])?;
            let namespace = string(field(claim, "namespace"), &format!("{claim_label}.namespace"))?;
            if !NAMESPACES.contains(&namespace) { return fail(format!("{claim_label}.namespace must be one of {}.", NAMESPACES.join(", "))); }
            string(field(claim, "value"), &format!("{claim_label}.value"))?;
        }
        if claims.is_empty() { return fail(format!("runtime capability {id} has no claims.")); }
        let own = claims_of(capability);
        unique(&format!("runtime claim for {id}"), &own)?;
        let mut sorted = own.clone();
        sorted.sort();
        categories.push(format!("{category}|{}", sorted.join("|")));
        ids.push(id.to_owned());
    }
    unique(&format!("{artifact_id} runtime capability"), &ids)?;
    unique(&format!("{artifact_id} runtime category claims"), &categories)?;
    let representations = field(definition, "representations").as_array();
    for capability in items.iter().filter(|capability| field(capability, "category").as_str() == Some("representation")) {
        let mut claims = claims_of(capability);
        claims.sort();
        let claims = claims.join("|");
        let matches = representations.iter().any(|representation| {
            let mut own: Vec<String> = field(representation, "mimes").as_array().iter().filter_map(|mime| mime.as_str().map(|text| format!("mime:{text}"))).chain(field(representation, "extensions").as_array().iter().filter_map(|extension| extension.as_str().map(|text| format!("extension:{text}")))).collect();
            own.sort();
            own.join("|") == claims
        });
        if !matches { return fail(format!("runtime representation {} does not claim a representation leaf.", field(capability, "id").as_str().unwrap_or_default())); }
    }
    Ok(())
}

fn check_descriptors(definition: &Json, artifact_id: &str) -> Checked {
    let items = array(field(definition, "localized_descriptors"), &format!("{artifact_id}.localized_descriptors"))?;
    for (index, descriptor) in items.iter().enumerate() {
        let label = format!("{artifact_id}.localized_descriptors[{index}]");
        exact(descriptor, &label, &["id", "locale", "name", "description", "status"])?;
        let locale = string(field(descriptor, "locale"), &format!("{label}.locale"))?;
        if locale != "en" && locale != "de" { return fail(format!("{artifact_id} has unsupported locale {locale}.")); }
        for key in ["id", "name", "description", "status"] { string(field(descriptor, key), &format!("{label}.{key}"))?; }
    }
    let once = |locale: &str| items.iter().filter(|item| field(item, "locale").as_str() == Some(locale)).count() == 1;
    let named = items.iter().all(|item| field(item, "id").as_str() == Some(&format!("{artifact_id}.localization.{}", field(item, "locale").as_str().unwrap_or_default())));
    if items.len() != 2 || !named || !once("en") || !once("de") { return fail(format!("{artifact_id} must own exactly one English and German descriptor.")); }
    Ok(())
}

fn check_support(definition: &Json, id: &str, artifact_id: &str) -> Checked {
    let items = array(field(definition, "resources"), &format!("{artifact_id}.resources"))?;
    for (index, resource) in items.iter().enumerate() {
        let label = format!("{artifact_id}.resources[{index}]");
        exact(resource, &label, &["id", "external_reference_policy", "status"])?;
        for key in ["id", "external_reference_policy", "status"] { string(field(resource, key), &format!("{label}.{key}"))?; }
    }
    let suites = array(field(definition, "conformance_suites"), &format!("{artifact_id}.conformance_suites"))?;
    for (index, suite) in suites.iter().enumerate() {
        let label = format!("{artifact_id}.conformance_suites[{index}]");
        exact(suite, &label, &["id", "status", "fixtures"])?;
        string(field(suite, "id"), &format!("{label}.id"))?;
        string(field(suite, "status"), &format!("{label}.status"))?;
        strings(field(suite, "fixtures"), &format!("{label}.fixtures"))?;
    }
    if items.is_empty() || suites.is_empty() { return fail(format!("{artifact_id} must own resources and conformance suites.")); }
    let ledger = exact(field(definition, "support_ledger"), &format!("{artifact_id}.support_ledger"), &["normative_source", "publication_date", "source_checksum", "redistribution_status", "clauses_or_features", "profiles", "registered_code_points", "read", "write", "lossless", "canonical", "validators", "mutations", "inferences", "fixtures"])?;
    let label = format!("{artifact_id}.support_ledger");
    let source = nullable(field(ledger, "normative_source"), &format!("{label}.normative_source"))?;
    let date = nullable(field(ledger, "publication_date"), &format!("{label}.publication_date"))?;
    let checksum = nullable(field(ledger, "source_checksum"), &format!("{label}.source_checksum"))?;
    let redistribution = string(field(ledger, "redistribution_status"), &format!("{label}.redistribution_status"))?;
    let mut lists = Vec::new();
    for key in ["clauses_or_features", "profiles", "registered_code_points", "validators", "mutations", "inferences", "fixtures"] { lists.push((key, strings(field(ledger, key), &format!("{label}.{key}"))?)); }
    let mut states = Vec::new();
    for key in ["read", "write", "lossless", "canonical"] { states.push(string(field(ledger, key), &format!("{label}.{key}"))?); }
    if states.iter().any(|state| !SUPPORT.contains(state)) { return fail(format!("{id} has an invalid support ledger.")); }
    let list = |name: &str| lists.iter().find(|row| row.0 == name).map_or(0, |row| row.1.len());
    if states.contains(&"implemented") && (source.is_none_or(|text| text.is_empty()) || date.is_none_or(|text| text.is_empty()) || checksum.is_none_or(|text| text.is_empty()) || redistribution == "unknown" || list("clauses_or_features") == 0 || list("validators") == 0 || list("fixtures") == 0) {
        return fail(format!("{artifact_id} claims implemented support without normative, validator, and fixture evidence."));
    }
    Ok(())
}

fn check_codecs(definition: &Json, artifact_id: &str, standards: &[String]) -> Checked {
    let items = array(field(definition, "codecs"), &format!("{artifact_id}.codecs"))?;
    for (index, codec) in items.iter().enumerate() {
        let label = format!("{artifact_id}.codecs[{index}]");
        let declared = ["id", "status", "from", "to", "executable_registration"];
        let with_factory = [declared.as_slice(), &["native_factory"]].concat();
        exact(codec, &label, if codec.get("native_factory").is_some() { &with_factory } else { &declared })?;
        for key in ["id", "status", "from", "to"] { string(field(codec, key), &format!("{label}.{key}"))?; }
        boolean(field(codec, "executable_registration"), &format!("{label}.executable_registration"))?;
        if let Some(factory) = codec.get("native_factory") {
            exact(factory, &format!("{label}.native_factory"), &FACTORY)?;
            for key in FACTORY { string(field(factory, key), &format!("{label}.native_factory.{key}"))?; }
        }
    }
    for codec in items {
        let id = field(codec, "id").as_str().unwrap_or_default();
        let Some(standard) = standards.iter().find(|candidate| id.starts_with(&format!("{candidate}.codec."))) else { return fail(format!("codec {id} is not owned by a declared standard.")) };
        versioned_leaf(id, &format!("{standard}.codec."))?;
        if !STATUSES.contains(&field(codec, "status").as_str().unwrap_or_default()) { return fail(format!("codec {id} has an invalid implementation status.")); }
    }
    Ok(())
}

/// 🔎️ Validates one artifact definition against the closed schema.
pub fn assert_definition(definition: &Json) -> Checked {
    exact(definition, "artifact definition", &["definition_version", "id", "artifact", "directory", "dependencies", "standards", "profiles", "source_dialects", "representations", "codecs", "mutations", "inferences", "resources", "localized_descriptors", "conformance_suites", "runtime_capabilities", "support_ledger"])?;
    if !matches!(field(definition, "definition_version"), Json::Int(1)) { return fail("artifact definition_version must equal 1.".into()); }
    let artifact = string(field(definition, "artifact"), "artifact slug")?;
    let id = string(field(definition, "id"), "artifact definition id")?;
    let artifact_id = format!("s.stdio.{artifact}");
    if id != artifact_id { return fail(format!("definition {id} does not own {artifact_id}.")); }
    identity(id, "")?;
    if !slug(artifact, false) { return fail(format!("invalid artifact slug {}.", Json::str(artifact).compact())); }
    string(field(definition, "directory"), &format!("{id}.directory"))?;
    strings(field(definition, "dependencies"), &format!("{id}.dependencies"))?;
    let standards = check_standards(definition, id, &artifact_id)?;
    check_owned(definition, "profiles", &artifact_id, &["id", "standard", "profile", "status"], &standards, "profile", "profile")?;
    check_owned(definition, "source_dialects", &artifact_id, &["id", "standard", "dialect", "registered_code_points", "status"], &standards, "dialect", "dialect")?;
    check_owned(definition, "representations", &artifact_id, &["id", "standard", "representation", "mimes", "extensions", "is_binary", "aliases", "neutral", "status"], &standards, "representation", "representation")?;
    let owners: BTreeSet<&str> = field(definition, "representations").as_array().iter().filter_map(|item| item.get("standard").and_then(Json::as_str)).collect();
    if owners.len() != standards.len() { return fail(format!("{artifact_id} must give each declared standard its own representation.")); }
    check_codecs(definition, &artifact_id, &standards)?;
    check_executable(definition, "mutations", &artifact_id, artifact, "mutation")?;
    check_executable(definition, "inferences", &artifact_id, artifact, "inference")?;
    check_runtime(definition, &artifact_id, &standards)?;
    check_descriptors(definition, &artifact_id)?;
    check_support(definition, id, &artifact_id)?;
    let ids = definition_ids(definition);
    for each in &ids { identity(each, "")?; }
    unique(&format!("definition identity for {artifact_id}"), &ids)
}

/// 📇️ Loads and validates the whole definition catalog.
pub fn definition_catalog(root: &Path, cancelled: &dyn Fn() -> bool) -> Checked<Vec<Json>> {
    let catalog_path = root.join(ROOT).join(CATALOG);
    let read = |path: &Path| std::fs::read_to_string(path).map_err(|error| format!("[stdio] {}: {error}", path.display()));
    let parse = |text: &str, path: &Path| Json::parse(text).ok_or_else(|| format!("[stdio] {} is not valid JSON.", path.display()));
    let catalog = exact(&parse(&read(&catalog_path)?, &catalog_path)?, "definition catalog", &["artifact_definition_paths"])?.clone();
    let Json::Arr(raw) = field(&catalog, "artifact_definition_paths") else { return fail("catalog must contain artifact_definition_paths.".into()) };
    let paths: Vec<&str> = raw.iter().filter_map(|item| item.as_str().filter(|text| text.ends_with(DEFINITION))).collect();
    if paths.len() != raw.len() { return fail("catalog paths must target artifact definition leaves.".into()); }
    unique("artifact definition path", &paths)?;
    let directory = catalog_path.parent().unwrap_or(root);
    let artifacts = normalize(&root.join(ROOT).join(ARTIFACTS));
    let mut definitions = Vec::new();
    for path in &paths {
        if cancelled() { return Err("cancelled".into()); }
        let absolute = normalize(&directory.join(path));
        if !absolute.starts_with(&artifacts) || absolute == artifacts { return fail(format!("artifact definition escapes the stdio artifact root: {path}.")); }
        if !absolute.exists() { return fail(format!("artifact definition is missing: {path}.")); }
        definitions.push(parse(&read(&absolute)?, &absolute)?);
    }
    let mut files = Vec::new();
    walk(&root.join(ROOT).join(ARTIFACTS), &mut files).map_err(|error| format!("[stdio] {error}"))?;
    let mut discovered: Vec<String> = files.iter().filter(|path| path.to_string_lossy().ends_with(DEFINITION)).filter_map(|path| pathdiff(path, directory)).collect();
    let mut declared: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
    discovered.sort();
    declared.sort();
    if discovered != declared { return fail("catalog definition paths are not the complete schema-owned artifact definition set.".into()); }
    for definition in &definitions { assert_definition(definition)?; }
    Ok(definitions)
}

fn pathdiff(path: &Path, base: &Path) -> Option<String> {
    let (path, base) = (normalize(path), normalize(base));
    let mut ups = 0;
    let mut anchor = base.clone();
    while !path.starts_with(&anchor) { if !anchor.pop() { return None; } ups += 1; }
    let tail = path.strip_prefix(&anchor).ok()?.to_string_lossy().replace('\\', "/");
    Some(format!("{}{tail}", "../".repeat(ups)))
}

fn equal_sets(left: &[&str], right: &[String]) -> bool {
    let a: BTreeSet<&str> = left.iter().copied().collect();
    let b: BTreeSet<&str> = right.iter().map(String::as_str).collect();
    a == b
}

fn local_ids(definition: &Json) -> BTreeSet<String> {
    let mut ids: BTreeSet<String> = definition_ids(definition).into_iter().collect();
    for suite in field(definition, "conformance_suites").as_array() { ids.extend(field(suite, "fixtures").as_array().iter().filter_map(|item| item.as_str().map(str::to_owned))); }
    ids
}

fn count(definitions: &[Json], keys: &[&str], keep: impl Fn(&Json) -> bool) -> i64 {
    definitions.iter().flat_map(|definition| keys.iter().flat_map(move |key| field(definition, key).as_array())).filter(|item| keep(item)).count() as i64
}

fn assert_cross(definitions: &[Json]) -> Checked {
    let ids: Vec<String> = definitions.iter().map(|d| field(d, "id").as_str().unwrap_or_default().to_owned()).collect();
    unique("artifact identity", &ids)?;
    unique("artifact directory", &definitions.iter().map(|d| field(d, "directory").as_str().unwrap_or_default().to_owned()).collect::<Vec<_>>())?;
    let known: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    let dialects: BTreeSet<String> = definitions.iter().flat_map(|d| listed(field(d, "source_dialects").as_array(), "id")).collect();
    let identities: BTreeSet<String> = definitions.iter().flat_map(local_ids).collect();
    for definition in definitions {
        let id = field(definition, "id").as_str().unwrap_or_default();
        let dependencies = strings(field(definition, "dependencies"), "dependencies")?;
        unique(&format!("dependency for {id}"), &dependencies)?;
        for dependency in dependencies { if !known.contains(dependency) || dependency == id { return fail(format!("{id} has an invalid dependency {dependency}.")); } }
        let local = local_ids(definition);
        for suite in field(definition, "conformance_suites").as_array() {
            for fixture in strings(field(suite, "fixtures"), "fixtures")? {
                identity(fixture, "")?;
                if !local.contains(fixture) { return fail(format!("{id} fixture {fixture} does not resolve locally.")); }
            }
        }
        let ledger = field(definition, "support_ledger");
        let of = |key: &str| strings(field(ledger, key), key);
        let codepoints: Vec<String> = field(definition, "source_dialects").as_array().iter().flat_map(|d| field(d, "registered_code_points").as_array().iter().filter_map(|c| c.as_str().map(str::to_owned))).collect();
        let fixtures: Vec<String> = field(definition, "conformance_suites").as_array().iter().flat_map(|s| field(s, "fixtures").as_array().iter().filter_map(|c| c.as_str().map(str::to_owned))).collect();
        for (key, label, expected) in [("profiles", "profiles diverge from schema profiles", listed(field(definition, "profiles").as_array(), "id")), ("registered_code_points", "code points diverge from source dialects", codepoints), ("mutations", "mutations diverge from definitions", listed(field(definition, "mutations").as_array(), "id")), ("inferences", "inferences diverge from definitions", listed(field(definition, "inferences").as_array(), "id")), ("fixtures", "fixtures diverge from conformance suites", fixtures)] {
            if !equal_sets(&of(key)?, &expected) { return fail(format!("{id} support ledger {label}.")); }
        }
        for key in ["validators", "mutations", "inferences", "fixtures"] {
            for reference in of(key)? { if !local.contains(reference) || !identities.contains(reference) { return fail(format!("{id} support ledger reference {reference} does not resolve.")); } }
        }
        for codec in field(definition, "codecs").as_array() {
            let known_dialect = |key: &str| field(codec, key).as_str().is_some_and(|value| dialects.contains(value));
            if !known_dialect("from") || !known_dialect("to") { return fail(format!("{id} codec {} references an unknown source dialect.", field(codec, "id").as_str().unwrap_or_default())); }
        }
    }
    let by_id: Vec<(&str, Vec<&str>)> = definitions.iter().map(|d| (field(d, "id").as_str().unwrap_or_default(), field(d, "dependencies").as_array().iter().filter_map(Json::as_str).collect())).collect();
    let (mut visiting, mut visited) = (BTreeSet::new(), BTreeSet::new());
    fn visit<'a>(id: &'a str, by_id: &'a [(&str, Vec<&str>)], visiting: &mut BTreeSet<&'a str>, visited: &mut BTreeSet<&'a str>) -> Checked {
        if visiting.contains(id) { return fail(format!("cyclic definition dependency at {id}.")); }
        if visited.contains(id) { return Ok(()); }
        visiting.insert(id);
        for dependency in by_id.iter().find(|row| row.0 == id).map_or(&[][..], |row| &row.1[..]) { visit(dependency, by_id, visiting, visited)?; }
        visiting.remove(id);
        visited.insert(id);
        Ok(())
    }
    for (id, _) in &by_id { visit(id, &by_id, &mut visiting, &mut visited)?; }
    Ok(())
}

fn assert_claims(definitions: &[Json]) -> Checked {
    for (label, key) in [("registered MIME", "mimes"), ("file extension", "extensions")] {
        let mut owners: Vec<(String, String)> = Vec::new();
        for definition in definitions {
            let owner = field(definition, "id").as_str().unwrap_or_default();
            for representation in field(definition, "representations").as_array() {
                for claim in field(representation, key).as_array().iter().filter_map(Json::as_str) {
                    if let Some(existing) = owners.iter().find(|row| row.0 == claim) { if existing.1 != owner { return fail(format!("{label} {claim} is claimed by both {} and {owner}.", existing.1)); } } else { owners.push((claim.to_owned(), owner.to_owned())); }
                }
            }
        }
    }
    let dialects: Vec<String> = definitions.iter().flat_map(|d| listed(field(d, "source_dialects").as_array(), "id")).collect();
    unique("source dialect", &dialects)?;
    unique("codec", &definitions.iter().flat_map(|d| listed(field(d, "codecs").as_array(), "id")).collect::<Vec<_>>())?;
    unique("runtime capability", &definitions.iter().flat_map(|d| listed(field(d, "runtime_capabilities").as_array(), "id")).collect::<Vec<_>>())?;
    let artifact = |name: &str| definitions.iter().find(|d| field(d, "artifact").as_str() == Some(name));
    let epw = artifact("epw").filter(|d| field(d, "representations").as_array().iter().all(|r| field(r, "mimes").as_array().is_empty()));
    if epw.is_none() { return fail("EPW must remain MIME-unregistered.".into()); }
    if !artifact("txt").is_some_and(|d| field(d, "representations").as_array().iter().any(|r| field(r, "mimes").as_array().iter().any(|m| m.as_str() == Some("text/plain")))) { return fail("TXT must own text/plain.".into()); }
    Ok(())
}

/// 📒️ The validated artifact ledger as the JSON document `stdio ledger` prints.
pub fn artifact_ledger(root: &Path, cancelled: &dyn Fn() -> bool) -> Checked<Json> {
    let definitions = definition_catalog(root, cancelled)?;
    assert_cross(&definitions)?;
    assert_claims(&definitions)?;
    let artifacts = definitions.iter().map(|definition| {
        let artifact = field(definition, "artifact").as_str().unwrap_or_default();
        let directory = field(definition, "directory").as_str().unwrap_or_default();
        let dialects = field(definition, "source_dialects").as_array().iter().map(|dialect| Json::obj().with("id", field(dialect, "id").clone()).with("artifact", Json::str(artifact)).with("standard", field(dialect, "standard").clone()).with("subset", field(dialect, "dialect").clone()).with("schema", Json::str("")).with("io", Json::str("")).with("mutations", Json::Null).with("inferences", Json::Null));
        let component = format!("{ROOT}/{ARTIFACTS}/{directory}/🟦️.ts");
        Json::obj().with("id", Json::str(artifact)).with("kind", field(definition, "id").clone()).with("directory", Json::str(directory))
            .with("depends", Json::arr(field(definition, "dependencies").as_array().iter().filter_map(Json::as_str).map(|dependency| Json::str(dependency.trim_start_matches("s.stdio.")))))
            .with("component", Json::str(component)).with("dialects", Json::arr(dialects)).with("representations", field(definition, "representations").clone())
            .with("codecs", field(definition, "codecs").clone()).with("support", field(definition, "support_ledger").clone())
    }).collect::<Vec<_>>();
    let sum = |keys: &[&str]| count(&definitions, keys, |_| true);
    let status = |name: &'static str| move |item: &Json| field(item, "status").as_str() == Some(name);
    let registered = |item: &Json| matches!(field(item, "executable_registration"), Json::Bool(true));
    let all = ["codecs", "mutations", "inferences"];
    let counts = Json::obj().with("artifacts", Json::int(artifacts.len())).with("registeredMimes", Json::Int(definitions.iter().flat_map(|d| field(d, "representations").as_array()).map(|r| field(r, "mimes").as_array().len() as i64).sum()))
        .with("standards", Json::Int(sum(&["standards"]))).with("profiles", Json::Int(sum(&["profiles"]))).with("dialects", Json::Int(sum(&["source_dialects"])))
        .with("representations", Json::Int(sum(&["representations"]))).with("codecs", Json::Int(sum(&["codecs"]))).with("mutations", Json::Int(sum(&["mutations"])))
        .with("inferences", Json::Int(sum(&["inferences"]))).with("conformanceSuites", Json::Int(sum(&["conformance_suites"]))).with("runtimeCapabilities", Json::Int(sum(&["runtime_capabilities"])))
        .with("capabilities", Json::obj().with("declared", Json::Int(sum(&all))).with("registered", Json::Int(count(&definitions, &all, registered)))
            .with("implemented", Json::Int(count(&definitions, &all, status("implemented")))).with("verified", Json::Int(count(&definitions, &all, status("verified")))));
    Ok(Json::obj().with("artifacts", Json::Arr(artifacts)).with("counts", counts))
}

fn text(path: &Path) -> Checked<String> { std::fs::read_to_string(path).map_err(|error| format!("[stdio] {}: {error}", path.display())) }

fn assert_registry(root: &Path, ledger: &Json) -> Checked {
    let registry = text(&root.join(ROOT).join("📇️registry/🦀️.rs"))?;
    if !registry.contains("pub fn format_descriptors(") { return fail("registry must derive descriptors from schema-owned definitions.".into()); }
    if !registry.contains("pub fn artifact_definitions(") { return fail("registry must expose the schema-owned artifact definition assembly.".into()); }
    let epw = field(ledger, "artifacts").as_array().iter().find(|a| field(a, "id").as_str() == Some("epw")).filter(|a| field(a, "representations").as_array().iter().all(|r| field(r, "mimes").as_array().is_empty()));
    if epw.is_none() { return fail("EPW must remain MIME-unregistered in the schema ledger.".into()); }
    Ok(())
}

/// 🚧️ Refuses a gate while any schema-owned support ledger remains unimplemented.
pub fn require_closed(ledger: &Json, gate: &str) -> Checked {
    let incomplete = field(ledger, "artifacts").as_array().iter().filter(|artifact| {
        let support = field(artifact, "support");
        ["read", "write", "lossless", "canonical"].iter().any(|key| field(support, key).as_str() != Some("implemented")) || field(artifact, "codecs").as_array().is_empty()
    }).count();
    fail(format!("{gate} is not closed: {incomplete} schema-owned support ledgers remain unimplemented; no runtime, fuzz, or cross-platform support is claimed."))
}

/// 🚦️ Runs one structural gate; every gate except `quick` ends in the closure refusal.
pub fn run_structural_gate(root: &Path, gate: &str, cancelled: &dyn Fn() -> bool) -> Checked<Json> {
    let ledger = artifact_ledger(root, cancelled)?;
    assert_registry(root, &ledger)?;
    if gate != "quick" { require_closed(&ledger, gate)?; }
    Ok(ledger)
}

/// 🔢️ A count of the ledger, for the pass line.
pub fn counted(ledger: &Json, key: &str) -> i64 { match ledger.get("counts").and_then(|counts| counts.get(key)) { Some(Json::Int(number)) => *number, _ => 0 } }

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
