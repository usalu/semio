//! 📝️ Derives cargo-nextest scope configurations and the canonical test aggregate, and validates dependency-update manifest ownership.
//! Port of the TypeScript twin `🟦️.ts`; the aggregate derivation is the Rust one beside the suite tables.
//! @see https://nexte.st/docs/configuration/
//! @see ../../../🗂️suites/🧮️aggregate/🦀️.rs

use semio_framework_io_ordered_json::Json;
use semio_framework_repo_command_context::Context;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use semio_framework_repo_suites_aggregate as aggregate;

const NEXTEST: &str = ".config/nextest.toml";
const NEXTEST_SCOPES: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🧫️fixtures/⏱️process-budgets/native-profile.json";
const OVERRIDES: &str = "[[profile.quick.overrides]]";

type Failure = String;

fn read(root: &Path, relative: &str) -> Result<String, Failure> { std::fs::read_to_string(root.join(relative)).map_err(|error| format!("{relative}: {error}")) }

fn normalize(text: &str) -> String { text.replace("\r\n", "\n") }

/// 📚️ The workspaces that own a cargo-nextest scope file besides the root one.
pub fn nextest_scopes(root: &Path) -> Result<Vec<String>, Failure> {
    let document: Value = serde_json::from_str(&read(root, NEXTEST_SCOPES)?).map_err(|error| format!("{NEXTEST_SCOPES}: {error}"))?;
    Ok(document["workspaces"].as_array().into_iter().flatten().filter_map(|row| row["directory"].as_str()).filter(|directory| *directory != ".").map(str::to_owned).collect())
}

fn first_overrides(text: &str) -> Option<usize> {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_end_matches(['\n', '\r']).starts_with(OVERRIDES) { return Some(offset); }
        offset += line.len();
    }
    None
}

/// 🧮️ A scope file is the root file followed by the scope's own `[[profile.quick.overrides]]` tables.
pub fn derive_nextest(root_text: &str, scope: &str) -> String {
    let (root_text, own) = (normalize(root_text), normalize(scope));
    let base = root_text.trim_end();
    let from = if own.starts_with(base) { base.len() } else { 0 };
    match first_overrides(&own[from..]) {
        None => format!("{base}\n"),
        Some(first) => format!("{base}\n\n{}\n", own[from + first..].trim_end()),
    }
}

fn nextest_problems(root: &Path, context: &Context<'_>) -> Result<Vec<String>, Failure> {
    let base = read(root, NEXTEST)?;
    let mut problems = Vec::new();
    for scope in nextest_scopes(root)? {
        let path = format!("{scope}/{NEXTEST}");
        let own = read(root, &path)?;
        if normalize(&own) != derive_nextest(&base, &own) {
            problems.push(context.say(format!("{path} must be {NEXTEST} followed by its own {OVERRIDES} tables"), format!("{path} muss {NEXTEST} gefolgt von den eigenen {OVERRIDES}-Tabellen sein")));
        }
    }
    Ok(problems)
}

fn has_yaml(directory: &Path) -> bool {
    std::fs::read_dir(directory).is_ok_and(|entries| entries.flatten().any(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()) && entry.file_name().to_string_lossy().rsplit_once('.').is_some_and(|(_, extension)| extension == "yml" || extension == "yaml")))
}

fn has_file(path: PathBuf) -> bool { std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file()) }

fn manifest(ecosystem: &str, folder: &Path, root: &Path) -> Option<bool> {
    Some(match ecosystem {
        "bun" => folder.join("package.json").exists(),
        "cargo" => folder.join("Cargo.toml").exists(),
        "gomod" => folder.join("go.mod").exists(),
        "uv" => folder.join("pyproject.toml").exists(),
        "nuget" => std::fs::read_dir(folder).is_ok_and(|entries| entries.flatten().any(|entry| entry.file_name().to_string_lossy().ends_with(".csproj"))),
        "github-actions" if folder == root => ["action.yml", "action.yaml"].iter().any(|name| has_file(folder.join(name))) || has_yaml(&folder.join(".github").join("workflows")),
        "github-actions" => has_yaml(folder),
        _ => return None,
    })
}

