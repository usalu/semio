//! 🏭️ Runs the owner scripts that regenerate the ignored Rust sources a compiled crate mounts, before Cargo reads them: the producers are selected from the generator contracts of the repository taxonomy by the local crate closure of the scope of the command (the named packages, else the workspace of the manifest), each is resolved to a plain `repo ./<script> <args>` target of its owner project, skipped when its up-to-date record holds, else run natively in its owner directory under a root process envelope, without the `repo run` task door.
//! @see ../../../../../../../../🏃️process/🦀️cargo/🏭️generated-sources/🟦️.ts
//! @see ../🧬️schema/generated.json

use semio_framework_repo_cargo_lanes::{bilingual, joined, normalize, posix, resolve, utf16_cmp};
use semio_framework_toml_syntax::Value as Toml;
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("🧬️schema/generated.json")).expect("generated schema"));

fn policy() -> &'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn text(name: &str) -> &'static str { policy()[name].as_str().expect("policy text") }
fn say(name: &str, values: &[(&str, String)]) -> Failure {
    let (en, de) = bilingual(&SCHEMA["definitions"]["Messages"]["const"], name, values);
    Failure { en, de }
}

/// 🚫️ A refusal of the preparation in both languages; `Display` is `English / Deutsch`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure { pub en: String, pub de: String }

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.write_str(&joined(&(self.en.clone(), self.de.clone()))) }
}

impl std::error::Error for Failure {}

/// 🏭️ One owner script that regenerates the ignored Rust sources a compiled crate mounts: the contract id, its target, the owner directory, the working directory, the script with its arguments (`./<script> <args>`) and the declared input patterns and output roots (relative to the repository) its up-to-date record is taken over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Producer { pub id: String, pub target: String, pub cwd: String, pub owner: String, pub args: Vec<String>, pub inputs: Vec<String>, pub outputs: Vec<String> }

/// 📤️ One declared output root of a generator contract.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct OutputRoot { pub path: String, pub inclusion: Option<String> }

/// 📜️ One generator contract of the taxonomy, the fields the preparation reads.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Contract { pub ownership: Option<String>, pub owner_path: Option<String>, pub target: Option<String>, pub native_consumers: Option<Vec<String>>, pub input_patterns: Option<Vec<String>>, pub output_roots: Option<Vec<OutputRoot>> }

/// 📜️ The generator contracts in the declaration order of the taxonomy file.
pub fn read_contracts(workspace_root: &Path) -> Result<Vec<(String, Contract)>, String> {
    let bytes = std::fs::read(workspace_root.join(text("taxonomy"))).map_err(|error| error.to_string())?;
    let document: serde_json::Map<String, Value> = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    document.get("generatorContracts").and_then(Value::as_object).map_or_else(|| Err("generatorContracts missing".to_owned()), |table| table.iter().map(|(id, row)| serde_json::from_value(row.clone()).map(|contract| (id.clone(), contract)).map_err(|error| error.to_string())).collect())
}

fn utf16_length(path: &Path) -> usize { path.to_string_lossy().encode_utf16().count() }

fn physical(root: &Path, path: &str, directory: bool) -> Result<PathBuf, Failure> {
    let segments: Vec<&str> = path.split('/').collect();
    let forbidden = text("forbiddenSegmentCharacters");
    if segments.iter().any(|part| part.is_empty() || *part == "." || *part == ".." || part.chars().any(|character| forbidden.contains(character))) { return Err(say("escapesOwner", &[])); }
    let mut current = root.to_owned();
    if !std::fs::symlink_metadata(&current).is_ok_and(|facts| facts.is_dir()) { return Err(say("rootNotPhysical", &[])); }
    let kind = if directory { "directory" } else { "file" };
    for (index, part) in segments.iter().enumerate() {
        current.push(part);
        if utf16_length(&current) > policy()["maximumPathCharacters"].as_u64().expect("limit") as usize { return Err(say("tooLong", &[("path", path.to_owned())])); }
        let last_file = index == segments.len() - 1 && !directory;
        let physical = std::fs::symlink_metadata(&current).is_ok_and(|facts| if last_file { facts.is_file() } else { facts.is_dir() });
        if !physical { return Err(say("notPhysical", &[("kind", kind.to_owned()), ("path", path.to_owned())])); }
    }
    Ok(current)
}

