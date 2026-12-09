//! 🏗️ Native `new artifact|standard|subset|mutation|crates|leaves`: it validates the command line and the exact scaffold owner, writes the artifact
//! and standard roots itself and hands the scaffolds that need the builder and the crate carver (`subset`, `mutation`, `crates`, `leaves`) to the
//! TypeScript owner. Expectations of the scaffolds come from the retired TypeScript scaffolder (`🧪️tests/🧫️fixtures/🗿️scaffold-oracle/🔣️.json`).
//! @see 🧪️tests/🧫️fixtures/🗿️scaffold-oracle/🔣️.json

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// 📜️ The TypeScript owner of the scaffolds that keep their TypeScript custody.
pub const OWNER: &str = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️authoring/🎮️command/📜️script.ts";
const TICKET: &str = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM";
const DELEGATED: [&str; 4] = ["subset", "mutation", "crates", "leaves"];
const FLAGS: [&str; 18] = ["--verify", "--check-applied", "--oracle", "--dry-run", "--composite", "--text", "--binary", "--typescript", "--graphql", "--protobuf", "--json-schema", "--rust", "--no-test-rewrites", "--no-test-aggregate", "--inline-root-modules", "--family-crate", "--keep", "--explain"];
const VALUED_FLAGS: [&str; 7] = ["--backup=", "--sandbox=", "--base=", "--samples=", "--mutation-families=", "--lift=", "--target="];

/// 🗣️ One message in both supported languages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text { pub en: String, pub de: String }

impl Text {
    fn new(en: impl Into<String>, de: impl Into<String>) -> Self { Self { en: en.into(), de: de.into() } }

    /// 🖨️ Renders one language, or both when none was selected.
    pub fn render(&self, language: Option<&str>) -> String {
        match language { Some("en") => self.en.clone(), Some("de") => self.de.clone(), _ => format!("{} / {}", self.en, self.de) }
    }
}

/// 🧭️ The scaffolds this command writes itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Artifact, Standard }

/// 🚦️ What a validated command line does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    Usage,
    Delegate(Vec<String>),
    Scaffold { kind: Kind, owner: String, directory: String, dry_run: bool },
}

/// ✅ Admits the segments after `new`.
pub fn plan(segments: &[String]) -> Result<Plan, Text> {
    let Some(kind) = segments.first().map(String::as_str).filter(|kind| ["artifact", "standard", "subset", "mutation", "crates", "leaves"].contains(kind)) else { return Ok(Plan::Usage) };
    let rest = &segments[1..];
    let flags: Vec<&str> = rest.iter().map(String::as_str).filter(|word| word.starts_with("--")).collect();
    if let Some(flag) = flags.iter().find(|flag| !FLAGS.contains(flag) && !VALUED_FLAGS.iter().any(|prefix| flag.starts_with(prefix)) && !flag.starts_with("--hard=") && **flag != "--unmirror") {
        return Err(Text::new(format!("new {kind}: unknown option {flag}"), format!("new {kind}: unbekannte Option {flag}")));
    }
    if DELEGATED.contains(&kind) { return Ok(Plan::Delegate(segments.to_vec())); }
    let positional: Vec<&String> = rest.iter().filter(|word| !word.starts_with("--")).collect();
    let [owner, directory] = positional[..] else {
        return Err(Text::new(format!("new {kind}: expected an exact owner path and a new directory"), format!("new {kind}: ein exakter Eigentümerpfad und ein neues Verzeichnis werden erwartet")));
    };
    Ok(Plan::Scaffold { kind: if kind == "artifact" { Kind::Artifact } else { Kind::Standard }, owner: owner.clone(), directory: directory.clone(), dry_run: flags.contains(&"--dry-run") })
}

/// 📖️ The taxonomy vocabulary the scaffolds are named after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taxonomy {
    pub artifacts: String,
    pub standards: String,
    pub standard_prefix: Option<String>,
    pub rust_leaf: String,
    pub typescript_leaf: String,
    pub subsets: String,
    pub manifest: String,
}