fn glob_directories(root: &Path, segments: &[&str], prefix: &str, found: &mut Vec<String>) {
    let Some((segment, rest)) = segments.split_first() else { found.push(prefix.to_owned()); return };
    let join = |name: &str| if prefix.is_empty() { name.to_owned() } else { format!("{prefix}/{name}") };
    if !segment.contains('*') {
        let next = join(segment);
        if root.join(&next).exists() { glob_directories(root, rest, &next, found); }
        return;
    }
    let (head, tail) = segment.split_once('*').unwrap_or((segment, ""));
    let Ok(entries) = std::fs::read_dir(root.join(prefix)) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let fits = name.len() >= head.len() + tail.len() && name.starts_with(head) && name.ends_with(tail) && !name.starts_with('.');
        if fits && (rest.is_empty() || entry.path().is_dir()) { glob_directories(root, rest, &join(&name), found); }
    }
}

fn dependabot_directories(root: &Path, pattern: &str) -> Vec<String> {
    let relative = pattern.trim_start_matches('/');
    if !relative.contains('*') { return if root.join(relative).exists() { vec![relative.to_owned()] } else { Vec::new() }; }
    let mut found = Vec::new();
    glob_directories(root, &relative.split('/').collect::<Vec<_>>(), "", &mut found);
    found.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    found
}

pub(crate) fn dependabot_problems(root: &Path, context: &Context<'_>) -> Result<Vec<String>, Failure> {
    let document = semio_framework_repo_yaml::unmarshal(&read(root, ".github/dependabot.yml")?)?;
    let (mut problems, mut covered): (Vec<String>, BTreeMap<String, BTreeSet<String>>) = (Vec::new(), BTreeMap::new());
    let file = ".github/dependabot.yml";
    for update in document["updates"].as_array().ok_or_else(|| format!("{file}: updates must be an array"))? {
        let ecosystem = update["package-ecosystem"].as_str().unwrap_or_default();
        if manifest(ecosystem, root, root).is_none() { problems.push(context.say(format!("{file}: ecosystem {ecosystem} has no manifest rule"), format!("{file}: Ökosystem {ecosystem} hat keine Manifest-Regel"))); continue; }
        let listed = update["directories"].as_array().into_iter().flatten().chain(update.get("directory"));
        for pattern in listed.filter_map(Value::as_str) {
            let found = dependabot_directories(root, pattern);
            if found.is_empty() { problems.push(context.say(format!("{file}: {ecosystem} directory {pattern} does not exist"), format!("{file}: {ecosystem}-Verzeichnis {pattern} existiert nicht"))); }
            for directory in found {
                covered.entry(ecosystem.to_owned()).or_default().insert(directory.clone());
                if manifest(ecosystem, &root.join(&directory), root) == Some(false) { problems.push(context.say(format!("{file}: {ecosystem} directory {pattern} holds no manifest"), format!("{file}: {ecosystem}-Verzeichnis {pattern} enthält kein Manifest"))); }
            }
        }
    }
    for module in read(root, "go.work")?.lines().filter_map(|line| line.strip_prefix("\t./")).map(str::trim).filter(|module| !module.is_empty()) {
        if !covered.get("gomod").is_some_and(|directories| directories.contains(module)) { problems.push(context.say(format!("{file}: go.work module {module} has no gomod entry"), format!("{file}: go.work-Modul {module} hat keinen gomod-Eintrag"))); }
    }
    Ok(problems)
}

fn aggregate_sources(root: &Path) -> Result<(String, String, String), Failure> {
    Ok((read(root, aggregate::policy("manifest"))?, read(root, aggregate::policy("cacheTable"))?, read(root, aggregate::policy("buildTable"))?))
}