fn argument(token: &str) -> bool { !token.is_empty() && !token.chars().any(|character| character.is_whitespace() || text("forbiddenArgumentCharacters").contains(character)) }

fn producer(workspace_root: &Path, id: &str, contract: &Contract) -> Result<Producer, Failure> {
    let target = contract.target.as_deref().unwrap_or_default();
    let owner = contract.owner_path.as_deref().unwrap_or_default();
    let refuse = || say("needsPlainTarget", &[("id", serde_json::to_string(id).expect("id")), ("target", target.to_owned())]);
    let separator = target.rfind(':').ok_or_else(refuse)?;
    let name = &target[separator + 1..];
    let file = physical(&resolve(workspace_root), &format!("{owner}/{}", text("projectFile")), false)?;
    let project: Value = serde_json::from_slice(&std::fs::read(file).map_err(|_| refuse())?).map_err(|_| refuse())?;
    let declared = &project["targets"][name];
    let command: Vec<&str> = declared["options"]["command"].as_str().map_or_else(Vec::new, |command| command.split(' ').collect());
    let script_ok = command.get(1).is_some_and(|script| script.starts_with(text("scriptPrefix")) && policy()["scriptExtensions"].as_array().expect("extensions").iter().any(|extension| script.ends_with(extension.as_str().expect("extension"))));
    let cwd = declared["options"]["cwd"].as_str();
    if project["name"].as_str() != Some(&target[..separator]) || declared["executor"].as_str() != Some(text("executor")) || cwd.is_none() || command.first() != Some(&text("program")) || !script_ok || !command[1..].iter().all(|token| argument(token)) { return Err(refuse()); }
    Ok(Producer { id: id.to_owned(), target: target.to_owned(), owner: owner.to_owned(), cwd: cwd.unwrap_or_default().to_owned(), args: command[1..].iter().map(|token| (*token).to_owned()).collect(), inputs: contract.input_patterns.clone().unwrap_or_default(), outputs: contract.output_roots.iter().flatten().map(|root| root.path.clone()).collect() })
}

fn read_table(path: &Path) -> Option<Toml> { std::fs::read_to_string(path).ok().and_then(|source| semio_framework_toml_syntax::parse(&source, &|| false).ok()) }

fn glob_match(segment: &[char], name: &[char]) -> bool {
    match segment.split_first() {
        None => name.is_empty(),
        Some(('*', rest)) => (0..=name.len()).any(|skip| glob_match(rest, &name[skip..])),
        Some(('?', rest)) => !name.is_empty() && glob_match(rest, &name[1..]),
        Some((literal, rest)) => name.first() == Some(literal) && glob_match(rest, &name[1..]),
    }
}

fn expand(base: &Path, patterns: &[&str]) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for pattern in patterns {
        let mut current = vec![base.to_owned()];
        for segment in pattern.split('/').filter(|part| !part.is_empty() && *part != ".") {
            let mut next = Vec::new();
            for directory in &current {
                if segment.contains(['*', '?']) {
                    let mut names: Vec<String> = std::fs::read_dir(directory).map(|entries| entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
                    names.sort_by(|left, right| utf16_cmp(left, right));
                    let wanted: Vec<char> = segment.chars().collect();
                    next.extend(names.into_iter().filter(|name| glob_match(&wanted, &name.chars().collect::<Vec<_>>())).map(|name| normalize(&directory.join(name))));
                } else { next.push(normalize(&directory.join(segment))); }
            }
            current = next;
        }
        result.extend(current);
    }
    result
}

struct Workspace { root: PathBuf, declaration: Toml, members: BTreeSet<PathBuf> }

fn strings_of(table: &Toml) -> Vec<&str> { table.items().iter().filter_map(Toml::text).collect() }

fn leaves(base: &Path, path: &Path) -> bool { path.strip_prefix(base).is_err() }

fn escape_failure(path: &Path) -> Failure { say("closureEscapes", &[("path", posix(path))]) }

