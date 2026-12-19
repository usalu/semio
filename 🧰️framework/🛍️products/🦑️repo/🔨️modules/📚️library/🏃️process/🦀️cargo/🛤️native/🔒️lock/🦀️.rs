//! 🔒️ Keeps the `Cargo.lock` of a workspace current against its manifest set before a compile: a receipt of the manifest and lock digests spares every check while nothing changed, a stale lock is refreshed from the shared registry under a per-workspace try-lease, a duplicated package row is repaired, and a crate that cannot be resolved is refused in English and German.
//! @see ../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts
//! @see ../🧬️schema/lock.json

use semio_framework_repo_cargo_lanes::{bilingual, joined, normalize, resolve, utf16_cmp, write_atomic};
use semio_framework_hash::sha256_hex;
use semio_framework_toml_syntax::Value as Toml;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

#[path = "📥️registry/🦀️.rs"]
mod registry;
#[allow(dead_code)]
#[path = "../../../../../../../../🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/🦀️.rs"]
mod locked_arguments;
pub use registry::{ensure_registry, locked_archives, registry_missing, Registry};

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/lock.json")).expect("lock schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn strings(name: &str) -> Vec<&'static str> { policy()[name].as_array().expect("policy list").iter().filter_map(Value::as_str).collect() }
fn limit(name: &str) -> usize { policy()[name].as_u64().expect("policy number") as usize }
fn say(name: &str, values: &[(&str, String)]) -> (String, String) { bilingual(&SCHEMA["definitions"]["Messages"]["const"], name, values) }

/// 📜️ The policy of the lock ensure: the schema constants the TypeScript module reads from the same file.
pub fn marker_sources(name: &str) -> Vec<&'static str> { strings(name) }

fn file_digest(path: &Path) -> Option<String> { std::fs::read(path).ok().map(|bytes| sha256_hex(&bytes)) }

/// 🏁️ How an ensure ended: the receipt vouched for the lock or a probe proved it (`Current`), or the lock was brought up to date (`Refreshed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Current, Refreshed }

impl Outcome {
    /// 🏷️ The word the TypeScript module and the corpus use.
    pub fn name(self) -> &'static str { if self == Self::Current { "current" } else { "refreshed" } }
}

/// 📜️ One finished Cargo child of the refresh; `status` is `None` when a signal ended it.
#[derive(Clone, Debug, Default)]
pub struct Run { pub status: Option<i32>, pub stdout: String, pub stderr: String }

/// 🔓️ What a held per-workspace lease is: dropping it releases the lease.
pub type Hold = Box<dyn std::any::Any + Send>;

/// 🔌️ The only effects of the lock refresh: the caller's Cargo, its per-workspace try-lease, bounded waiting and reporting.
pub trait Port {
    /// ▶️ Runs Cargo with the arguments in the workspace of the caller.
    fn run(&self, args: &[String]) -> Run;
    /// 🚪️ Takes the lease `resource` only when it is free right now; never waits.
    fn try_hold(&self, resource: &str) -> Option<Hold>;
    /// ⏳️ Waits; `false` when the caller cancelled meanwhile.
    fn pause(&self, milliseconds: u64) -> bool;
    /// 📣️ Says one line.
    fn report(&self, line: &str);
    /// 📥️ Makes the Cargo home hold the locked registry crates of the workspace owning `manifest`; `None` when this port holds no home to fill.
    fn ensure_registry(&self, _manifest: &Path) -> Option<Result<usize, Failure>> { None }
}

/// 🧊️ Whether a failed offline resolution came from a cold Cargo home (an archive it cannot fetch or an index it does not hold) instead of a crate that does not exist; the markers of `coldRegistryMarker`.
pub fn cold_registry(output: &str) -> bool {
    let archive = output.find("failed to download `").is_some_and(|start| output[start..].contains("attempting to make an HTTP request, but --offline was specified"));
    archive || output.contains("no matching package named `")
}

/// 🧾️ What one ensure is asked: the workspace root, the selected manifest, where receipts live, the network grant and whether the check is forced or the explicit lock operation (`refresh`) may rewrite a stale lock.
pub struct Request<'a> { pub workspace_root: &'a Path, pub manifest: &'a Path, pub receipt_directory: Option<&'a Path>, pub offline: bool, pub force: bool, pub refresh: bool }

