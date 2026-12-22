//! 🕸 The compilation graph of one Cargo invocation: `cargo build --unit-graph` and `cargo metadata` projected to closed unit facts, then completed with the compiler identity, cfg, flags and environment of every unit.
//! @see ../../🧬️schema/capture.json
//! @see ../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts

use super::{constant, definition};
use semio_framework_hash::sha256_hex;
use semio_framework_io_ordered_json::Json;
use serde_json::{json, Map, Value};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

type Object = Map<String, Value>;

fn weight(character: char) -> (u32, u8) {
    match character {
        '_' => (1, 0),
        '-' => (2, 0),
        '0'..='9' => (10 + character as u32 - '0' as u32, 0),
        'a'..='z' => (30 + character as u32 - 'a' as u32, 0),
        'A'..='Z' => (30 + character as u32 - 'A' as u32, 1),
        other => (100 + other as u32, 0),
    }
}

/// 🔤 JavaScript `localeCompare` of the root collation for the alphabet identifiers use (`_` before `-` before digits before letters, lowercase before uppercase on a tie).
pub fn locale_cmp(left: &str, right: &str) -> Ordering {
    let primary = |text: &str| text.chars().map(|character| weight(character).0).collect::<Vec<_>>();
    let tertiary = |text: &str| text.chars().map(|character| weight(character).1).collect::<Vec<_>>();
    primary(left).cmp(&primary(right)).then_with(|| tertiary(left).cmp(&tertiary(right)))
}