fn workspace_of(directory: &Path, table: &Toml, root: &Path, cache: &mut BTreeMap<PathBuf, Option<std::rc::Rc<Workspace>>>) -> Result<Option<std::rc::Rc<Workspace>>, Failure> {
    let mut at = table.get("package").get("workspace").text().map_or_else(|| directory.to_owned(), |relative| resolve(&directory.join(relative)));
    loop {
        if leaves(root, &at) { return Err(escape_failure(directory)); }
        match cache.get(&at) {
            Some(Some(found)) => return Ok(Some(found.clone())),
            Some(None) => {}
            None => {
                let row = read_table(&at.join(text("manifest")));
                match row.filter(|row| !row.get("workspace").absent()) {
                    Some(row) => {
                        let declaration = row.get("workspace").clone();
                        let excluded: BTreeSet<PathBuf> = expand(&at, &strings_of(declaration.get("exclude"))).into_iter().collect();
                        let mut members: BTreeSet<PathBuf> = expand(&at, &strings_of(declaration.get("members"))).into_iter().filter(|path| !excluded.contains(path) && path.join(text("manifest")).exists()).collect();
                        if !row.get("package").absent() { members.insert(at.clone()); }
                        let found = std::rc::Rc::new(Workspace { root: at.clone(), declaration, members });
                        cache.insert(at.clone(), Some(found.clone()));
                        return Ok(Some(found));
                    }
                    None => { cache.insert(at.clone(), None); }
                }
            }
        }
        if at == root { return Ok(None); }
        match at.parent() { Some(parent) => at = parent.to_owned(), None => return Ok(None) }
    }
}

fn local_dependencies(directory: &Path, table: &Toml, workspace: Option<&Workspace>, tests: bool) -> Vec<PathBuf> {
    let groups: Vec<&Toml> = std::iter::once(table).chain(table.get("target").entries().map(|(_, group)| group)).collect();
    let mut found = Vec::new();
    for group in groups {
        for kind in policy()["dependencyKinds"].as_array().expect("kinds").iter().filter_map(Value::as_str) {
            if kind == "dev-dependencies" && !tests { continue; }
            for (alias, declaration) in group.get(kind).entries() {
                if declaration.table().is_none() { continue; }
                if declaration.get("workspace").flag() {
                    let shared = workspace.map(|space| (space, space.declaration.get("dependencies").get(alias)));
                    if let Some((space, shared)) = shared.filter(|(_, shared)| shared.table().is_some()) {
                        if let Some(path) = shared.get("path").text() { found.push(resolve(&space.root.join(path))); }
                    }
                } else if let Some(path) = declaration.get("path").text() { found.push(resolve(&directory.join(path))); }
            }
        }
    }
    found
}

/// 🧮️ The directories (relative to the base, `/`-separated) of the local crates a Cargo build of the root directories reads: path dependencies, build dependencies, target tables and `workspace = true` inheritance, and, as `cargo metadata` lists them, every member of the roots' workspaces and the test dependencies of every local crate.
pub fn closure_directories(base: &Path, roots: &[String]) -> Result<BTreeSet<String>, Failure> { closure_of(base, roots, true, true) }

/// 🧮️ The same closure with the members of the workspaces of the roots (`members`) and the test dependencies (`tests`) only when asked: the local crates a build of exactly the roots compiles.
pub fn closure_of(base: &Path, roots: &[String], members: bool, tests: bool) -> Result<BTreeSet<String>, Failure> { Ok(named_closure(base, roots, members, tests)?.into_iter().map(|(directory, _)| directory).collect()) }

fn named_closure(base: &Path, roots: &[String], members: bool, tests: bool) -> Result<BTreeSet<(String, String)>, Failure> {
    let base = resolve(base);
    let (mut done, mut crates): (BTreeSet<PathBuf>, BTreeMap<PathBuf, (String, String)>) = (BTreeSet::new(), BTreeMap::new());
    let mut spaces = BTreeMap::new();
    let selected: BTreeSet<PathBuf> = roots.iter().map(|root| resolve(&base.join(root))).collect();
    let mut stack: Vec<PathBuf> = selected.iter().rev().cloned().collect();
    while let Some(directory) = stack.pop() {
        let Ok(local) = directory.strip_prefix(&base).map(posix) else { return Err(escape_failure(&directory)) };
        if !done.insert(directory.clone()) { continue; }
        let manifest = directory.join(text("manifest"));
        let Some(row) = read_table(&manifest) else { return Err(say("closureMissing", &[("path", posix(&manifest))])) };
        if crates.len() >= policy()["maximumCrates"].as_u64().expect("limit") as usize { return Err(say("closureLimit", &[("limit", policy()["maximumCrates"].to_string())])); }
        let workspace = workspace_of(&directory, &row, &base, &mut spaces)?;
        if !row.get("package").absent() { crates.insert(directory.clone(), (if local.is_empty() { ".".to_owned() } else { local }, row.get("package").get("name").text().unwrap_or_default().to_owned())); }
        else if row.get("workspace").absent() { return Err(say("closureMissing", &[("path", posix(&manifest))])); }
        let mut next: Vec<PathBuf> = local_dependencies(&directory, &row, workspace.as_deref(), tests);
        if let Some(space) = workspace.as_deref().filter(|_| members && selected.contains(&directory)) { next.extend(space.members.iter().cloned()); }
        stack.extend(next.into_iter().rev());
    }
    Ok(crates.into_values().collect())
}