impl Taxonomy {
    /// 📥️ Reads the vocabulary from a taxonomy document.
    pub fn from_json(document: &Value) -> Result<Self, Text> {
        let broken = || Text::new("The taxonomy lacks the scaffold vocabulary", "Der Taxonomie fehlt das Gerüst-Vokabular");
        let name = |key: &str| document[key].as_str().map(str::to_owned).ok_or_else(broken);
        let leaf = |kind: &str| {
            let id = document["componentFileKinds"][kind].as_str().ok_or_else(broken)?;
            let row = &document["fileKinds"][id];
            Ok::<_, Text>(format!("{}{}", row["emoji"].as_str().ok_or_else(broken)?, row["extensionChains"][0].as_str().ok_or_else(broken)?))
        };
        let manifest = document["subsetsManifestFileKindId"].as_str().ok_or_else(broken)?;
        let row = &document["fileKinds"][manifest];
        Ok(Self {
            artifacts: name("artifactsDirName")?,
            standards: name("standardsDirName")?,
            standard_prefix: document["standardDirPrefix"].as_str().filter(|prefix| !prefix.is_empty()).map(str::to_owned),
            rust_leaf: leaf("🦀️rust")?,
            typescript_leaf: leaf("🟦️typescript")?,
            subsets: name("subsetsDirName")?,
            manifest: format!("{}{}", row["emoji"].as_str().ok_or_else(broken)?, row["extensionChains"][0].as_str().ok_or_else(broken)?),
        })
    }

