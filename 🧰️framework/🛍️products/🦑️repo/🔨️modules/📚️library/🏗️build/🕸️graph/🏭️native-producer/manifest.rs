//! 📜️ Parses the manifests of a project root into the parsed-manifest documents of the derived-node kinds and answers their dependency names.
//! @see ../🧮️derived-nodes/🧩️kinds/🟨️.mjs

use semio_framework_toml_syntax::Value as Toml;
use serde_json::{json, Map, Value};

const SPEC_KEYS: [&str; 10] = ["version", "path", "git", "branch", "tag", "rev", "package", "optional", "default-features", "workspace"];
const SECTIONS: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];
const NPM_SECTIONS: [&str; 4] = ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"];

/// 🔠️ Sorts strings by code point.
pub fn sorted(mut names: Vec<String>) -> Vec<String> { names.sort_unstable(); names }

/// 🔠️ Sorts and deduplicates strings by code point.
pub fn unique(names: Vec<String>) -> Vec<String> { let mut names = sorted(names); names.dedup(); names }

/// 🔄️ Converts a parsed TOML value into JSON.
pub fn toml_json(value: &Toml) -> Value {
    match value {
        Toml::Absent => Value::Null,
        Toml::Text(text) => json!(text),
        Toml::Flag(flag) => json!(flag),
        Toml::Integer(number) => json!(number),
        Toml::Float(number) => serde_json::Number::from_f64(*number).map_or(Value::Null, Value::Number),
        Toml::Date => json!("date"),
        Toml::Array(items) | Toml::Tables(items) => Value::Array(items.iter().map(toml_json).collect()),
        Toml::Table(table, _) | Toml::Inline(table) => Value::Object(table.iter().map(|(key, item)| (key.clone(), toml_json(item))).collect()),
    }
}

fn spec_of(spec: &Value) -> Value {
    if let Some(version) = spec.as_str() { return json!({"version": version}); }
    let mut out = Map::new();
    if let Some(fields) = spec.as_object() {
        for key in SPEC_KEYS { if let Some(value) = fields.get(key) { out.insert(key.to_owned(), value.clone()); } }
        if let Some(features) = fields.get("features").and_then(Value::as_array) {
            let names = sorted(features.iter().filter_map(Value::as_str).map(str::to_owned).collect());
            out.insert("features".to_owned(), json!(names));
        }
    }
    Value::Object(out)
}

fn cargo(text: &str) -> Result<Value, ()> {
    let document = semio_framework_toml_syntax::parse(text, &|| false).map_err(|_| ())?;
    let toml = toml_json(&document);
    let mut found: Vec<(String, &Map<String, Value>)> = Vec::new();
    for section in SECTIONS { if let Some(table) = toml[section].as_object() { found.push((section.to_owned(), table)); } }
    if let Some(table) = toml["workspace"]["dependencies"].as_object() { found.push(("workspace.dependencies".to_owned(), table)); }
    if let Some(targets) = toml["target"].as_object() {
        for (target, body) in targets {
            for section in SECTIONS { if let Some(table) = body[section].as_object() { found.push((format!("target.{target}.{section}"), table)); } }
        }
    }
    let tables: Map<String, Value> = found.into_iter().map(|(section, table)| (section, Value::Object(table.iter().map(|(name, spec)| (name.clone(), spec_of(spec))).collect()))).collect();
    Ok(json!({"format": "Cargo.toml", "name": toml["package"]["name"], "tables": tables}))
}

fn sorted_object(value: &Value) -> Value {
    Value::Object(value.as_object().map(|fields| fields.iter().map(|(key, item)| (key.clone(), item.clone())).collect()).unwrap_or_default())
}

fn package(text: &str) -> Result<Value, ()> {
    let document: Value = serde_json::from_str(text).map_err(|_| ())?;
    if !document.is_object() { return Err(()); }
    let mut out = Map::new();
    out.insert("format".to_owned(), json!("package.json"));
    out.insert("name".to_owned(), document["name"].clone());
    for section in NPM_SECTIONS { out.insert(section.to_owned(), sorted_object(&document[section])); }
    Ok(Value::Object(out))
}