fn locale_key(character: char) -> (u8, u32, u8) {
    const PUNCTUATION: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";
    const FOLDED: &str = "aaaaaaaceeeeiiiidnooooo/ouuuuyty";
    if let Some(at) = PUNCTUATION.find(character) { return (1, at as u32, 0); }
    if character.is_ascii_digit() { return (2, character as u32, 0); }
    let lower = character.to_lowercase().next().unwrap_or(character);
    if ('\u{e0}'..='\u{ff}').contains(&lower) { return (3, FOLDED.as_bytes()[lower as usize - 0xe0] as u32, 1); }
    if character.is_alphabetic() { return (3, lower as u32, 0); }
    (4, character as u32, 0)
}

/// 🔤️ The order of `String.prototype.localeCompare` for identifiers: whitespace and punctuation, then digits, then letters ignoring case and accents, an unaccented letter before its accented one and a lowercase letter before its uppercase one on a tie.
pub fn locale_compare(left: &str, right: &str) -> std::cmp::Ordering {
    let primary = |text: &str| text.chars().map(|character| { let key = locale_key(character); (key.0, key.1) }).collect::<Vec<_>>();
    let accents = |text: &str| text.chars().map(|character| locale_key(character).2).collect::<Vec<_>>();
    let cases = |text: &str| text.chars().map(char::is_uppercase).collect::<Vec<_>>();
    primary(left).cmp(&primary(right)).then_with(|| accents(left).cmp(&accents(right))).then_with(|| cases(left).cmp(&cases(right))).then_with(|| left.cmp(right))
}

/// 🎯 What a Cargo command compiles: every member of the workspace of its manifest, or exactly the named packages (`-p`, `--package`) with their local dependencies, the test dependencies only when the command builds tests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope { Workspace, Packages { names: Vec<String>, tests: bool } }

/// 🎯 The scope of the Cargo words of a launch: the named packages unless `--workspace` or `--all` asks for every member; tests when the verb or a flag of the policy builds them.
pub fn scope_of(words: &[String]) -> Scope {
    let head = &words[..words.iter().position(|word| word == "--").unwrap_or(words.len())];
    let listed = |name: &str| policy()[name].as_array().expect("policy list").iter().filter_map(Value::as_str).collect::<Vec<_>>();
    let flagged = |flags: &[&str]| head.iter().any(|word| flags.iter().any(|flag| word == flag || word.strip_prefix(flag).is_some_and(|rest| rest.starts_with('='))));
    let names = semio_framework_repo_cargo_base::focus(words);
    if names.is_empty() || flagged(&listed("workspaceFlags")) { return Scope::Workspace; }
    let verb = head.iter().find(|word| !word.starts_with(['-', '+']));
    Scope::Packages { names, tests: verb.is_some_and(|word| listed("testVerbs").contains(&word.as_str())) || flagged(&listed("testFlags")) }
}

fn named_directories(base: &Path, directory: &str, names: &[String]) -> Result<Option<Vec<String>>, Failure> {
    let known = named_closure(base, &[if directory.is_empty() { ".".to_owned() } else { directory.to_owned() }], true, true)?;
    let found: Option<Vec<String>> = names.iter().map(|name| known.iter().find(|(_, candidate)| candidate == name).map(|(path, _)| path.clone())).collect();
    Ok(found)
}