    /// 📥️ Reads the taxonomy the root project manifest locates.
    pub fn load(root: &Path) -> Result<Self, Text> {
        let failure = |reason: String| Text::new(format!("Workspace taxonomy cannot be read: {reason}"), format!("Die Workspace-Taxonomie ist nicht lesbar: {reason}"));
        let manifest: Value = serde_json::from_str(&std::fs::read_to_string(root.join("📋️project.json")).map_err(|error| failure(error.to_string()))?).map_err(|error| failure(error.to_string()))?;
        let locator = manifest["metadata"]["semio"]["taxonomy"].as_str().filter(|path| !path.is_empty() && !path.contains(['\\', '\0']) && !path.starts_with('/') && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")).ok_or_else(|| failure("metadata.semio.taxonomy".to_owned()))?;
        Self::from_json(&serde_json::from_str(&std::fs::read_to_string(root.join(locator)).map_err(|error| failure(error.to_string()))?).map_err(|error| failure(error.to_string()))?)
    }
}

/// 🛂️ Resolves a scaffold destination from the caller's exact physical owner and canonical leaf.
pub fn destination(root: &Path, kind: Kind, owner: &str, directory: &str, taxonomy: &Taxonomy) -> Result<String, Text> {
    let bad_owner = owner.is_empty() || owner.starts_with('/') || owner.chars().any(|character| character == '\\' || character < ' ')
        || owner.as_bytes().get(1) == Some(&b':') && owner.as_bytes()[0].is_ascii_alphabetic() || owner.split('/').any(|part| part.is_empty() || part == "." || part == "..");
    if bad_owner { return Err(Text::new("Scaffold owner must be an exact workspace-relative path", "Der Gerüst-Eigentümer muss ein exakter Pfad relativ zum Workspace sein")); }
    if directory.is_empty() || directory.chars().any(|character| matches!(character, '/' | ':' | '\\') || character < ' ') || directory == "." || directory == ".." {
        return Err(Text::new("Scaffold directory must be one canonical leaf", "Das Gerüst-Verzeichnis muss ein einzelner kanonischer Name sein"));
    }
    let inside = |path: &Path, base: &Path| std::fs::canonicalize(path).ok().and_then(|real| real.strip_prefix(base).map(Path::to_path_buf).ok());
    let base = std::fs::canonicalize(root).map_err(|error| Text::new(error.to_string(), error.to_string()))?;
    let owner_path = base.join(owner);
    if !owner_path.is_dir() { return Err(Text::new(format!("Scaffold owner is missing: {owner}"), format!("Der Gerüst-Eigentümer fehlt: {owner}"))); }
    if inside(&owner_path, &base).is_none_or(|physical| physical.as_os_str().is_empty()) {
        return Err(Text::new("Scaffold owner must be physically inside the workspace", "Der Gerüst-Eigentümer muss physisch im Workspace liegen"));
    }
    if let (Kind::Standard, Some(prefix)) = (kind, &taxonomy.standard_prefix) {
        if !directory.starts_with(prefix.as_str()) { return Err(Text::new(format!("Standard directory must start with {prefix}"), format!("Das Standard-Verzeichnis muss mit {prefix} beginnen"))); }
    }
    let collection = if kind == Kind::Artifact { &taxonomy.artifacts } else { &taxonomy.standards };
    let destination = format!("{owner}/{collection}/{directory}");
    let mut existing = base.join(&destination);
    while !existing.exists() { if !existing.pop() { break; } }
    if inside(&existing, &base).is_none() { return Err(Text::new("Scaffold destination must be physically inside the workspace", "Das Gerüst-Ziel muss physisch im Workspace liegen")); }
    Ok(destination)
}

fn rust_leaf(label: &str) -> String {
    format!("//! 🚧️ SCAFFOLD: {label} — generated by `repo ./📜️script.ts new …`, not implemented.\n//! @see {TICKET}\npub const SCAFFOLD: bool = true;\n")
}

fn typescript_leaf(label: &str) -> String {
    format!("// 🚧️ SCAFFOLD: {label} — generated by `repo ./📜️script.ts new …`, not implemented.\n// @see {TICKET}\nexport const SCAFFOLD = true;\n")
}

/// 🧾️ The files of one scaffold: relative path and content.
pub fn leaves(kind: Kind, destination: &str, taxonomy: &Taxonomy) -> Vec<(String, String)> {
    let (name, label) = match kind { Kind::Artifact => ("artifact", "artifact root (artifact() -> ArtifactDeclaration stub; mounts standards)"), Kind::Standard => ("standard", "standard root (standard() -> StandardDeclaration stub; mounts subsets)") };
    let mut rows = vec![
        (format!("{destination}/{}", taxonomy.rust_leaf), rust_leaf(label)),
        (format!("{destination}/{}", taxonomy.typescript_leaf), typescript_leaf(&format!("{name} root"))),
    ];
    if kind == Kind::Standard {
        let stripped: String = destination.rsplit('/').next().unwrap_or_default().chars().filter(char::is_ascii).collect();
        let manifest = serde_json::to_string_pretty(&json!({"standard": stripped, "subsets": {"*": {}}})).unwrap_or_default();
        rows.push((format!("{destination}/{}/{}", taxonomy.subsets, taxonomy.manifest), format!("{manifest}\n")));
    }
    rows
}

/// 📝️ What one scaffold wrote and what was already present.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome { pub created: Vec<String>, pub skipped: Vec<String> }

/// ✍️ Writes the leaves that are absent, never overwrites, and stops before the next file once cancellation is raised.
pub fn write(root: &Path, rows: &[(String, String)], dry_run: bool, cancelled: &dyn Fn() -> bool) -> Result<Outcome, Text> {
    let mut outcome = Outcome::default();
    for (relative, content) in rows {
        if cancelled() { return Err(Text::new("Scaffold cancelled", "Gerüst abgebrochen")); }
        let path = root.join(relative);
        let failure = |error: std::io::Error| Text::new(format!("{relative}: {error}"), format!("{relative}: {error}"));
        if path.exists() { outcome.skipped.push(relative.clone()); continue; }
        if !dry_run {
            if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(failure)?; }
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => std::io::Write::write_all(&mut file, content.as_bytes()).map_err(failure)?,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => { outcome.skipped.push(relative.clone()); continue; }
                Err(error) => return Err(failure(error)),
            }
        }
        outcome.created.push(relative.clone());
    }
    Ok(outcome)
}