/// 🧾️ Bounded original streams of a failed resolution.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic { pub version: u8, pub status: Option<i32>, pub stderr: String, pub stdout: String, pub truncated: bool }

/// 🚫️ A lock refresh that cannot converge: the crate it could not resolve, the bounded streams and the refusal in both languages.
#[derive(Clone, Debug)]
pub struct Refused { pub crate_name: Option<String>, pub diagnostic: Diagnostic, pub en: String, pub de: String }

impl std::fmt::Display for Refused {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(formatter, "{} / {}", self.en, self.de) }
}

impl std::error::Error for Refused {}

/// 🛑️ Why an ensure did not finish.
#[derive(Debug)]
pub enum Failure { Refused(Box<Refused>), Cancelled }

fn bounded(value: &str, maximum_characters: usize, maximum_lines: usize) -> &str {
    let (mut end, mut characters, mut lines) = (0, 0, 0);
    for point in value.chars() {
        if characters == maximum_characters || lines == maximum_lines { break; }
        end += point.len_utf8();
        characters += 1;
        if point == '\n' { lines += 1; }
    }
    &value[..end]
}

fn marker_missing_crate(text: &str, prefix: &str, stop: impl Fn(char) -> bool, suffix: &str) -> Option<String> {
    let mut from = 0;
    while let Some(found) = text[from..].find(prefix) {
        let start = from + found + prefix.len();
        let length = text[start..].find(&stop).unwrap_or(text.len() - start);
        if length > 0 && text[start + length..].starts_with(suffix) { return Some(text[start..start + length].to_owned()); }
        from = start;
    }
    None
}

fn marker_missing_crate_open(text: &str, prefix: &str, stop: impl Fn(char) -> bool) -> Option<String> {
    let mut from = 0;
    while let Some(found) = text[from..].find(prefix) {
        let start = from + found + prefix.len();
        let length = text[start..].find(&stop).unwrap_or(text.len() - start);
        if length > 0 { return Some(text[start..start + length].to_owned()); }
        from = start;
    }
    None
}

fn line_breaks(character: char) -> bool { matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}') }

/// 🔐️ Whether a Cargo failure says its lockfile lags the manifests while `--locked` forbade the update.
pub fn stale_output(output: &str) -> bool {
    output.contains("cannot update the lock file")
        || output.contains("cannot create the lock file")
        || output.split(line_breaks).any(|line| line.find("lock file ").is_some_and(|at| line[at + "lock file ".len()..].contains(" needs to be updated")))
}

/// 🔎️ The crate a failed resolution could not find, `None` when the failure names none; the first marker of the policy that matches wins, each at its leftmost match.
pub fn missing_crate(output: &str) -> Option<String> {
    let tick = |character: char| character == '`';
    marker_missing_crate(output, "no matching package named `", tick, "` found")
        .or_else(|| marker_missing_crate_open(output, "failed to select a version for the requirement `", |character| tick(character) || character.is_whitespace() || character == '='))
        .or_else(|| marker_missing_crate(output, "failed to select a version for `", tick, "`"))
        .or_else(|| marker_missing_crate(output, "searched package name: `", tick, "`"))
        .or_else(|| marker_missing_crate(output, "failed to get `", tick, "` as a dependency"))
}

/// 🕳️ The manifest a path dependency points at when that file does not exist (OS error 2 or 3), else `None`: no network access cures such a failure.
pub fn missing_path_manifest(output: &str) -> Option<String> {
    const OPEN: &str = "failed to read `";
    let mut from = 0;
    while let Some(found) = output[from..].find(OPEN) {
        let start = from + found + OPEN.len();
        from = start;
        let Some(close) = output[start..].find(['`', '\n']).filter(|at| output[start + at..].starts_with('`')) else { continue };
        let name = &output[start..start + close];
        if name.len() <= "Cargo.toml".len() || !name.ends_with("Cargo.toml") { continue; }
        let rest = &output[start + close + 1..];
        let spaced = rest.trim_start();
        let Some(after) = spaced.strip_prefix("Caused by:").filter(|_| spaced.len() < rest.len()) else { continue };
        let body = after.trim_start();
        if body.len() == after.len() { continue; }
        let line = body.split('\n').next().unwrap_or("");
        if line.contains("(os error 2)") || line.contains("(os error 3)") { return Some(name.to_owned()); }
    }
    None
}