fn project_json(text: &str) -> Result<Value, ()> {
    let document: Value = serde_json::from_str(text).map_err(|_| ())?;
    if !document.is_object() { return Err(()); }
    let mut targets = Map::new();
    for (name, target) in document["targets"].as_object().into_iter().flatten() {
        let fields = target.as_object().ok_or(())?;
        let command = fields.get("command").filter(|value| !value.is_null()).or_else(|| fields.get("options").and_then(|options| options.get("command")).filter(|value| !value.is_null())).cloned().unwrap_or(Value::Null);
        let inputs = fields.get("inputs").filter(|value| value.is_array()).cloned().unwrap_or_else(|| json!([]));
        targets.insert(name.clone(), json!({"command": command, "inputs": inputs}));
    }
    let mut implicit = Vec::new();
    for item in document["implicitDependencies"].as_array().into_iter().flatten() { implicit.push(item.as_str().ok_or(())?.to_owned()); }
    Ok(json!({"format": "project.json", "name": document["name"], "implicitDependencies": unique(implicit), "namedInputs": sorted_object(&document["namedInputs"]), "targets": targets, "declared": document["targets"].as_object().map_or_else(|| json!({}), |declared| Value::Object(declared.clone())), "nativeRoot": document["metadata"]["nativeRoot"]}))
}

fn go_mod(text: &str) -> Value {
    let (mut module, mut block, mut requires): (Option<String>, bool, Vec<(String, Option<String>)>) = (None, false, Vec::new());
    for raw in text.lines() {
        let line = raw.find("//").map_or(raw, |cut| &raw[..cut]).trim();
        if line.is_empty() { continue; }
        let pair = |text: &str| { let mut parts = text.split_whitespace(); (parts.next().unwrap_or("").to_owned(), parts.next().map(str::to_owned)) };
        if block {
            if line == ")" { block = false; } else { requires.push(pair(line)); }
        } else if let Some(rest) = line.strip_prefix("module ") {
            module = Some(rest.trim().to_owned());
        } else if line == "require (" || line == "require(" {
            block = true;
        } else if let Some(rest) = line.strip_prefix("require ") {
            requires.push(pair(rest.trim()));
        }
    }
    requires.sort_by(|left, right| left.0.cmp(&right.0));
    json!({"format": "go.mod", "module": module, "requires": requires.into_iter().map(|(path, version)| json!([path, version])).collect::<Vec<_>>()})
}

/// 🧾️ The parsed dependency set of one manifest by its file name; a manifest that does not parse is `{error}`.
pub fn parse_manifest(path: &str, text: &str) -> Value {
    let name = path.rsplit('/').next().unwrap_or(path);
    let result = if name == "package.json" { package(text) } else if name.ends_with("project.json") { project_json(text) } else if name == "Cargo.toml" { cargo(text) } else if name == "go.mod" { Ok(go_mod(text)) } else { return json!({"error": "unsupported"}) };
    result.unwrap_or_else(|()| json!({"error": "unparseable"}))
}

/// 🏷️ The dependency names a parsed manifest declares, in declaration order.
pub fn dependency_names(manifest: &Value) -> Vec<String> {
    if manifest.is_null() || manifest.get("error").is_some() { return Vec::new(); }
    let keys = |value: &Value| value.as_object().into_iter().flat_map(|fields| fields.keys().cloned()).collect::<Vec<_>>();
    match manifest["format"].as_str() {
        Some("package.json") => NPM_SECTIONS.iter().flat_map(|section| keys(&manifest[*section])).collect(),
        Some("Cargo.toml") => manifest["tables"].as_object().into_iter().flat_map(|tables| tables.values().flat_map(keys)).collect(),
        Some("go.mod") => manifest["requires"].as_array().into_iter().flatten().filter_map(|row| row[0].as_str().map(str::to_owned)).collect(),
        _ => manifest["implicitDependencies"].as_array().into_iter().flatten().filter_map(|name| name.as_str().map(str::to_owned)).collect(),
    }
}

/// 🏷️ The authored project name of a root configuration: the project file's name, or the Cargo package name; `Err` when the file does not parse.
pub fn config_name(file: &str, text: &str) -> Result<Option<String>, ()> {
    let name = if file == "Cargo.toml" {
        let document = semio_framework_toml_syntax::parse(text, &|| false).map_err(|_| ())?;
        document.get("package").get("name").text().map(str::to_owned)
    } else {
        let document: Value = serde_json::from_str(text).map_err(|_| ())?;
        document["name"].as_str().map(str::to_owned)
    };
    Ok(name.filter(|name| !name.is_empty()))
}
