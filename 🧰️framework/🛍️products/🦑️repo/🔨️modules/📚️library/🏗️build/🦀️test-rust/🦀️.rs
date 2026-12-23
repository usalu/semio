use std::collections::HashSet;

#[path = "📸️retained/🦀️.rs"]
pub mod retained;

fn normalize(name: &str) -> String {
    name.replace('-', "_")
}

#[derive(serde::Deserialize)]
struct Metadata {
    workspace_members: HashSet<String>,
    workspace_root: Option<String>,
    packages: Vec<CargoPackage>,
}

#[derive(serde::Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    manifest_path: Option<String>,
    targets: Vec<CargoTarget>,
}

#[derive(serde::Deserialize)]
struct CargoTarget {
    name: String,
    kind: Vec<String>,
    src_path: Option<String>,
    test: Option<bool>,
}

pub struct Package {
    name: String,
    lib: String,
    tests: Vec<String>,
    directory: Option<String>,
}

impl Package {
    /// 🔎 Whether a crate name (with `_` or `-`) names this package or its library.
    pub fn knows(&self, name: &str) -> bool {
        self.lib == name || normalize(&self.name) == name
    }
}

fn library_kind(kind: &str) -> bool {
    matches!(kind, "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro")
}

pub fn packages(bytes: &[u8]) -> Option<Vec<Package>> {
    let metadata: Metadata = serde_json::from_slice(bytes).ok()?;
    let mut output = Vec::with_capacity(metadata.workspace_members.len());
    for package in metadata.packages {
        if !metadata.workspace_members.contains(&package.id) {
            continue;
        }
        let mut lib = None;
        let mut tests = Vec::new();
        for target in package.targets {
            if target.kind.iter().any(|kind| kind == "test") {
                tests.push(target.name);
            } else if lib.is_none() && target.kind.iter().any(|kind| library_kind(kind)) {
                lib = Some(target.name);
            }
        }
        let directory = package.manifest_path.map(|path| path.replace(char::from(92), "/")).and_then(|path| path.rsplit_once('/').map(|(head, _)| head.to_owned()));
        output.push(Package { lib: lib.unwrap_or_else(|| normalize(&package.name)), name: package.name, tests, directory });
    }
    output.sort_unstable_by(|left, right| left.name.cmp(&right.name));
    Some(output)
}

#[derive(Debug)]
pub struct Selection {
    pub package: String,
    pub binary: String,
    pub test: Option<String>,
    pub filter: String,
}

#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Target<'a> {
    Lib,
    Test { name: &'a str },
}

impl Selection {
    pub fn target(&self) -> Target<'_> {
        match self.test.as_deref() {
            Some(name) => Target::Test { name },
            None => Target::Lib,
        }
    }
}

pub fn select(path: &str, workspace: &[Package]) -> Result<Selection, &'static str> {
    let mut segments = path.split("::");
    let name = normalize(segments.next().unwrap_or_default());
    let owner = workspace.iter().find(|row| row.lib == name).or_else(|| workspace.iter().find(|row| normalize(&row.name) == name)).ok_or("unknownCrate")?;
    let tail: Vec<_> = segments.collect();
    if tail.is_empty() || tail.contains(&"") {
        return Err("noFilter");
    }
    let test = (tail.len() > 1).then(|| owner.tests.iter().map(String::as_str).find(|target| normalize(target) == normalize(tail[0]))).flatten();
    Ok(Selection { package: owner.name.to_owned(), binary: test.map_or_else(|| owner.lib.clone(), normalize), test: test.map(str::to_owned), filter: tail[usize::from(test.is_some())..].join("::") })
}

/// 🧭 A test of the `--list` output of the workspace tests: its package, its integration test target (`None` for the library) and its name inside the binary.
pub struct Listed {
    pub package: String,
    pub test: Option<String>,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    NoMatch { query: String, scope: &'static str },
    Ambiguous { query: String, paths: Vec<String> },
}

impl Refusal {
    pub fn key(&self) -> &'static str {
        match self {
            Self::NoMatch { .. } => "noMatch",
            Self::Ambiguous { .. } => "ambiguous",
        }
    }
}

/// 🔎 A path is a file (a directory separator or the `.rs` suffix), a qualified path (its first segment names a crate) or a bare test name.
pub fn is_file(query: &str) -> bool {
    query.contains(['/', char::from(92)]) || query.ends_with(".rs")
}