/// 🧾️ The receipt of one selected manifest inside the receipt directory: the digest of the JSON of the resolved workspace root and manifest.
pub fn receipt_path(directory: &Path, workspace_root: &Path, manifest: &Path) -> PathBuf {
    let text = serde_json::to_string(&[posix_native(&resolve(workspace_root)), posix_native(&resolve(manifest))]).expect("receipt key");
    directory.join(format!("{}{}", sha256_hex(text.as_bytes()), policy()["receiptSuffix"].as_str().expect("suffix")))
}

fn posix_native(path: &Path) -> String { path.to_string_lossy().into_owned() }

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Input { path: String, sha256: String }

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Receipt { version: u8, lock: Input, manifests: Vec<Input> }

fn hash_text(text: &str) -> bool { text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) }

fn input_closed(input: &Input) -> bool { (1..=4096).contains(&input.path.chars().count()) && hash_text(&input.sha256) }

/// ✅️ Whether every recorded manifest and the lockfile still have their recorded bytes; a receipt that does not match its schema never holds.
pub fn receipt_current(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else { return false };
    let Ok(receipt) = serde_json::from_slice::<Receipt>(&bytes) else { return false };
    if receipt.version != 1 || !input_closed(&receipt.lock) || receipt.manifests.is_empty() || receipt.manifests.len() > 65536 || !receipt.manifests.iter().all(input_closed) { return false; }
    std::iter::once(&receipt.lock).chain(&receipt.manifests).all(|row| file_digest(Path::new(&row.path)).as_deref() == Some(row.sha256.as_str()))
}

fn document(manifest: &Path) -> Option<Toml> {
    std::fs::read_to_string(manifest).ok().and_then(|text| semio_framework_toml_syntax::parse(&text, &|| false).ok())
}

fn declared_paths(table: &Toml, base: &Path) -> Vec<PathBuf> {
    table.entries().filter(|(_, entry)| entry.table().is_some()).filter_map(|(_, entry)| entry.get("path").text().map(|path| normalize(&base.join(path).join("Cargo.toml")))).collect()
}

fn dependency_paths(document: &Toml, base: &Path) -> Vec<PathBuf> {
    let tables = strings("dependencyTables");
    let groups: Vec<&Toml> = std::iter::once(document).chain(document.get("target").entries().map(|(_, group)| group)).collect();
    let mut found: Vec<PathBuf> = groups.iter().flat_map(|group| tables.iter().flat_map(|kind| declared_paths(group.get(kind), base))).collect();
    found.extend(declared_paths(document.get("workspace").get("dependencies"), base));
    found.extend(document.get("patch").entries().flat_map(|(_, registry)| declared_paths(registry, base)));
    found
}

/// 🧭️ The manifests whose bytes decide a workspace lockfile: the members, their path dependencies, every owning workspace root and the Cargo configuration files that exist, sorted.
pub fn lock_manifests(workspace_root: &Path, members: &[PathBuf]) -> Vec<PathBuf> {
    let mut documents: std::collections::HashMap<PathBuf, Option<Toml>> = std::collections::HashMap::new();
    let mut read = |path: &Path| documents.entry(path.to_owned()).or_insert_with(|| document(path)).clone();
    let has_workspace = |value: &Option<Toml>| value.as_ref().is_some_and(|document| !document.get("workspace").absent());
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    let mut queue: Vec<PathBuf> = members.to_vec();
    while let Some(manifest) = queue.pop() {
        if !seen.insert(manifest.clone()) || !manifest.exists() { continue; }
        let own = read(&manifest);
        let owner = if has_workspace(&own) { Some(manifest.clone()) } else {
            let mut directory = manifest.parent().and_then(Path::parent).map(Path::to_owned);
            let mut found = None;
            while let Some(current) = directory {
                let candidate = current.join("Cargo.toml");
                if candidate.exists() && has_workspace(&read(&candidate)) { found = Some(candidate); break; }
                directory = current.parent().map(Path::to_owned);
            }
            found
        };
        if let Some(root) = owner { queue.push(root); }
        if let Some(document) = own { queue.extend(dependency_paths(&document, manifest.parent().unwrap_or(Path::new(".")))); }
    }
    let mut all: Vec<PathBuf> = seen.into_iter().chain(strings("extraInputs").into_iter().map(|name| normalize(&workspace_root.join(name)))).filter(|path| path.exists()).collect();
    all.sort_by(|left, right| utf16_cmp(&left.to_string_lossy(), &right.to_string_lossy()));
    all.dedup();
    all
}