pub(crate) fn aggregate_problems(root: &Path, context: &Context<'_>) -> Vec<String> {
    let manifest = aggregate::policy("manifest");
    let sources = [manifest, aggregate::policy("cacheTable"), aggregate::policy("buildTable")].map(|path| std::fs::read_to_string(root.join(path)).map_err(|error| (path, error)));
    if let Some((path, error)) = sources.iter().find_map(|source| source.as_ref().err()) {
        let detail = if error.kind() == std::io::ErrorKind::NotFound { format!("Error: ENOENT: no such file or directory, open '{}'", root.join(path).display()) } else { format!("{path}: {error}") };
        return vec![detail];
    }
    let [Ok(project), Ok(cache), Ok(build)] = sources else { return Vec::new() };
    match aggregate::refusal(&project, &cache, &build, context.cancelled) {
        None => Vec::new(),
        Some(refusal) => vec![refusal.text().unwrap_or_else(|| context.say(format!("{manifest} or the suite tables it derives from are not valid JSON"), format!("{manifest} oder die Suite-Tabellen, aus denen es abgeleitet wird, sind kein gültiges JSON")))],
    }
}

/// 🎯️ The target the canonical test aggregate is declared under.
pub(crate) fn aggregate_target() -> &'static str { aggregate::policy("target") }

/// 🔎️ Every drift between checked-in configuration and its canonical source; empty when all of it is derived.
pub fn check(root: &Path, context: &Context<'_>) -> Result<Vec<String>, Failure> {
    let mut problems = nextest_problems(root, context)?;
    problems.extend(dependabot_problems(root, context)?);
    problems.extend(aggregate_problems(root, context));
    Ok(problems)
}

fn ordered(value: &Value) -> Json {
    let declared = |key: &str| Json::arr(value[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(Json::str));
    Json::obj().with("executor", Json::str("repo:noop")).with("cache", Json::Bool(false)).with("dependsOn", declared("dependsOn")).with("inputs", declared("inputs")).with("outputs", Json::arr([]))
        .with("metadata", Json::obj().with("semio", Json::obj().with("cache", Json::obj().with("version", Json::Int(1)).with("class", Json::str("aggregate")).with("reason", Json::str("orders-prerequisites"))).with("arguments", Json::obj().with("maximum", Json::Int(0)))))
}

fn replace_target(project: &mut Json, name: &str, declaration: Json) -> Result<(), Failure> {
    let Json::Obj(rows) = project else { return Err("project manifest must be an object".into()) };
    let Some((_, Json::Obj(targets))) = rows.iter_mut().find(|row| row.0 == "targets") else { return Err("project manifest has no targets".into()) };
    match targets.iter_mut().find(|row| row.0 == name) { Some(row) => row.1 = declaration, None => targets.push((name.to_owned(), declaration)) }
    Ok(())
}

fn write_if_changed(root: &Path, path: &str, next: &str, changed: &mut Vec<String>) -> Result<(), Failure> {
    if normalize(&read(root, path)?) == normalize(next) { return Ok(()); }
    std::fs::write(root.join(path), next).map_err(|error| format!("{path}: {error}"))?;
    changed.push(path.to_owned());
    Ok(())
}

/// ✍️ Rewrites each derived owner from its current source declaration and returns the changed paths.
pub fn write(root: &Path, context: &Context<'_>) -> Result<Vec<String>, Failure> {
    let mut changed = Vec::new();
    let base = read(root, NEXTEST)?;
    for scope in nextest_scopes(root)? {
        if context.stopped() { return Err("cancelled".into()); }
        let path = format!("{scope}/{NEXTEST}");
        let next = derive_nextest(&base, &read(root, &path)?);
        write_if_changed(root, &path, &next, &mut changed)?;
    }
    let (source, cache, build) = aggregate_sources(root)?;
    let declaration = aggregate::derive(&source, &cache, &build, context.cancelled).ok_or_else(|| context.say("the canonical test aggregate cannot be derived from the suite tables", "das kanonische Test-Aggregat lässt sich nicht aus den Suite-Tabellen ableiten"))?;
    let mut project = Json::parse(&source).ok_or_else(|| format!("{} is not valid JSON", aggregate::policy("manifest")))?;
    replace_target(&mut project, aggregate::policy("target"), ordered(&declaration))?;
    write_if_changed(root, aggregate::policy("manifest"), &format!("{}\n", project.pretty()), &mut changed)?;
    Ok(changed)
}
