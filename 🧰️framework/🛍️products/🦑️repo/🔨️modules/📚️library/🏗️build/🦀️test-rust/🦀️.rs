use std::collections::HashSet;

fn normalize(name: &str) -> String {
    name.replace('-', "_")
}

#[derive(serde::Deserialize)]
struct Metadata {
    workspace_members: HashSet<String>,
    packages: Vec<CargoPackage>,
}

#[derive(serde::Deserialize)]
struct CargoPackage {
    id: String,
    name: String,
    targets: Vec<CargoTarget>,
}

#[derive(serde::Deserialize)]
struct CargoTarget {
    name: String,
    kind: Vec<String>,
}

pub struct Package {
    name: String,
    lib: String,
    tests: Vec<String>,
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
            } else if lib.is_none() && target.kind.iter().any(|kind| matches!(kind.as_str(), "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro")) {
                lib = Some(target.name);
            }
        }
        output.push(Package { lib: lib.unwrap_or_else(|| normalize(&package.name)), name: package.name, tests });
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
    prefix: Vec<String>,
    verb: String,
    always: Vec<String>,
    artifact_format: String,
    exact: String,
}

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
    args.push(CARGO.verb.clone());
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
}

impl<'a> HarnessEvidence<'a> {
    pub fn new(binary: &'a str, filters: &[&'a str]) -> Self {
        let longest = filters.iter().map(|name| name.len()).max().unwrap_or_default();
        Self { binary, results: filters.iter().map(|&name| (name, None)).collect(), line: Vec::new(), limit: longest.saturating_add(128).max(65536), discard: false, active: false }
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