fn terminator(character: char) -> bool { line_breaks(character) }

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    let mut previous = None;
    for (at, character) in text.char_indices() {
        if previous.is_some_and(terminator) { starts.push(at); }
        previous = Some(character);
    }
    if previous.is_some_and(terminator) { starts.push(text.len()); }
    starts.dedup();
    starts
}

fn package_starts(content: &str) -> Vec<usize> {
    line_starts(content).into_iter().filter(|at| content[*at..].strip_prefix("[[package]]").is_some_and(|rest| rest.chars().next().is_none_or(terminator))).collect()
}

fn field(part: &str, key: &str) -> String {
    let prefix = format!("{key} = \"");
    line_starts(part).into_iter().find_map(|at| {
        let value = part[at..].strip_prefix(&prefix)?;
        let end = value.find('"')?;
        value[end + 1..].chars().next().is_none_or(terminator).then(|| value[..end].to_owned())
    }).unwrap_or_default()
}

/// 🧹️ Drops the duplicate package rows of a lockfile text: a repeated registry row keeps its first copy, a repeated path row loses every copy because Cargo regenerates it from the manifests. Returns the repaired text and the dropped names, no text when nothing was repeated.
pub fn lock_deduplicated(content: &str) -> (Option<String>, Vec<String>) {
    let mut cuts = package_starts(content);
    if cuts.first() != Some(&0) { cuts.insert(0, 0); }
    cuts.push(content.len());
    let parts: Vec<&str> = cuts.windows(2).map(|pair| &content[pair[0]..pair[1]]).collect();
    let identity = |part: &str| part.starts_with("[[package]]").then(|| serde_json::to_string(&[field(part, "name"), field(part, "version"), field(part, "source")]).expect("identity"));
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for part in &parts { if let Some(key) = identity(part) { *counts.entry(key).or_default() += 1; } }
    let (mut seen, mut dropped, mut kept) = (BTreeSet::new(), BTreeSet::new(), String::new());
    for part in &parts {
        let Some(key) = identity(part) else { kept.push_str(part); continue };
        if counts[&key] == 1 { kept.push_str(part); continue; }
        dropped.insert(field(part, "name"));
        if field(part, "source").is_empty() || !seen.insert(key) { continue; }
        kept.push_str(part);
    }
    let mut names: Vec<String> = dropped.into_iter().collect();
    names.sort_by(|left, right| utf16_cmp(left, right));
    (if names.is_empty() { None } else { Some(kept) }, names)
}

fn repair(path: &Path) -> Vec<String> {
    let Ok(content) = std::fs::read_to_string(path) else { return Vec::new() };
    let (repaired, dropped) = lock_deduplicated(&content);
    match repaired { Some(text) => { let _ = write_atomic(path, &text); dropped } None => Vec::new() }
}

/// 🌐️ The minimal refresh with the network: a lock that lags its path crates cannot be fetched `--locked`, so the metadata read that settles the path rows also downloads the missing registry crates; the caller keeps the result only when no registry or git row changed.
fn online_refresh_arguments() -> Vec<String> { locked_arguments::refresh_arguments().into_iter().filter(|word| word != "--offline").collect() }

fn probe(manifest: &str) -> Vec<String> { ["update", "--workspace", "--locked", "--offline", "--manifest-path", manifest].map(str::to_owned).to_vec() }

fn detail(run: &Run) -> String {
    let both = format!("{}\n{}", run.stderr, run.stdout);
    bounded(both.split('\n').find(|row| row.starts_with("error")).unwrap_or(""), limit("detailCharacters"), 1).to_owned()
}