/// 🔌 Runs this executable behind a tool-independent interface; returns its exit code.
pub trait Runner {
    fn run(&self, arguments: &[String], directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text>;
}

/// 🚪 Runs this very executable so its script route admits the invocation.
pub struct SelfRunner { pub executable: PathBuf }

impl Runner for SelfRunner {
    fn run(&self, arguments: &[String], directory: &Path, cancelled: &dyn Fn() -> bool) -> Result<i32, Text> {
        let failure = |error: std::io::Error| Text::new(format!("Cannot start the scaffold owner: {error}"), format!("Der Gerüst-Eigentümer konnte nicht gestartet werden: {error}"));
        let mut child = semio_framework_repo_workspace::spawn_command(&self.executable.to_string_lossy()).args(arguments).current_dir(directory).spawn().map_err(failure)?;
        loop {
            if let Some(status) = child.try_wait().map_err(failure)? { return Ok(status.code().unwrap_or(1)); }
            if cancelled() { let _ = child.kill(); let _ = child.wait(); return Ok(130); }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }
}

/// 🧾️ The usage lines in a language.
pub fn usage(language: Option<&str>) -> Vec<String> {
    let (first, next) = if language == Some("de") { ("Verwendung:", "   oder:") } else { ("usage:", "   or:") };
    let tail = [
        "artifact <owner-root> <new-artifact-dir>",
        "standard <artifact-root> <new-standard-dir>",
        "subset <standard-root> <new-subset-dir> [--dry-run]",
        "mutation <owner-mutation-root> <emoji-semantic-name> [--composite] [--text] [--binary] [--typescript] [--graphql] [--protobuf] [--json-schema] [--family-crate] [--dry-run]",
        "crates <artifact-package-dir> [--dry-run] [--explain] [--no-test-rewrites] [--no-test-aggregate] [--inline-root-modules] [--mutation-families=off|on|auto] [--lift=<module-path>,...] [--target=<files>/<bytes>/<lines>] [--hard=<files>/<bytes>/<lines>] [--backup=<dir>] [--verify [--oracle] [--keep] --sandbox=<dir>] | --check-applied [--base=<git-ref>] [--samples=<count>] [--keep] --sandbox=<dir>",
        "leaves <rust-file> [--dry-run] [--json-schema]",
    ];
    tail.iter().enumerate().map(|(index, line)| format!("{} repo new {line}", if index == 0 { first } else { next })).collect()
}

/// ▶️ Runs `new` and returns the process exit code.
pub fn run(root: &Path, language: Option<&str>, segments: &[String], runner: &dyn Runner, cancelled: &dyn Fn() -> bool, out: &dyn Fn(&str)) -> i32 {
    let fail = |text: &Text| { eprintln!("{}", text.render(language)); 1 };
    match plan(segments) {
        Err(error) => fail(&error),
        Ok(Plan::Usage) => { for line in usage(language) { eprintln!("{line}"); } 1 }
        Ok(Plan::Delegate(words)) => {
            eprintln!("[new] {} (Ctrl+C)", Text::new(format!("{} runs in the TypeScript owner", words[0]), format!("{} läuft im TypeScript-Eigentümer", words[0])).render(language));
            let mut arguments = vec![root.join(OWNER).to_string_lossy().into_owned(), "new".to_owned()];
            arguments.extend(words);
            match runner.run(&arguments, root, cancelled) { Ok(code) => code, Err(error) => fail(&error) }
        }
        Ok(Plan::Scaffold { kind, owner, directory, dry_run }) => {
            let result = Taxonomy::load(root).and_then(|taxonomy| {
                let target = destination(root, kind, &owner, &directory, &taxonomy)?;
                let outcome = write(root, &leaves(kind, &target, &taxonomy), dry_run, cancelled)?;
                Ok((target, outcome))
            });
            match result {
                Err(error) if cancelled() => { eprintln!("{}", error.render(language)); 130 }
                Err(error) => fail(&error),
                Ok((target, outcome)) => {
                    let german = language == Some("de");
                    let verb = match (dry_run, german) { (true, false) => "would create", (false, false) => "created", (true, true) => "würde anlegen", (false, true) => "angelegt" };
                    out(&if german { format!("new: {target} — {verb} {} Datei(en), {} bereits vorhanden.", outcome.created.len(), outcome.skipped.len()) } else { format!("new: {target} — {verb} {} file(s), {} already present.", outcome.created.len(), outcome.skipped.len()) });
                    for path in &outcome.created { out(&format!("  {} {path}", if dry_run { "+ (dry-run)" } else { "+" })); }
                    0
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