pub fn is_qualified(query: &str, workspace: &[Package]) -> bool {
    let name = normalize(query.split("::").next().unwrap_or_default());
    !is_file(query) && query.contains("::") && workspace.iter().any(|row| row.lib == name || normalize(&row.name) == name)
}

fn directory_of<'a>(file: &str, workspace: &'a [Package]) -> Option<&'a Package> {
    let path = file.replace(char::from(92), "/");
    workspace.iter().filter(|row| row.directory.as_ref().is_some_and(|directory| path.starts_with(&format!("{directory}/")))).max_by_key(|row| row.directory.as_ref().map_or(0, String::len))
}

/// 🧺 The `repo cargo` arguments of the listing run: the owners of the files when every query is a file, else the whole workspace.
pub fn list_arguments(queries: &[&str], workspace: &[Package]) -> Vec<String> {
    let mut args = CARGO.prefix.clone();
    args.push(CARGO.verb.clone());
    let owners: Option<Vec<&str>> = if queries.iter().all(|query| is_file(query)) { queries.iter().map(|query| directory_of(query, workspace).map(|row| row.name.as_str())).collect() } else { None };
    match owners {
        Some(names) => {
            let mut seen = HashSet::new();
            for name in names.into_iter().filter(|name| seen.insert(*name)) {
                args.extend(["-p".to_owned(), name.to_owned()]);
            }
        }
        None => args.push(CARGO.list.workspace.clone()),
    }
    args.extend(CARGO.list.targets.iter().cloned());
    args.extend(CARGO.always.iter().cloned());
    args.extend(["--".to_owned(), CARGO.list.flag.clone()]);
    args
}

/// 📜 The tests of `cargo test -- --list` output: `name: test` lines below the `Running` line of a library or integration test binary of a workspace package.
pub fn listing(output: &[String], workspace: &[Package]) -> Vec<Listed> {
    let mut rows = Vec::new();
    let mut owners: Vec<(String, Option<String>)> = Vec::new();
    for line in output {
        if let Some(header) = line.trim_start().strip_prefix("Running ") {
            let binary = harness_name(header).map(normalize);
            owners = binary.map_or_else(Vec::new, |binary| {
                let mut found: Vec<(String, Option<String>)> = workspace.iter().filter(|row| row.lib == binary).map(|row| (row.name.clone(), None)).collect();
                found.extend(workspace.iter().flat_map(|row| row.tests.iter().filter(|test| normalize(test) == binary).map(|test| (row.name.clone(), Some(test.clone())))));
                found
            });
        } else if line.trim_start().starts_with("Doc-tests ") {
            owners.clear();
        } else if let Some(name) = line.strip_suffix(": test").filter(|name| !name.is_empty() && !name.starts_with(char::is_whitespace)) {
            rows.extend(owners.iter().map(|(package, test)| Listed { package: package.clone(), test: test.clone(), name: name.to_owned() }));
        }
    }
    rows
}

fn qualified(row: &Listed, workspace: &[Package]) -> String {
    let lib = workspace.iter().find(|value| value.name == row.package).map_or_else(|| normalize(&row.package), |value| value.lib.clone());
    row.test.as_ref().map_or_else(|| format!("{lib}::{}", row.name), |test| format!("{lib}::{}::{}", normalize(test), row.name))
}