fn words(items: &[&str]) -> Vec<String> { items.iter().map(|item| (*item).to_owned()).collect() }

/// ♻️ Verifies that the lockfile of the workspace owning the manifest is current with every manifest it depends on, once per manifest set, under a per-workspace try-lease; a lock that lags only in workspace path crates is refreshed by the minimal offline `cargo metadata` and kept when no registry or git entry changed, otherwise it is restored and refused with the lock command in both languages. Only `refresh` (the explicit lock operation) runs the full update.
pub fn ensure(request: &Request<'_>, port: &dyn Port) -> Result<Outcome, Failure> {
    let manifest = resolve(request.manifest);
    let manifest_text = posix_native(&manifest);
    let receipt = request.receipt_directory.map(|directory| receipt_path(directory, request.workspace_root, &manifest));
    let current = || receipt.as_deref().is_some_and(receipt_current);
    if !request.force && current() { return Ok(Outcome::Current); }
    let located = port.run(&[words(&["locate-project", "--workspace", "--message-format", "plain", "--manifest-path"]), vec![manifest_text.clone()]].concat());
    let owner = if located.status == Some(0) && !located.stdout.trim().is_empty() { PathBuf::from(located.stdout.trim().split('\n').next().unwrap_or("")) } else { manifest.clone() };
    let workspace = owner.parent().map(Path::to_owned).unwrap_or_default();
    let workspace_text = posix_native(&workspace);
    let refuse = |crate_name: Option<String>, run: &Run| -> Failure {
        let output = format!("{}\n{}", run.stderr, run.stdout);
        let absent = missing_path_manifest(&output);
        let key = if run.status.is_none() { "interrupted" } else if absent.is_some() { "missingPathManifest" } else if crate_name.is_none() { "failed" } else if request.offline { "unresolvableOffline" } else { "unresolvable" };
        let values = [("workspace", workspace_text.clone()), ("crate", absent.or_else(|| crate_name.clone()).unwrap_or_default()), ("detail", detail(run))];
        let (characters, lines) = (limit("diagnosticCharacters"), limit("diagnosticLines"));
        let (stderr, stdout) = (bounded(&run.stderr, characters, lines).to_owned(), bounded(&run.stdout, characters, lines).to_owned());
        let truncated = stderr != run.stderr || stdout != run.stdout;
        let (en, de) = if !request.refresh && key != "interrupted" && key != "missingPathManifest" && stale_output(&output) { locked_arguments::out_of_date(&workspace_text, &manifest_text) } else { say(key, &values) };
        Failure::Refused(Box::new(Refused { crate_name, diagnostic: Diagnostic { version: 1, status: run.status, stderr, stdout, truncated }, en, de }))
    };
    if located.status.is_none() { return Err(refuse(None, &located)); }
    let record = || {
        let Some(receipt) = receipt.as_deref() else { return };
        let mut args = words(&["metadata", "--no-deps", "--format-version=1", "--offline"]);
        if !request.refresh { args.push("--locked".to_owned()); }
        args.extend(["--manifest-path".to_owned(), manifest_text.clone()]);
        let listing = port.run(&args);
        if listing.status != Some(0) { return }
        let Ok(parsed) = serde_json::from_str::<Value>(&listing.stdout) else { return };
        let Some(packages) = parsed["packages"].as_array() else { return };
        let mut members = vec![owner.clone()];
        members.extend(packages.iter().filter_map(|row| row["manifest_path"].as_str()).map(PathBuf::from));
        let lock = workspace.join("Cargo.lock");
        let Some(lock_digest) = file_digest(&lock) else { return };
        let manifests: Vec<Input> = lock_manifests(request.workspace_root, &members).into_iter().filter_map(|path| Some(Input { sha256: file_digest(&path)?, path: posix_native(&path) })).collect();
        let body = Receipt { version: 1, lock: Input { path: posix_native(&lock), sha256: lock_digest }, manifests };
        if let Some(parent) = receipt.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = write_atomic(receipt, &serde_json::to_string(&body).expect("receipt"));
    };
    let say_line = |name: &str, values: &[(&str, String)]| port.report(&joined(&say(name, values)));
    let refresh = || -> Result<Outcome, Failure> {
        if !request.force && current() { return Ok(Outcome::Current); }
        let both = |run: &Run| format!("{}\n{}", run.stderr, run.stdout);
        if !request.refresh {
            let checked = port.run(&probe(&manifest_text));
            if checked.status == Some(0) { record(); return Ok(Outcome::Current); }
            if checked.status.is_none() { return Err(refuse(None, &checked)); }
            let lock = workspace.join("Cargo.lock");
            let before = std::fs::read_to_string(&lock).ok();
            let restore = |text: &Option<String>| match text { Some(text) => { if std::fs::read_to_string(&lock).ok().as_ref() != Some(text) { let _ = write_atomic(&lock, text); } } None => { let _ = std::fs::remove_file(&lock); } };
            let mut minimal = port.run(&[locked_arguments::refresh_arguments(), vec![manifest_text.clone()]].concat());
            if minimal.status.is_some_and(|code| code != 0) && !request.offline && cold_registry(&both(&minimal)) {
                let provisional = std::fs::read_to_string(&lock).ok();
                if provisional != before && !locked_arguments::path_only(before.as_deref().unwrap_or(""), provisional.as_deref().unwrap_or("")) {
                    restore(&before);
                    let (en, de) = locked_arguments::texts("registryChanged", &workspace_text, &manifest_text);
                    return Err(Failure::Refused(Box::new(Refused { crate_name: None, diagnostic: Diagnostic { version: 1, status: minimal.status, stderr: bounded(&minimal.stderr, limit("diagnosticCharacters"), limit("diagnosticLines")).to_owned(), stdout: String::new(), truncated: false }, en, de })));
                }
                match port.ensure_registry(&manifest) {
                    Some(Err(Failure::Refused(refused))) if stale_output(&format!("{}\n{}", refused.diagnostic.stderr, refused.diagnostic.stdout)) => minimal = port.run(&[online_refresh_arguments(), vec![manifest_text.clone()]].concat()),
                    Some(Err(failure)) => { restore(&before); return Err(failure); }
                    Some(Ok(fetched)) if fetched > 0 => minimal = port.run(&[locked_arguments::refresh_arguments(), vec![manifest_text.clone()]].concat()),
                    _ => {}
                }
            }
            if minimal.status != Some(0) { restore(&before); return Err(refuse(missing_crate(&both(&minimal)), &minimal)); }
            let after = std::fs::read_to_string(&lock).ok();
            if after != before && !locked_arguments::path_only(before.as_deref().unwrap_or(""), after.as_deref().unwrap_or("")) {
                restore(&before);
                let (en, de) = locked_arguments::texts("registryChanged", &workspace_text, &manifest_text);
                return Err(Failure::Refused(Box::new(Refused { crate_name: None, diagnostic: Diagnostic { version: 1, status: minimal.status, stderr: bounded(&minimal.stderr, limit("diagnosticCharacters"), limit("diagnosticLines")).to_owned(), stdout: String::new(), truncated: false }, en, de })));
            }
            let verified = port.run(&probe(&manifest_text));
            if verified.status != Some(0) { restore(&before); return Err(refuse(missing_crate(&both(&verified)), &verified)); }
            record();
            if after == before { return Ok(Outcome::Current); }
            say_line("refreshed", &[("workspace", workspace_text.clone())]);
            return Ok(Outcome::Refreshed);
        }
        let dropped = repair(&workspace.join("Cargo.lock"));
        if !dropped.is_empty() { say_line("deduplicated", &[("workspace", workspace_text.clone()), ("count", dropped.len().to_string())]); }
        let first = port.run(&probe(&manifest_text));
        if first.status == Some(0) { record(); return Ok(Outcome::Current); }
        if first.status.is_none() { return Err(refuse(None, &first)); }
        say_line("refreshing", &[("workspace", workspace_text.clone())]);
        let mut update = port.run(&[words(&["update", "--workspace", "--offline", "--manifest-path"]), vec![manifest_text.clone()]].concat());
        if update.status != Some(0) {
            let crate_name = missing_crate(&both(&update));
            if update.status.is_none() || crate_name.is_none() || request.offline || missing_path_manifest(&both(&update)).is_some() { return Err(refuse(crate_name, &update)); }
            say_line("online", &[("workspace", workspace_text.clone()), ("crate", crate_name.clone().unwrap_or_default())]);
            update = port.run(&[words(&["update", "--workspace", "--manifest-path"]), vec![manifest_text.clone()]].concat());
            if update.status != Some(0) { return Err(refuse(missing_crate(&both(&update)).or(crate_name), &update)); }
        }
        let verified = port.run(&probe(&manifest_text));
        if verified.status != Some(0) { return Err(refuse(missing_crate(&both(&verified)), &verified)); }
        record();
        say_line("refreshed", &[("workspace", workspace_text.clone())]);
        Ok(Outcome::Refreshed)
    };
    let resource = format!("{}{}", policy()["resourcePrefix"].as_str().expect("prefix"), workspace_text);
    let (started, mut reported) = (Instant::now(), Instant::now());
    loop {
        if let Some(hold) = port.try_hold(&resource) { let outcome = refresh(); drop(hold); return outcome; }
        if !request.force && current() { return Ok(Outcome::Current); }
        if reported.elapsed() >= Duration::from_millis(limit("waitingReportMilliseconds") as u64) {
            reported = Instant::now();
            say_line("waiting", &[("workspace", workspace_text.clone()), ("seconds", started.elapsed().as_secs_f64().round().to_string())]);
        }
        if !port.pause(limit("pollMilliseconds") as u64) { return Err(Failure::Cancelled); }
    }
}