fn sorted(value: Json) -> Json {
    match value {
        Json::Obj(mut rows) => { rows.sort_by(|left, right| locale_cmp(&left.0, &right.0)); Json::Obj(rows.into_iter().map(|(key, item)| (key, sorted(item))).collect()) }
        Json::Arr(items) => Json::Arr(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// #️⃣ SHA-256 of the canonical JSON of a value: object keys in locale order, `JSON.stringify` text.
pub fn digest(value: &Value) -> String { sha256_hex(sorted(Json::from_value(value)).compact().as_bytes()) }

fn js(value: &Value) -> String { match value { Value::String(text) => text.clone(), Value::Null => "null".into(), other => other.to_string() } }

fn object(value: &Value) -> Result<&Object, String> { value.as_object().ok_or_else(|| "Original Cargo compiler planning object required".to_owned()) }

fn strings(value: &Value) -> Result<Vec<String>, String> {
    let rows = value.as_array().ok_or("Original Cargo compiler planning strings required")?;
    let texts: Vec<String> = rows.iter().map(|row| row.as_str().map(str::to_owned)).collect::<Option<_>>().ok_or("Original Cargo compiler planning strings required")?;
    if texts.iter().collect::<HashSet<_>>().len() != texts.len() { return Err("Original Cargo compiler planning strings required".into()); }
    Ok(texts)
}

pub fn resolve(path: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for part in Path::new(path).components() {
        match part { Component::ParentDir => { out.pop(); } Component::CurDir => {} other => out.push(other.as_os_str()) }
    }
    out
}

fn relative(from: &Path, to: &Path) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let shared = from.iter().zip(&to).take_while(|(left, right)| left == right).count();
    let mut parts: Vec<String> = from[shared..].iter().map(|_| "..".to_owned()).collect();
    parts.extend(to[shared..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned()));
    parts.join(std::path::MAIN_SEPARATOR_STR)
}

fn outside(distance: &str) -> bool { distance == ".." || distance.starts_with(&format!("..{}", std::path::MAIN_SEPARATOR)) || Path::new(distance).is_absolute() }

/// 📚 Every Cargo library crate type a compilation target may declare.
/// @see https://doc.rust-lang.org/cargo/reference/cargo-targets.html#the-crate-type-field
const LIBRARY_KINDS: [&str; 5] = ["lib", "rlib", "dylib", "cdylib", "staticlib"];

/// 🏷 The domain kind of one Cargo unit.
pub fn unit_kind(unit: &Value) -> Result<&'static str, String> {
    let kinds = strings(&object(&unit["target"])?["kind"])?;
    let has = |name: &str| kinds.iter().any(|kind| kind == name);
    let mode = unit["mode"].as_str().unwrap_or("");
    Ok(if mode == "run-custom-build" { "build-script-run" } else if has("custom-build") { "build-script" } else if has("proc-macro") { "proc-macro" } else if mode == "test" || has("test") || has("bench") { "test" } else if mode == "doc" || mode == "doctest" { "documentation" } else if has("bin") || has("example") { "binary" } else if kinds.iter().any(|kind| LIBRARY_KINDS.contains(&kind.as_str())) { "library" } else { return Err("Unknown Cargo compilation target kind".into()) })
}

fn compiler_arguments(unit: &Value) -> Result<Vec<String>, String> {
    let (profile, target) = (object(&unit["profile"])?, object(&unit["target"])?);
    let one = |key: &str| profile.get(key).unwrap_or(&Value::Null);
    let flag = |key: &str| matches!(one(key), Value::Null | Value::Bool(_));
    let opt = js(one("opt_level"));
    let debuginfo = one("debuginfo");
    let debuginfo_ok = debuginfo.is_null() || matches!(debuginfo.as_i64(), Some(0..=2)) || debuginfo.as_str().is_some_and(|text| ["none", "limited", "full", "line-tables-only", "line-directives-only"].contains(&text));
    let units_ok = one("codegen_units").is_null() || one("codegen_units").as_u64().is_some_and(|count| count >= 1);
    if !["2015", "2018", "2021", "2024"].contains(&js(&target["edition"]).as_str()) || !(opt.len() == 1 && "0123sz".contains(&opt)) || !debuginfo_ok || !units_ok || !["abort", "unwind"].contains(&js(one("panic")).as_str()) || !flag("debug_assertions") || !flag("overflow_checks") {
        return Err(format!("Complete effective Cargo profile required: {}", Json::from_value(&unit["profile"]).compact()));
    }
    let mut args = vec![format!("--edition={}", js(&target["edition"])), format!("-Copt-level={opt}"), format!("-Cpanic={}", js(one("panic")))];
    for (key, name) in [("debuginfo", "debuginfo"), ("codegen_units", "codegen-units"), ("debug_assertions", "debug-assertions"), ("overflow_checks", "overflow-checks")] {
        if !one(key).is_null() { args.push(format!("-C{name}={}", js(one(key)))); }
    }
    Ok(args)
}

/// 📏️ The shared Cargo invocation limits the TypeScript capture enforces too.
static CARGO_PROTOCOL: LazyLock<Value> = LazyLock::new(|| serde_json::from_str::<Value>(include_str!("../../../../../../../../../🔨️modules/🏃️process/🏗️build/🎚️mode/⚙️cargo/🧬️schema/🔣️.json")).expect("cargo invocation schema")["definitions"]["Protocol"]["const"].clone());
static PROFILE: LazyLock<semio_framework_schema_validator::OwnedJsonSchemaValidator> = LazyLock::new(|| semio_framework_schema_validator::OwnedJsonSchemaValidator::compile(&definition("Profile").to_string()).expect("profile schema"));

fn edges(unit: &Value, ids: &[String]) -> Result<Vec<Value>, String> {
    let mut rows = Vec::new();
    for edge in unit["dependencies"].as_array().ok_or("Original Cargo dependency units required")? {
        let mut facts = object(edge)?.clone();
        let index = facts.remove("index").and_then(|index| index.as_u64()).and_then(|index| ids.get(index as usize)).ok_or("Missing stable Cargo predecessor")?;
        facts.insert("unit".into(), json!(index));
        rows.push(Value::Object(facts));
    }
    rows.sort_by(|left, right| locale_cmp(left["unit"].as_str().unwrap_or(""), right["unit"].as_str().unwrap_or("")).then_with(|| locale_cmp(left["extern_crate_name"].as_str().unwrap_or(""), right["extern_crate_name"].as_str().unwrap_or(""))));
    Ok(rows)
}

fn roles_of(kinds: &[&'static str], deps: &[Vec<usize>], roots: &[Value]) -> Result<Vec<BTreeSet<&'static str>>, String> {
    struct Walk<'a> { kinds: &'a [&'static str], deps: &'a [Vec<usize>], roles: Vec<BTreeSet<&'static str>>, active: HashSet<usize>, visited: HashSet<(usize, &'static str)> }
    fn visit(walk: &mut Walk<'_>, index: usize, role: &'static str) -> Result<(), String> {
        let kind = *walk.kinds.get(index).ok_or("Missing Cargo compilation unit")?;
        if walk.active.contains(&index) { return Err("Cyclic Cargo compilation units".into()); }
        let selected = if ["proc-macro", "build-script"].contains(&kind) { "host" } else { role };
        if walk.visited.contains(&(index, selected)) { return Ok(()); }
        walk.roles[index].insert(selected);
        walk.active.insert(index);
        for next in walk.deps[index].clone() { visit(walk, next, selected)?; }
        walk.active.remove(&index);
        walk.visited.insert((index, selected));
        Ok(())
    }
    let mut walk = Walk { kinds, deps, roles: vec![BTreeSet::new(); kinds.len()], active: HashSet::new(), visited: HashSet::new() };
    for root in roots { visit(&mut walk, root.as_u64().map_or(usize::MAX, |root| root as usize), "target")?; }
    if walk.roles.iter().any(BTreeSet::is_empty) { return Err("Unreachable Cargo compiler units refused".into()); }
    Ok(walk.roles)
}

/// 🕸 Projects authentic Cargo units into closed domain facts and retains coalesced host/target artifacts once.
pub fn read_graph(value: &Value, metadata_value: &Value, workspace_root: &str) -> Result<Value, String> {
    let (raw, metadata) = (object(value)?, object(metadata_value)?);
    let (units, roots, packages) = (raw.get("units").and_then(Value::as_array), raw.get("roots").and_then(Value::as_array), metadata.get("packages").and_then(Value::as_array));
    let count = |rows: Option<&Vec<Value>>| rows.map_or("no".to_owned(), |rows| rows.len().to_string());
    let (Some(units), Some(roots), Some(packages), true) = (units, roots, packages, raw.get("version") == Some(&json!(1))) else {
        return Err(format!("Complete original Cargo unit graph required (version {}, {} units, {} roots, {} packages)", raw.get("version").map_or("undefined".to_owned(), js), count(units), count(roots), count(packages)));
    };
    if units.is_empty() { return Err("The Cargo selection has no compilation units: a crate whose targets are only tests needs --tests (or --all-targets) for check and build".into()); }
    let root = metadata.get("workspace_root").and_then(Value::as_str).filter(|root| Path::new(root).is_absolute() && root.chars().count() <= 256).ok_or("Original Cargo metadata workspace root required")?;
    let mut owners: HashMap<&str, &Object> = HashMap::new();
    for owner in packages {
        let owner = object(owner)?;
        let text = |key: &str| owner.get(key).and_then(Value::as_str);
        let (Some(id), Some(_), Some(_), Some(_)) = (text("id"), text("name"), text("version"), text("manifest_path")) else { return Err("Original Cargo package facts required".into()) };
        if !matches!(owner.get("source"), Some(Value::Null) | Some(Value::String(_))) { return Err("Original Cargo package facts required".into()); }
        owners.insert(id, owner);
    }
    let rows: Vec<&Object> = units.iter().map(object).collect::<Result<_, _>>()?;
    let kinds: Vec<&'static str> = rows.iter().map(|row| unit_kind(&Value::Object((*row).clone()))).collect::<Result<_, _>>()?;
    let mut deps: Vec<Vec<usize>> = Vec::new();
    for row in &rows {
        let list = row.get("dependencies").and_then(Value::as_array).ok_or("Original Cargo dependency units required")?;
        deps.push(list.iter().map(|edge| Ok(object(edge)?.get("index").and_then(Value::as_u64).map_or(usize::MAX, |index| index as usize))).collect::<Result<_, String>>()?);
    }
    let roles = roles_of(&kinds, &deps, roots)?;
    let workspace = resolve(workspace_root);
    let mut variants: HashMap<String, u64> = HashMap::new();
    let mut ids: Vec<String> = Vec::new();
    for (index, unit) in rows.iter().enumerate() {
        let unit_value = Value::Object((*unit).clone());
        let package = unit.get("pkg_id").and_then(Value::as_str).unwrap_or("");
        let owner = owners.get(package).ok_or_else(|| format!("Missing Cargo package producer: {package}"))?;
        let manifest = resolve(owner["manifest_path"].as_str().unwrap_or(""));
        let distance = relative(&workspace, &manifest);
        let name = owner["name"].as_str().unwrap_or("");
        let source = match owner["source"].as_str() { Some(source) => source.to_owned(), None if outside(&distance) => name.to_owned(), None => distance.replace('\\', "/") };
        let target = object(&unit["target"])?;
        let mut features = strings(&unit["features"])?;
        features.sort();
        let facts = json!({"package":name,"version":owner["version"],"source":source,"target":{"name":target["name"],"entry":relative(manifest.parent().unwrap_or(Path::new("")), &resolve(target["src_path"].as_str().unwrap_or(""))).replace('\\', "/"),"kind":unit_kind(&unit_value)?,"edition":target["edition"]},"platform":unit["platform"],"operation":unit["mode"],"profile":unit["profile"],"features":features,"roles":roles[index]});
        let serialized = digest(&facts);
        let variant = *variants.get(&serialized).unwrap_or(&0);
        variants.insert(serialized.clone(), variant + 1);
        let mut with_variant = facts.clone();
        with_variant["variant"] = json!(variant);
        let prefix: String = name.chars().map(|character| if character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_' || character == '-' { character } else { '-' }).take(40).collect();
        ids.push(format!("{prefix}-{}", &(if variant > 0 { digest(&with_variant) } else { serialized })[..20]));
    }
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() { return Err("Duplicate Cargo compilation unit identity".into()); }
    let mut out: Vec<Value> = Vec::new();
    for (index, unit) in rows.iter().enumerate() {
        let unit_value = Value::Object((*unit).clone());
        let owner = owners[unit["pkg_id"].as_str().unwrap_or("")];
        let (target, profile) = (object(&unit["target"])?, object(&unit["profile"])?);
        let operation = unit["mode"].as_str().unwrap_or("");
        let platform = unit.get("platform").cloned().unwrap_or(Value::Null);
        if !["build", "check", "test", "doc", "doctest", "run-custom-build"].contains(&operation) || target.get("name").and_then(Value::as_str).is_none() || target.get("src_path").and_then(Value::as_str).is_none() || !(platform.is_null() || platform.is_string()) || profile.get("name").and_then(Value::as_str).is_none() { return Err("Closed Cargo unit operation facts required".into()); }
        let kind = unit_kind(&unit_value)?;
        let types = strings(&target["crate_types"])?;
        let supported = kind == "library" && operation == "build" && types.len() == 1 && ["lib", "rlib"].contains(&types[0].as_str());
        let manifest = resolve(owner["manifest_path"].as_str().unwrap_or(""));
        let distance = relative(&workspace, &manifest);
        let source = owner["source"].as_str();
        let provenance = if source.is_some_and(|text| text.starts_with("registry+")) { "registry" } else if source.is_some_and(|text| text.starts_with("git+")) { "git" } else if distance.starts_with(&format!("..{}", std::path::MAIN_SEPARATOR)) || Path::new(&distance).is_absolute() { "external-path" } else { "workspace" };
        if !PROFILE.is_valid_json(&Value::Object(profile.clone()).to_string()) { return Err("Complete observed Cargo compiler profile required".into()); }
        let mut features = strings(&unit["features"])?;
        features.sort();
        let mut dependencies: Vec<Value> = Vec::new();
        for edge in unit["dependencies"].as_array().ok_or("Original Cargo dependency units required")? {
            let edge = object(edge)?;
            let (Some(name), Some(public), Some(noprelude), Some(target)) = (edge.get("extern_crate_name").and_then(Value::as_str).filter(|name| !name.is_empty()), edge.get("public").and_then(Value::as_bool), edge.get("noprelude").and_then(Value::as_bool), edge.get("index").and_then(Value::as_u64).and_then(|index| ids.get(index as usize))) else { return Err("Complete Cargo dependency artifact edge required".into()) };
            dependencies.push(json!({"unit":target,"externName":name,"public":public,"noprelude":noprelude}));
        }
        dependencies.sort_by(|left, right| locale_cmp(left["unit"].as_str().unwrap_or(""), right["unit"].as_str().unwrap_or("")));
        let mut unique: Vec<Value> = Vec::new();
        for edge in dependencies { if !unique.contains(&edge) { unique.push(edge); } }
        let planning = digest(&Value::Object({ let mut copy = (*unit).clone(); copy.insert("dependencies".into(), Value::Array(edges(&unit_value, &ids)?)); copy }));
        out.push(json!({
            "id": ids[index], "packageId": unit["pkg_id"], "packageName": owner["name"], "packageVersion": owner["version"], "edition": target["edition"],
            "manifest": manifest.to_string_lossy(), "sourceRoot": owner["source"],
            "provenance": {"kind": provenance, "identity": owner["source"].as_str().map_or_else(|| distance.replace('\\', "/"), str::to_owned)},
            "sourceInputs": [], "compilerCfg": null, "compiler": null, "entry": resolve(target["src_path"].as_str().unwrap_or("")).to_string_lossy(),
            "name": target["name"], "kind": kind, "operation": operation, "platform": platform, "roles": roles[index],
            "profileName": profile["name"], "compilerProfile": profile, "profileDigest": digest(&unit["profile"]), "compilationDigest": planning, "planningDigest": planning,
            "compilerEnvironment": null, "configurationDigest": null, "compilerFlags": [], "compilerArguments": compiler_arguments(&unit_value)?, "features": features,
            "dependencies": unique,
            "boundary": owner.get("metadata").and_then(|meta| meta.get("semio")).and_then(|semio| semio.get("rust-source-boundary")).cloned().unwrap_or(Value::Null),
            "support": {"kind": if supported { "supported" } else { "unsupported" }, "reason": if supported { Value::Null } else { json!(format!("Compiler adapter not authored for {kind}:{operation}")) }},
        }));
    }
    out.sort_by(|left, right| locale_cmp(left["id"].as_str().unwrap_or(""), right["id"].as_str().unwrap_or("")));
    let mut root_ids: Vec<&String> = roots.iter().map(|index| index.as_u64().and_then(|index| ids.get(index as usize)).ok_or("Missing Cargo compilation unit")).collect::<Result<_, _>>()?;
    root_ids.sort();
    Ok(json!({"version": 1, "workspaceRoot": resolve(root).to_string_lossy(), "units": out, "roots": root_ids}))
}

/// 🧭 Projects Cargo run to its exact binary build without forwarding runtime arguments into planning.
pub fn project_planning_arguments(args: &[String], metadata: &Value) -> Result<Vec<String>, String> {
    let policy = constant("Projection");
    let limit = |name: &str| CARGO_PROTOCOL[name].as_u64().expect("cargo invocation limit") as usize;
    if args.is_empty() || args.len() > limit("maximumInvocationArguments") || args.iter().any(|arg| arg.len() > limit("maximumArgumentBytes") || arg.contains('\0')) { return Err("Closed compiler planning projection required".into()); }
    if args[0] != policy["execution"].as_str().unwrap_or("") { return Ok(args.to_vec()); }
    let mut selected = args[..args.iter().position(|arg| arg == "--").unwrap_or(args.len())].to_vec();
    selected[0] = policy["planning"].as_str().unwrap_or("").to_owned();
    if selected.iter().any(|arg| arg == "--bin" || arg.starts_with("--bin=") || arg == "--example" || arg.starts_with("--example=")) { return Ok(selected); }
    let rows = metadata.get("packages").and_then(Value::as_array).filter(|rows| rows.len() <= 65536).ok_or("Actual Cargo default binary metadata required")?;
    let mut packages: Vec<String> = Vec::new();
    let mut index = 1;
    while index < selected.len() {
        let arg = selected[index].as_str();
        if arg == "-p" || arg == "--package" { index += 1; packages.push(selected.get(index).ok_or("Actual Cargo package selector required")?.clone()); }
        else if let Some(name) = arg.strip_prefix("--package=") { packages.push(name.to_owned()); }
        else if let Some(name) = arg.strip_prefix("-p").filter(|name| !name.is_empty()) { packages.push(name.to_owned()); }
        index += 1;
    }
    let root = metadata.get("resolve").and_then(|resolve| resolve.get("root")).and_then(Value::as_str);
    let members: Vec<&str> = metadata.get("workspace_default_members").and_then(Value::as_array).map(|rows| rows.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let owners: Vec<&Value> = rows.iter().filter(|row| if !packages.is_empty() { packages.iter().any(|name| row["name"] == json!(name)) } else if let Some(root) = root { row["id"] == json!(root) } else { row["id"].as_str().is_some_and(|id| members.contains(&id)) }).collect();
    if owners.len() != 1 || packages.len() > 1 { return Err("Cargo run planning requires one actual selected package".into()); }
    let targets = owners[0]["targets"].as_array().ok_or("Actual Cargo binary targets required")?;
    let binaries: Vec<&Value> = targets.iter().filter(|target| target["kind"].as_array().is_some_and(|kinds| kinds.contains(&json!("bin")))).collect();
    let binary = match owners[0]["default_run"].as_str().filter(|name| !name.is_empty()) { Some(name) => binaries.iter().find(|target| target["name"] == json!(name)).copied(), None if binaries.len() == 1 => Some(binaries[0]), None => None };
    let name = binary.and_then(|target| target["name"].as_str()).filter(|name| !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')).ok_or("Cargo run default binary is ambiguous or unsupported")?;
    selected.extend(["--bin".to_owned(), name.to_owned()]);
    Ok(selected)
}

fn cfg_tokens(text: &str) -> Result<Vec<String>, String> {
    let (mut tokens, characters): (Vec<String>, Vec<char>) = (Vec::new(), text.chars().collect());
    let mut at = 0;
    while at < characters.len() {
        let character = characters[at];
        if character.is_whitespace() { at += 1; }
        else if "(),=".contains(character) { tokens.push(character.to_string()); at += 1; }
        else if character == '"' {
            let mut value = String::from("\"");
            at += 1;
            while at < characters.len() && characters[at] != '"' {
                if characters[at] == '\\' { at += 1; value.push(match characters.get(at) { Some('n') => '\n', Some('t') => '\t', Some('r') => '\r', Some('0') => '\0', Some(other) => *other, None => return Err("source.cfg-equality-invalid".into()) }); } else { value.push(characters[at]); }
                at += 1;
            }
            if at >= characters.len() { return Err("source.cfg-unbalanced".into()); }
            at += 1;
            tokens.push(value);
        } else if character.is_alphanumeric() || character == '_' || character == '#' {
            let start = at;
            while at < characters.len() && (characters[at].is_alphanumeric() || characters[at] == '_' || characters[at] == '#') { at += 1; }
            tokens.push(characters[start..at].iter().collect());
        } else { return Err("source.cfg-identifier-required".into()); }
    }
    Ok(tokens)
}

/// 🎛 Evaluates one Rust conditional predicate against the complete compiler cfg snapshot.
pub fn cfg_matches(source: &str, cfg: &[String]) -> Result<bool, String> {
    let tokens = cfg_tokens(source)?;
    let known: HashSet<&str> = cfg.iter().map(String::as_str).collect();
    let mut pairs: HashMap<usize, usize> = HashMap::new();
    let mut stack: Vec<usize> = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token == "(" { stack.push(index); } else if token == ")" { pairs.insert(stack.pop().ok_or("source.cfg-unbalanced")?, index); }
    }
    if !stack.is_empty() { return Err("source.cfg-unbalanced".into()); }
    let word = |token: &str| token.chars().next().is_some_and(|first| first.is_alphabetic() || first == '_');
    fn evaluate(tokens: &[String], pairs: &HashMap<usize, usize>, known: &HashSet<&str>, start: usize, end: usize, word: &dyn Fn(&str) -> bool) -> Result<bool, String> {
        let head = tokens.get(start).filter(|token| word(token)).ok_or("source.cfg-identifier-required")?;
        if tokens.get(start + 1).map(String::as_str) == Some("(") {
            let close = *pairs.get(&(start + 1)).ok_or("source.cfg-predicate-invalid")?;
            if close + 1 != end || !["all", "any", "not"].contains(&head.as_str()) { return Err("source.cfg-predicate-invalid".into()); }
            let (mut values, mut from, mut at) = (Vec::new(), start + 2, start + 2);
            while at < close {
                if tokens[at] == "," { if from < at { values.push(evaluate(tokens, pairs, known, from, at, word)?); } from = at + 1; at += 1; }
                else if let Some(shut) = pairs.get(&at) { at = shut + 1; } else { at += 1; }
            }
            if from < close { values.push(evaluate(tokens, pairs, known, from, close, word)?); }
            if head == "not" && values.len() != 1 { return Err("source.cfg-not-arity".into()); }
            return Ok(match head.as_str() { "all" => values.iter().all(|value| *value), "any" => values.iter().any(|value| *value), _ => !values[0] });
        }
        if end == start + 1 { return if head == "feature" { Err("source.cfg-feature-value-required".into()) } else { Ok(known.contains(head.as_str())) }; }
        let value = tokens.get(start + 2).and_then(|token| token.strip_prefix('"'));
        match (end == start + 3, tokens.get(start + 1).map(String::as_str), value) {
            (true, Some("="), Some(value)) => Ok(known.contains(format!("{head}={value}").as_str())),
            _ => Err("source.cfg-equality-invalid".into()),
        }
    }
    evaluate(&tokens, &pairs, &known, 0, tokens.len(), &word)
}

/// 🎯 Selects Cargo's effective flag precedence from actual merged configuration and compiler predicates.
pub fn effective_rust_flags(configuration: &Json, environment: &BTreeMap<String, String>, target: &str, cfg: &[String]) -> Result<Vec<String>, String> {
    let flags = |value: Option<&Json>| -> Result<Vec<String>, String> {
        match value {
            None => Ok(Vec::new()),
            Some(Json::Str(text)) => Ok(text.split_whitespace().map(str::to_owned).collect()),
            Some(Json::Arr(items)) => items.iter().map(|item| item.as_str().map(str::to_owned)).collect::<Option<_>>().ok_or_else(|| "Closed effective Cargo rustflags required".to_owned()),
            Some(_) => Err("Closed effective Cargo rustflags required".into()),
        }
    };
    if let Some(encoded) = environment.get("CARGO_ENCODED_RUSTFLAGS") { return Ok(if encoded.is_empty() { Vec::new() } else { encoded.split('\x1f').map(str::to_owned).collect() }); }
    if let Some(plain) = environment.get("RUSTFLAGS") { return flags(Some(&Json::Str(plain.clone()))); }
    let mut matched: Vec<Vec<String>> = Vec::new();
    for (name, row) in configuration.get("target").map_or(&[][..], Json::entries) {
        if !matches!(row, Json::Obj(_)) { return Err("Closed Cargo target flag configuration required".into()); }
        let selected = name == target || name.strip_prefix("cfg(").and_then(|rest| rest.strip_suffix(')')).map(|inner| cfg_matches(inner, cfg)).transpose()?.unwrap_or(false);
        if selected && row.get("rustflags").is_some() { matched.push(flags(row.get("rustflags"))?); }
    }
    if matched.len() > 1 { return Err("Multiple matching Cargo rustflag target order requires compiler planning evidence".into()); }
    match matched.pop() { Some(row) => Ok(row), None => flags(configuration.get("build").and_then(|build| build.get("rustflags"))) }
}

/// 🌱 Projects Cargo's effective resolved package values into the compiler's explicit environment.
/// @see https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates
pub fn package_compile_environment(owner: &Value, target: &str, primary: bool, cargo: &str) -> Result<Value, String> {
    let refused = || "Complete actual Cargo package environment facts required".to_owned();
    let version = owner["version"].as_str().ok_or_else(refused)?;
    let (core, build) = version.split_once('+').map_or((version, None), |(core, build)| (core, Some(build)));
    let (numbers, pre) = core.split_once('-').map_or((core, None), |(numbers, pre)| (numbers, Some(pre)));
    let parts: Vec<&str> = numbers.split('.').collect();
    let number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()) && (part == "0" || !part.starts_with('0'));
    let label = |text: Option<&str>| text.is_none_or(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-'));
    let manifest = owner["manifest_path"].as_str().filter(|path| Path::new(path).is_absolute()).ok_or_else(refused)?;
    let authors: Vec<&str> = owner["authors"].as_array().and_then(|rows| rows.iter().map(Value::as_str).collect()).ok_or_else(refused)?;
    if parts.len() != 3 || !parts.iter().all(|part| number(part)) || !label(pre) || !label(build) || owner["name"].as_str().is_none() || target.is_empty() || cargo.is_empty() { return Err(refused()); }
    let optional = |name: &str| -> Result<String, String> { match &owner[name] { Value::Null => Ok(String::new()), Value::String(text) => Ok(text.clone()), _ => Err(format!("Complete Cargo package field required: {name}")) } };
    Ok(json!({
        "CARGO": cargo, "CARGO_MANIFEST_DIR": Path::new(manifest).parent().map_or(String::new(), |parent| parent.to_string_lossy().into_owned()), "CARGO_MANIFEST_PATH": manifest,
        "CARGO_PKG_VERSION": version, "CARGO_PKG_VERSION_MAJOR": parts[0], "CARGO_PKG_VERSION_MINOR": parts[1], "CARGO_PKG_VERSION_PATCH": parts[2], "CARGO_PKG_VERSION_PRE": pre.unwrap_or(""),
        "CARGO_PKG_AUTHORS": authors.join(":"), "CARGO_PKG_NAME": owner["name"], "CARGO_PKG_DESCRIPTION": optional("description")?, "CARGO_PKG_HOMEPAGE": optional("homepage")?,
        "CARGO_PKG_REPOSITORY": optional("repository")?, "CARGO_PKG_LICENSE": optional("license")?, "CARGO_PKG_LICENSE_FILE": optional("license_file")?, "CARGO_PKG_RUST_VERSION": optional("rust_version")?,
        "CARGO_PKG_README": optional("readme")?, "CARGO_CRATE_NAME": target.replace('-', "_"), "CARGO_BIN_NAME": null, "OUT_DIR": null, "CARGO_PRIMARY_PACKAGE": if primary { json!("1") } else { Value::Null }, "CARGO_TARGET_TMPDIR": null,
    }))
}

/// 🔧 The compiler a plan is made for.
pub struct Compiler { pub program: String, pub digest: String, pub host_triple: String, pub cargo_program: String }

/// 🔌 What planning needs from the machine: Cargo and rustc children, the lock and the sources of foreign crates.
pub trait Port {
    fn capture(&self, args: &[String]) -> Result<String, String>;
    fn cfg(&self, target: Option<&str>) -> Result<Vec<String>, String>;
    fn compiler(&self) -> Result<Compiler, String>;
    fn source_inputs(&self, manifest: &str) -> Result<Vec<Value>, String>;
    /// 🔒 Settles `Cargo.lock` before locked planning; `force` re-resolves after a stale failure. `Ok(false)` means there is no lock to settle. The lock lane owns the real implementation.
    fn lock(&self, _force: bool) -> Result<bool, String> { Ok(true) }
}

/// 📐 One planning request: the Cargo arguments and the environment the units compile under.
pub struct Request<'a> { pub workspace_root: &'a str, pub args: &'a [String], pub environment: &'a BTreeMap<String, String> }

/// ⏺ The graph and the resolved metadata it was planned from.
pub struct Plan { pub graph: Value, pub metadata: Value }

fn parse(text: &str) -> Result<Value, String> { serde_json::from_str(text).map_err(|error| format!("Cargo planning output is not JSON: {error}")) }

fn stale(error: &str) -> bool { error.contains("cannot update the lock file") || error.contains("needs to be updated but --locked was passed") }

/// ⏺ Plans the exact selected Cargo invocation without dispatching its compiler or test bodies.
pub fn plan(request: &Request<'_>, port: &dyn Port) -> Result<Plan, String> {
    if !["build", "rustc", "check", "run", "clippy", "test", "bench", "doc"].contains(&request.args.first().map_or("", String::as_str)) { return Err("Closed original Cargo planning request required".into()); }
    let boundary = request.args.iter().position(|arg| arg == "--");
    let head = request.args[..boundary.unwrap_or(request.args.len())].to_vec();
    let mut metadata = ["metadata", "--format-version=1", "--locked", "--offline"].map(str::to_owned).to_vec();
    let mut configure = ["-Zunstable-options", "config", "get", "--format=json"].map(str::to_owned).to_vec();
    let mut index = 1;
    while index < head.len() {
        let arg = head[index].clone();
        if ["--manifest-path", "--features", "--config"].contains(&arg.as_str()) {
            index += 1;
            let value = head.get(index).ok_or("Missing original Cargo planning selector")?.clone();
            metadata.extend([arg.clone(), value.clone()]);
            if arg == "--config" { configure.extend([arg, value]); }
        } else if ["--all-features", "--no-default-features"].contains(&arg.as_str()) || ["--manifest-path=", "--features=", "--config="].iter().any(|prefix| arg.starts_with(prefix)) {
            metadata.push(arg.clone());
            if arg.starts_with("--config=") { configure.push(arg); }
        }
        index += 1;
    }
    let configuration = Json::parse(&port.capture(&configure)?).filter(|value| matches!(value, Json::Obj(_))).ok_or("Complete effective Cargo configuration required")?;
    let configuration_digest = sha256_hex(configuration.compact().as_bytes());
    let unstable = configuration.get("unstable");
    if configuration.get("host").is_some_and(|host| !host.is_null()) || ["host-config", "target-applies-to-host"].iter().any(|name| unstable.and_then(|row| row.get(name)).is_some_and(|flag| !matches!(flag, Json::Null | Json::Bool(false)))) { return Err("Effective Cargo host configuration adapter unavailable".into()); }
    if configuration.get("resolver").and_then(|row| row.get("lockfile-path")).is_some() { return Err("Cargo resolver lock selection belongs to original compiler admission".into()); }
    port.lock(false)?;
    let locked = |run: &dyn Fn() -> Result<String, String>| -> Result<String, String> {
        match run() { Ok(text) => Ok(text), Err(error) if stale(&error) && port.lock(true)? => run(), Err(error) => Err(error) }
    };
    let facts = parse(&locked(&|| port.capture(&metadata))?)?;
    let mut projected = project_planning_arguments(request.args, &facts)?;
    let forwarded = projected.iter().position(|arg| arg == "--").map(|at| projected.split_off(at)).unwrap_or_default();
    for flag in ["--locked", "--offline", "--unit-graph"] { if !projected.iter().any(|arg| arg == flag) { projected.push(flag.to_owned()); } }
    projected.push("-Zunstable-options".into());
    projected.extend(forwarded);
    let compile = projected;
    let explicit_target = compile.iter().any(|arg| arg == "--target" || arg.starts_with("--target="));
    let tail: Vec<String> = boundary.map_or_else(Vec::new, |at| request.args[at + 1..].to_vec());
    let units = parse(&locked(&|| port.capture(&compile))?)?;
    let mut graph = read_graph(&units, &facts, request.workspace_root)?;
    let compiler = port.compiler()?;
    if compiler.host_triple.is_empty() || !compiler.host_triple.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_' || byte == b'-') { return Err("Original compiler host triple required".into()); }
    let (mut baselines, mut observed): (HashMap<String, Vec<String>>, HashMap<String, Vec<Value>>) = (HashMap::new(), HashMap::new());
    let roots: Vec<String> = graph["roots"].as_array().map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_owned)).collect()).unwrap_or_default();
    for unit in graph["units"].as_array_mut().ok_or("Complete graph required")? {
        let owner = facts["packages"].as_array().and_then(|rows| rows.iter().find(|row| row["id"] == unit["packageId"])).ok_or("Actual Cargo environment owner required")?;
        let primary = unit["id"].as_str().is_some_and(|id| roots.iter().any(|root| root == id));
        let mut environment = package_compile_environment(owner, unit["name"].as_str().unwrap_or(""), primary, &compiler.cargo_program)?;
        for name in ["PATH", "SystemRoot", "WINDIR", "PATHEXT", "RUSTUP_HOME", "RUSTC_BOOTSTRAP", "RUST_MIN_STACK", "SEMIO_BUILD_MODE"] { environment[name] = request.environment.get(name).map_or(Value::Null, |value| json!(value)); }
        unit["compiler"] = json!({"program": compiler.program, "digest": compiler.digest, "hostTriple": compiler.host_triple});
        unit["compilerEnvironment"] = environment;
        unit["configurationDigest"] = json!(configuration_digest);
        let platform = unit["platform"].as_str().map(str::to_owned);
        let key = platform.clone().unwrap_or_else(|| compiler.host_triple.clone());
        if !baselines.contains_key(&key) { baselines.insert(key.clone(), port.cfg(platform.as_deref())?); }
        let host_only = explicit_target && unit["roles"] == json!(["host"]);
        let mut flags = if host_only { Vec::new() } else { effective_rust_flags(&configuration, request.environment, &key, &baselines[&key])? };
        if boundary.is_some() && compile[0] == "rustc" && primary { flags.extend(tail.clone()); }
        unit["compilerFlags"] = json!(flags);
        if unit["provenance"]["kind"] != json!("workspace") {
            let package = unit["packageId"].as_str().unwrap_or("").to_owned();
            if !observed.contains_key(&package) { observed.insert(package.clone(), port.source_inputs(unit["manifest"].as_str().unwrap_or(""))?); }
            unit["sourceInputs"] = json!(observed[&package]);
        }
    }
    Ok(Plan { graph, metadata: facts })
}

/// 🧾 Inventories every file of one foreign crate directory with its sha-256 and size; a symlink refuses the walk.
pub fn foreign_source_inventory(root: &Path) -> Result<Vec<Value>, String> {
    fn walk(directory: &Path, out: &mut Vec<Value>) -> Result<(), String> {
        for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
            let entry = entry.map_err(|error| error.to_string())?;
            let (path, kind) = (entry.path(), entry.file_type().map_err(|error| error.to_string())?);
            if [".git", "target", "node_modules", "dist", "🗑️generated"].contains(&entry.file_name().to_string_lossy().as_ref()) { continue; }
            if kind.is_symlink() { return Err("Foreign Cargo Source symlink cannot qualify immutable input".into()); }
            if kind.is_dir() { walk(&path, out)?; } else if kind.is_file() {
                let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
                out.push(json!({"path": path.to_string_lossy(), "digest": sha256_hex(&bytes), "bytes": bytes.len()}));
                if out.len() > 65536 { return Err("Foreign Cargo Source input inventory limit exceeded".into()); }
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, &mut out)?;
    out.sort_by(|left, right| locale_cmp(left["path"].as_str().unwrap_or(""), right["path"].as_str().unwrap_or("")));
    Ok(out)
}