/// 🧭 The qualified paths a bare test name (equal to a test's full name or its tail) or a source file (the tests of its module, crate or integration test) names; no match and several matches of a name are refusals.
pub fn resolve(query: &str, listed: &[Listed], workspace: &[Package]) -> Result<Vec<String>, Refusal> {
    if is_qualified(query, workspace) {
        return Ok(vec![query.to_owned()]);
    }
    let none = |scope| Refusal::NoMatch { query: query.to_owned(), scope };
    let mut paths: Vec<String> = if is_file(query) {
        let owner = directory_of(query, workspace).ok_or_else(|| none("file"))?;
        let path = query.replace(char::from(92), "/");
        let inside: Vec<&str> = path[owner.directory.as_ref().map_or(0, String::len) + 1..].split('/').collect();
        let strip = |name: &str| name.strip_suffix(".rs").unwrap_or(name).to_owned();
        let rows: Vec<&Listed> = match inside.as_slice() {
            ["src", rest @ ..] if !rest.is_empty() => {
                let mut modules: Vec<String> = rest.iter().map(|name| strip(name)).collect();
                if modules.last().is_some_and(|last| matches!(last.as_str(), "lib" | "main" | "mod")) {
                    modules.pop();
                }
                let prefix = modules.join("::");
                listed.iter().filter(|row| row.package == owner.name && row.test.is_none() && (prefix.is_empty() || row.name.starts_with(&format!("{prefix}::")))).collect()
            }
            ["tests", target, ..] => {
                let target = strip(target);
                listed.iter().filter(|row| row.package == owner.name && row.test.as_ref().is_some_and(|test| normalize(test) == normalize(&target))).collect()
            }
            _ => Vec::new(),
        };
        rows.into_iter().map(|row| qualified(row, workspace)).collect()
    } else {
        listed.iter().filter(|row| row.name == query || row.name.ends_with(&format!("::{query}"))).map(|row| qualified(row, workspace)).collect()
    };
    paths.sort();
    paths.dedup();
    match paths.len() {
        0 => Err(none(if is_file(query) { "file" } else { "name" })),
        1 => Ok(paths),
        _ if is_file(query) => Ok(paths),
        _ => Err(Refusal::Ambiguous { query: query.to_owned(), paths }),
    }
}

fn package_name(text: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == "[package]";
        } else if inside {
            if let Some(rest) = line.strip_prefix("name") {
                let value = rest.trim_start().strip_prefix('=')?.trim();
                return value.strip_prefix('"')?.split('"').next().map(str::to_owned);
            }
        }
    }
    None
}

fn has_workspace(text: &str) -> bool {
    text.lines().any(|line| line.strip_prefix("[workspace").is_some_and(|rest| rest.starts_with([']', '.'])))
}

/// 📋 The quoted entries of `key = [ ... ]` inside the `[workspace]` table of a manifest, wherever the list wraps.
fn workspace_list(manifest: &str, key: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let (mut inside, mut listing) = (false, false);
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            (inside, listing) = (line == "[workspace]", false);
            continue;
        }
        let opens = inside && !listing && line.strip_prefix(key).is_some_and(|rest| rest.trim_start().starts_with('='));
        if opens || (inside && listing) {
            let body = if opens { line.split_once('[').map_or("", |(_, rest)| rest) } else { line };
            entries.extend(body.split(']').next().unwrap_or_default().split('"').skip(1).step_by(2).map(str::to_owned));
            listing = !body.contains(']');
        }
    }
    entries
}

/// 🗂 The crates of the nested Cargo workspaces the root manifest declares in `[workspace] exclude` (entries without wildcards, each read once): the package of an excluded directory and the explicitly listed members of its `[workspace]` (a virtual workspace has no package of its own), each mapped to that directory's manifest; an entry without a manifest of its own names a folder of workspaces, whose direct child directories are read the same way; the tree is never walked beyond that.
pub fn declared_crates(root: &str, read: &dyn Fn(&str) -> Option<String>, children: &dyn Fn(&str) -> Vec<String>) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    let declared = workspace_list(root, "exclude").into_iter().filter(|entry| !entry.contains('*')).map(|entry| entry.trim_end_matches('/').to_owned());
    for directory in declared.flat_map(|directory| match read(&directory) {
        Some(_) => vec![directory],
        None => children(&directory).into_iter().map(|child| format!("{directory}/{child}")).collect(),
    }) {
        let Some(manifest) = read(&directory) else { continue };
        let workspace = format!("{directory}/Cargo.toml");
        let members = workspace_list(&manifest, "members").into_iter().filter(|member| !member.contains('*')).filter_map(|member| package_name(&read(&format!("{directory}/{}", member.trim_end_matches('/')))?));
        for name in package_name(&manifest).into_iter().chain(members) {
            if !rows.iter().any(|(known, _)| *known == name) {
                rows.push((name, workspace.clone()));
            }
        }
    }
    rows.sort();
    rows
}