/// 🧭️ Selects the producers of every owned contract whose declared native consumer (a non-empty `nativeConsumers` list implies ingress preparation) lies in the local crate closure the scope of a manifest compiles: the whole workspace of the manifest by default, since Cargo may compile any member, or the named packages with their dependencies, and the whole workspace when a name is not a local crate of it; a manifest outside the repository selects none.
pub fn producers(workspace_root: &Path, manifest: &Path, contracts: &[(String, Contract)], scope: &Scope) -> Result<Vec<Producer>, Failure> {
    let directory = manifest.parent().and_then(|parent| parent.strip_prefix(workspace_root).ok().map(posix));
    let Some(directory) = directory.filter(|text| text != ".." && !text.starts_with("../")) else { return Ok(Vec::new()) };
    let crates = match scope {
        Scope::Packages { names, tests } => match named_directories(workspace_root, &directory, names)? {
            Some(roots) => closure_of(workspace_root, &roots, false, *tests)?,
            None => closure_directories(workspace_root, &[if directory.is_empty() { ".".to_owned() } else { directory }])?,
        },
        Scope::Workspace => closure_directories(workspace_root, &[if directory.is_empty() { ".".to_owned() } else { directory }])?,
    };
    let mut found: Vec<Producer> = Vec::new();
    for (id, contract) in contracts {
        if contract.ownership.as_deref() == Some("owned") && contract.native_consumers.iter().flatten().any(|consumer| crates.contains(consumer)) { found.push(producer(workspace_root, id, contract)?); }
    }
    found.sort_by(|left, right| locale_compare(&left.id, &right.id));
    Ok(found)
}

/// ▶️ Runs one command of a producer; an error pairs the exit status (`cancelled` for a stop, `spawn` for a child that did not start) with the output that explains the failure.
pub trait Runner {
    /// 🏃️ Runs `program arguments` in `cwd` with the environment added to the process one, under the label of the producer.
    fn run(&self, program: &Path, arguments: &[String], cwd: &Path, label: &str, environment: &[(String, String)]) -> Result<(), (String, String)>;
}

/// 🏃️ The real runner: a child process whose last output bytes are kept, stopped when the cancellation probe says so.
pub struct ProcessRunner<'a> { pub cancelled: &'a dyn Fn() -> bool }

fn drained(stream: impl std::io::Read + Send + 'static) -> std::thread::JoinHandle<Vec<u8>> {
    use std::io::Read;
    std::thread::spawn(move || {
        let limit = policy()["maximumOutputBytes"].as_u64().expect("limit") as usize;
        let (mut kept, mut stream, mut chunk) = (Vec::<u8>::new(), stream, [0u8; 8192]);
        while let Ok(count @ 1..) = stream.read(&mut chunk) {
            kept.extend_from_slice(&chunk[..count]);
            if kept.len() > 2 * limit { kept.drain(..kept.len() - limit); }
        }
        if kept.len() > limit { kept.drain(..kept.len() - limit); }
        kept
    })
}

impl Runner for ProcessRunner<'_> {
    fn run(&self, program: &Path, arguments: &[String], cwd: &Path, _label: &str, environment: &[(String, String)]) -> Result<(), (String, String)> {
        let mut child = std::process::Command::new(program).args(arguments).current_dir(cwd).envs(environment.iter().map(|(key, value)| (key, value))).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().map_err(|error| ("spawn".to_owned(), error.to_string()))?;
        let (out, err) = (drained(child.stdout.take().expect("piped")), drained(child.stderr.take().expect("piped")));
        let status = loop {
            match child.try_wait().map_err(|error| ("wait".to_owned(), error.to_string()))? {
                Some(status) => break status,
                None if (self.cancelled)() => { let _ = child.kill(); let _ = child.wait(); return Err(("cancelled".to_owned(), String::new())); }
                None => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        };
        if status.success() { return Ok(()); }
        let output = [out.join().unwrap_or_default(), err.join().unwrap_or_default()].concat();
        Err((status.code().map_or("signal".to_owned(), |code| code.to_string()), String::from_utf8_lossy(&output).into_owned()))
    }
}

/// 🗄️ The directory of the up-to-date records under the cache store of a launch.
pub fn record_directory(store: &Path) -> PathBuf { store.join("u").join(text("recordDirectory")) }

fn envelope(label: &str) -> (String, String) {
    let mut row = policy()["envelope"].clone();
    row["policy"]["owner"] = Value::String(label.to_owned());
    (text("envelopeEnvironment").to_owned(), row.to_string())
}