/// 🔌️ The real port: the caller's Cargo program with its environment, a per-workspace try-lease in the lease directory and a cancellation probe.
pub struct ProcessPort<'a> { pub home: Option<&'a Path>, pub program: &'a str, pub prefix: &'a [String], pub cwd: &'a Path, pub environment: &'a [(String, String)], pub lease_directory: &'a Path, pub cancelled: &'a (dyn Fn() -> bool + Sync), pub sink: &'a (dyn Fn(&str) + Sync) }

fn drain(mut stream: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = std::io::Read::by_ref(&mut stream).take(limit("maximumOutputBytes") as u64).read_to_end(&mut bytes);
        let _ = std::io::copy(&mut stream, &mut std::io::sink());
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

use std::io::Read;

impl Port for ProcessPort<'_> {
    fn run(&self, args: &[String]) -> Run {
        let mut command = std::process::Command::new(self.program);
        command.args(self.prefix).args(args).current_dir(self.cwd).envs(self.environment.iter().map(|(key, value)| (key, value))).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        let Ok(mut child) = command.spawn() else { return Run { status: Some(127), stdout: String::new(), stderr: format!("error: cannot start {}", self.program) } };
        let (out, err) = (drain(child.stdout.take().expect("piped")), drain(child.stderr.take().expect("piped")));
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) if (self.cancelled)() => { let _ = child.kill(); let _ = child.wait(); break None; }
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(_) => break None,
            }
        };
        Run { status, stdout: out.join().unwrap_or_default(), stderr: err.join().unwrap_or_default() }
    }

    fn try_hold(&self, resource: &str) -> Option<Hold> {
        semio_framework_repo_cargo_lanes::try_claim(self.lease_directory, &format!("lock-{}", &sha256_hex(resource.as_bytes())[..32]), Some(resource)).map(|claim| Box::new(claim) as Hold)
    }

    fn pause(&self, milliseconds: u64) -> bool {
        let until = Instant::now() + Duration::from_millis(milliseconds);
        while Instant::now() < until { if (self.cancelled)() { return false; } std::thread::sleep(Duration::from_millis(10)); }
        !(self.cancelled)()
    }

    fn report(&self, line: &str) { (self.sink)(line) }

    fn ensure_registry(&self, manifest: &Path) -> Option<Result<usize, Failure>> {
        let barred = self.environment.iter().find(|(name, _)| name == "CARGO_NET_OFFLINE").is_some_and(|(_, value)| value == "true");
        self.home.map(|home| ensure_registry(&Registry { manifest, home, offline: barred }, self))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