/// 🧭 The workspace manifest of a source file: its nearest ancestor package, standalone when the root declares it, else the nearest ancestor `[workspace]`, else the root manifest; only ancestors are read.
pub fn file_workspace(file: &str, read: &dyn Fn(&str) -> Option<String>, declared: &[(String, String)]) -> String {
    let directories: Vec<&str> = file.split('/').collect::<Vec<_>>().into_iter().rev().skip(1).rev().collect();
    let mut chain: Vec<String> = (1..=directories.len()).rev().map(|count| directories[..count].join("/")).collect();
    chain.push(String::new());
    let Some(crate_at) = chain.iter().position(|directory| read(directory).and_then(|text| package_name(&text)).is_some()) else { return "Cargo.toml".into() };
    let name = package_name(&read(&chain[crate_at]).unwrap_or_default()).unwrap_or_default();
    if let Some((_, workspace)) = declared.iter().find(|(declared_name, _)| *declared_name == name) {
        return workspace.clone();
    }
    match chain[crate_at..].iter().find(|directory| read(directory).is_some_and(|text| has_workspace(&text))) {
        Some(directory) if !directory.is_empty() => format!("{directory}/Cargo.toml"),
        _ => "Cargo.toml".into(),
    }
}

/// 🧩 One package and harness contribution to a scheduled test.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub package: String,
    pub binary: String,
    pub filters: Vec<String>,
}

/// 🧺 Group selections in caller order and execute each exact filter once.
pub fn parts(selections: &[Selection]) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    for row in selections {
        if let Some(part) = parts.iter_mut().find(|part| part.package == row.package && part.binary == row.binary) {
            if !part.filters.contains(&row.filter) {
                part.filters.push(row.filter.clone());
            }
        } else {
            parts.push(Part { package: row.package.clone(), binary: row.binary.clone(), filters: vec![row.filter.clone()] });
        }
    }
    parts
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct CargoPolicy {
    list: ListPolicy,
    prefix: Vec<String>,
    verb: String,
    always: Vec<String>,
    artifact_format: String,
    exact: String,
}

#[derive(serde::Deserialize)]
struct ListPolicy { workspace: String, targets: Vec<String>, flag: String }

#[derive(serde::Deserialize)]
struct TestPolicy { cargo: CargoPolicy }
static CARGO: std::sync::LazyLock<CargoPolicy> = std::sync::LazyLock::new(|| serde_json::from_str::<TestPolicy>(include_str!("🔣️.json")).expect("test-rust policy").cargo);

/// 🧬 Canonical merge-group bytes shared with the repository scheduler's other implementations.
pub fn merge_material(workspace: &str, environment: &std::collections::BTreeMap<String, String>) -> Option<Vec<u8>> {
    let mut inputs = HashSet::new();
    if let Some(declaration) = environment.get("SEMIO_CARGO_RUNTIME_INPUTS") {
        for name in declaration.split(',') {
            let mut bytes = name.bytes();
            if !matches!(bytes.next(), Some(b'A'..=b'Z' | b'_')) || name.len() > 128 ||
                !bytes.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_') ||
                !environment.contains_key(name) || !inputs.insert(name) || inputs.len() > 32 {
                return None;
            }
        }
    }
    let stamp: Vec<_> = environment.iter().filter(|(key, _)| {
        matches!(key.as_str(), "RUSTFLAGS" | "RUSTDOCFLAGS" | "CARGO_ENCODED_RUSTFLAGS" | "RUSTC_WRAPPER" | "RUSTUP_TOOLCHAIN") ||
            ["CARGO_BUILD_", "CARGO_PROFILE_", "CARGO_TARGET_"].iter().any(|prefix| key.starts_with(prefix)) || inputs.contains(key.as_str())
    }).collect();
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Material<'a> {
        prefix: &'a [String], always: &'a [String], artifact_format: &'a str, workspace: &'a str, environment_stamp: String,
    }
    serde_json::to_vec(&Material { prefix: &CARGO.prefix, always: &CARGO.always, artifact_format: &CARGO.artifact_format,
        workspace, environment_stamp: serde_json::to_string(&stamp).ok()? }).ok()
}

/// 🏗️ Build the public Cargo invocation for all participating test parts.
pub fn arguments(test: Option<&str>, parts: &[Part]) -> Vec<String> {
    let mut args = CARGO.prefix.clone();
    args.extend(cargo_arguments(test, parts));
    args
}