/// 🔌️ Authors the script provider designation every producer child inherits: each module of the repository declaration, relative to the implementation root (the workspace root) with `/` separators, in the wire the issuing parents of the TypeScript runtime write; a declaration that is unreadable, incomplete or leaves the root is refused.
pub fn script_providers(workspace_root: &Path) -> Result<String, Failure> {
    let declaration = text("scriptProvidersDeclaration");
    let refuse = |reason: String| say("providersUnreadable", &[("path", declaration.to_owned()), ("reason", reason)]);
    let bytes = std::fs::read(workspace_root.join(declaration)).map_err(|error| refuse(error.to_string()))?;
    let document: Value = serde_json::from_slice(&bytes).map_err(|error| refuse(error.to_string()))?;
    let table = document["providers"].as_object().filter(|table| document["version"] == 1 && !table.is_empty()).ok_or_else(|| refuse("providers missing".to_owned()))?;
    let base: Vec<&str> = declaration.split('/').collect();
    let mut designated = serde_json::Map::new();
    for (name, path) in table {
        let mut parts: Vec<&str> = base[..base.len() - 1].to_vec();
        for part in path.as_str().ok_or_else(|| refuse(format!("{name} is not a path")))?.split('/') {
            match part { "" | "." => {}, ".." => { parts.pop().ok_or_else(|| refuse(format!("{name} leaves the root")))?; }, other => parts.push(other) }
        }
        designated.insert(name.clone(), Value::String(parts.join("/")));
    }
    Ok(serde_json::json!({"version": 1, "providers": designated}).to_string())
}

/// 🚨️ The failure of a producer in both languages: its status, the last lines of its output (the whole output is kept in a log below the records when there are records, and the message names that file) so no producer fails silently.
fn failure(item: &Producer, status: &str, output: &str, records: Option<&Path>) -> Failure {
    let limit = policy()["maximumTailLines"].as_u64().expect("limit") as usize;
    let lines: Vec<&str> = output.lines().collect();
    let tail = lines[lines.len().saturating_sub(limit)..].join("\n");
    let log = records.and_then(|directory| {
        let file = directory.join(text("logDirectory")).join(format!("{}.log", item.id.chars().map(|character| if character.is_ascii_alphanumeric() || character == '-' { character } else { '_' }).collect::<String>()));
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, output).ok()?;
        Some(file.to_string_lossy().into_owned())
    });
    let values = |tail: String, none: String| vec![("id", item.id.clone()), ("status", status.to_owned()), ("output", if tail.trim().is_empty() { none } else { tail }), ("log", log.clone().unwrap_or_default())];
    let key = if log.is_some() { "failedLogged" } else { "failed" };
    let (en, de) = (say("noOutput", &[]), say("noOutput", &[]));
    Failure { en: say(key, &values(tail.clone(), en.en)).en, de: say(key, &values(tail, de.de)).de }
}

/// 💬️ The message that tells in both languages why a producer runs now: `Reason` key of the digest, the producer and the first paths (at most the policy limit) whose digest differs.
fn why(id: &str, reason: &digest::Reason) -> Failure {
    let limit = policy()["maximumReportedPaths"].as_u64().expect("limit") as usize;
    let more = reason.paths.len().saturating_sub(limit);
    let paths = reason.paths.iter().take(limit).cloned().collect::<Vec<_>>().join(" ") + &if more > 0 { format!(" (+{more})") } else { String::new() };
    say(reason.key, &[("id", id.to_owned()), ("paths", paths)])
}

fn ancestry_decision(stack: &[String], id: &str) -> Result<bool, Failure> {
    if stack.last().is_some_and(|active| active == id) { return Ok(false); }
    if stack.iter().any(|active| active == id) { return Err(say("ancestryCycle", &[("id", id.to_owned())])); }
    Ok(true)
}