fn cargo_arguments(test: Option<&str>, parts: &[Part]) -> Vec<String> {
    let mut args = vec![CARGO.verb.clone()];
    let mut packages = HashSet::new();
    let mut owners = std::collections::HashMap::new();
    let mut ambiguous = false;
    for part in parts {
        if packages.insert(&part.package) {
            args.extend(["-p".to_owned(), part.package.clone()]);
        }
        ambiguous |= owners.insert(&part.binary, &part.package).is_some_and(|previous| previous != &part.package);
    }
    match test {
        None => args.push("--lib".into()),
        Some(name) => args.extend(["--test".into(), name.into()]),
    }
    args.extend_from_slice(&CARGO.always);
    if ambiguous {
        args.push(CARGO.artifact_format.clone());
    }
    args.push("--".into());
    let mut seen = HashSet::new();
    args.extend(parts.iter().flat_map(|part| &part.filters).filter(|filter| seen.insert(*filter)).cloned());
    args.push(CARGO.exact.clone());
    args
}

pub struct HarnessEvidence<'a> {
    binary: &'a str,
    results: std::collections::HashMap<&'a str, Option<bool>>,
    line: Vec<u8>,
    limit: usize,
    discard: bool,
    active: bool,
    ran: bool,
}

impl<'a> HarnessEvidence<'a> {
    pub fn new(binary: &'a str, filters: &[&'a str]) -> Self {
        let longest = filters.iter().map(|name| name.len()).max().unwrap_or_default();
        Self { binary, results: filters.iter().map(|&name| (name, None)).collect(), line: Vec::new(), limit: longest.saturating_add(128).max(65536), discard: false, active: false, ran: false }
    }

    pub fn observe(&mut self, bytes: &[u8]) {
        for span in bytes.split_inclusive(|byte| *byte == b'\n') {
            let end = span.last() == Some(&b'\n');
            let content = &span[..span.len() - usize::from(end)];
            if !self.discard {
                if content.len() > self.limit.saturating_sub(self.line.len()) {
                    self.line.extend_from_slice(&content[..self.limit - self.line.len()]);
                    self.discard = true;
                } else {
                    self.line.extend_from_slice(content);
                }
            }
            if end {
                self.finish();
            }
        }
    }

    pub fn finish(&mut self) {
        if !self.discard {
            if let Ok(line) = std::str::from_utf8(&self.line) {
                let line = line.trim_end_matches('\r');
                if let Some(header) = line.trim_start().strip_prefix("Running ") {
                    self.active = harness_name(header).is_some_and(|name| normalize(name) == self.binary);
                    self.ran |= self.active;
                } else if line.trim_start().starts_with("Doc-tests ") {
                    self.active = false;
                } else if self.active {
                    if let Some((name, state)) = line.strip_prefix("test ").and_then(|line| line.split_once(" ... ")) {
                        if let Some(result) = self.results.get_mut(name) {
                            match state.split(',').next() {
                                Some("ok" | "ignored") if result.is_none() => *result = Some(true),
                                Some("FAILED") => *result = Some(false),
                                _ => {}
                            }
                        }
                    }
                }
            }
        } else if self.line.iter().copied().skip_while(u8::is_ascii_whitespace).take(7).eq(b"Running".iter().copied()) {
            self.active = false;
        }
        self.discard = false;
        self.line.clear();
    }

    /// 🚫️ The filters of a binary that ran without one test of that exact name: a filter matching zero tests is a failure, never a pass.
    pub fn unmatched(&self) -> Vec<&'a str> {
        if !self.ran { return Vec::new(); }
        let mut names: Vec<&'a str> = self.results.iter().filter(|(_, result)| result.is_none()).map(|(name, _)| *name).collect();
        names.sort_unstable();
        names
    }

    pub fn result(&self, name: &str) -> Option<bool> {
        self.results.get(name).copied().flatten()
    }
}

fn harness_name(header: &str) -> Option<&str> {
    let (_, path) = header.strip_suffix(')')?.rsplit_once(" (")?;
    let file = path.rsplit(['/', char::from(92)]).next()?;
    let stem = match file.rsplit_once('.') {
        Some((stem, suffix)) if suffix.eq_ignore_ascii_case("exe") => stem,
        _ => file,
    };
    let (name, hash) = stem.rsplit_once('-')?;
    (!hash.is_empty() && hash.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(name)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