/// 🏗️ Runs the generated-source producers of the scope of a manifest before Cargo reads their outputs: none when the command already runs below a task (`SEMIO_TASK_PROJECT` set), otherwise each producer whose record under `records` is not up to date, in the order of its id, in its owner directory, with the admitted runtime and the root process envelope of its label; answers the producers that ran. `runtime` is the admitted script runtime (Bun or the `repo` launcher); producers cannot run without it.
#[allow(clippy::too_many_arguments)]
pub fn prepare(workspace_root: &Path, manifest: &Path, environment: &[(String, String)], runtime: Option<&Path>, contracts: Option<&[(String, Contract)]>, scope: &Scope, records: Option<&Path>, runner: &dyn Runner, cancelled: &dyn Fn() -> bool, explain: &dyn Fn(&Failure)) -> Result<Vec<Producer>, Failure> {
    if environment.iter().any(|(key, _)| key == text("taskEnvironment")) { return Ok(Vec::new()); }
    let root = resolve(workspace_root);
    let loaded;
    let contracts = match contracts { Some(given) => given, None => { loaded = read_contracts(&root).map_err(|error| Failure { en: error.clone(), de: error })?; &loaded } };
    let ancestry_name = text("ancestryEnvironment");
    let ancestry: Vec<String> = match environment.iter().find(|(key, _)| key == ancestry_name) { Some((_, value)) => serde_json::from_str(value).map_err(|_| say("ancestryInvalid", &[]))?, None => Vec::new() };
    let maximum = policy()["maximumAncestry"].as_u64().expect("ancestry limit") as usize;
    if ancestry.len() > maximum || ancestry.iter().any(|id| id.is_empty() || id.len() > 1024) || ancestry.iter().collect::<BTreeSet<_>>().len() != ancestry.len() { return Err(say("ancestryInvalid", &[])); }
    let selected = producers(&root, manifest, contracts, scope)?;
    let mut applicable = Vec::new();
    for item in selected { if ancestry_decision(&ancestry, &item.id)? { applicable.push(item); } }
    let pending: Vec<(Producer, Option<digest::Stamp>)> = applicable.into_iter().filter_map(|item| {
        let stamp = records.and_then(|_| digest::stamp_inputs(&root, &item));
        let reason = match records { Some(directory) => digest::verdict(directory, &root, &item, stamp.as_ref()), None => Some(digest::Reason { key: "reasonNoRecord", paths: Vec::new() }) };
        reason.map(|reason| { explain(&why(&item.id, &reason)); (item, stamp) })
    }).collect();
    if !pending.is_empty() && ancestry.len() >= maximum { return Err(say("ancestryInvalid", &[])); }
    if !pending.is_empty() && runtime.is_none() { return Err(say("needsRuntime", &[])); }
    let providers = if pending.is_empty() { String::new() } else { script_providers(&root)? };
    for (item, stamp) in &pending {
        if cancelled() { return Err(say("cancelled", &[])); }
        if item.cwd != item.owner && !item.cwd.starts_with(&format!("{}/", item.owner)) { return Err(say("workingDirectoryEscapes", &[])); }
        let cwd = physical(&root, &item.cwd, true)?;
        let script = physical(&cwd, &item.args[0][2..], false)?;
        let label = format!("generated-source:{}", item.id);
        let (name, wire) = envelope(&label);
        let designation = text("scriptProvidersEnvironment");
        let mut variables: Vec<(String, String)> = environment.iter().filter(|(key, _)| *key != name && key != designation && key != ancestry_name).cloned().collect();
        variables.push((name, wire));
        variables.push((designation.to_owned(), providers.clone()));
        let mut child_ancestry = ancestry.clone(); child_ancestry.push(item.id.clone());
        variables.push((ancestry_name.to_owned(), serde_json::to_string(&child_ancestry).expect("ancestry")));
        variables.extend(policy()["workspaceEnvironment"].as_array().expect("names").iter().filter_map(Value::as_str).map(|name| (name.to_owned(), root.to_string_lossy().into_owned())));
        variables.extend(policy()["fixedEnvironment"].as_object().expect("fixed").iter().map(|(key, value)| (key.clone(), value.as_str().unwrap_or_default().to_owned())));
        let mut arguments = vec![script.to_string_lossy().into_owned()];
        arguments.extend(item.args[1..].iter().cloned());
        runner.run(runtime.expect("runtime"), &arguments, &cwd, &label, &variables).map_err(|(status, output)| if status == "cancelled" { say("cancelled", &[]) } else { failure(item, &status, &output, records) })?;
        if let Some((directory, stamp)) = records.zip(stamp.as_ref()) { let _ = digest::record(directory, &root, item, stamp); }
    }
    Ok(pending.into_iter().map(|(item, _)| item).collect())
}

#[path = "🧾️digest/🦀️.rs"]
pub mod digest;

#[path = "🔎️consumers/🦀️.rs"]
pub mod consumers;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
