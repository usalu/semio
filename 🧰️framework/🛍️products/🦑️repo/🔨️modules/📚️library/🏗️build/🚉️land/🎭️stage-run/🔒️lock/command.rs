//! 🚪 Runs eligible Stage workspace commands through the existing Cargo owner.

use super::{document::{Document, observe}, execution::{self, ChildResult, Operation}, ingress, overlay, plan::LockPlan,
    publication::{self, Publication}, source};
use semio_framework_filesystem_workspace::{self as fs, Workspace};
use semio_framework_hash::sha256_hex;
use serde::Serialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path, sync::LazyLock, time::Instant};

static TEXTS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("../📖️texts/🔣️.json")).expect("Stage texts"));
const LOCK: &str = "Cargo.lock";
const MANIFEST: &str = "Cargo.toml";

#[derive(Serialize)]
pub struct ResultDocument {
    version: u8,
    command: &'static str,
    stage: String,
    overlay: String,
    pub status: &'static str,
    #[serde(serialize_with = "seconds_json")]
    seconds: f64,
    lines: Vec<String>,
}

fn seconds_json<S: serde::Serializer>(seconds: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    if seconds.fract() == 0.0 { serializer.serialize_u64(*seconds as u64) }
    else { serializer.serialize_f64(*seconds) }
}

fn text(language: &str, key: &str, values: &[(&str, &str)]) -> String {
    let mut line = TEXTS["messages"][key][language].as_str().expect("Stage message").to_owned();
    for (name, value) in values { line = line.replace(&format!("{{{name}}}"), value); }
    line
}

impl ResultDocument {
    /// 📣 Renders the established Stage result and its documented verdict line.
    pub fn render(&self, language: &str, json: bool) -> String {
        if json { return serde_json::to_string_pretty(self).expect("Stage result"); }
        let last = text(language, &format!("verdict.{}", self.status), &[("command", self.command), ("seconds", &self.seconds.to_string())]);
        self.lines.iter().map(String::as_str).chain([last.as_str()]).collect::<Vec<_>>().join("\n")
    }

    /// 🚦 Returns the public Stage verdict exit status.
    pub fn code(&self) -> i32 {
        match self.status { "passed" => 0, "cancelled" => 130, _ => 1 }
    }
}

/// 🗝️ Runs Cargo and commits a native lockfile for a fully observed standalone workspace.
pub fn run(
    root: &Path,
    stage_path: &Path,
    base: Option<&Path>,
    language: &str,
    cancelled: &dyn Fn() -> bool,
    notice: impl FnMut(&str),
    cargo: impl FnMut(&Path, &[&str]) -> ChildResult,
) -> Option<ResultDocument> {
    run_selected(root, stage_path, base, language, &ingress::Operation::Lock, cancelled, notice, cargo)
}

/// 🗺️ Runs Stage lock or a bounded Cargo metadata query within their shared physical overlay.
pub fn run_selected(
    root: &Path,
    stage_path: &Path,
    base: Option<&Path>,
    language: &str,
    operation: &ingress::Operation<'_>,
    cancelled: &dyn Fn() -> bool,
    mut notice: impl FnMut(&str),
    mut cargo: impl FnMut(&Path, &[&str]) -> ChildResult,
) -> Option<ResultDocument> {
    let begin = Instant::now();
    let stage_label = stage_path.to_str()?.to_owned();
    let answer = |location: &Path, status, lines| ResultDocument {
        version: 1, command: operation.name(), stage: stage_label.clone(), overlay: location.to_string_lossy().into_owned(), status,
        seconds: (begin.elapsed().as_secs_f64() * 10.0).round() / 10.0, lines,
    };
    let cancellation = || answer(Path::new(""), "cancelled", Vec::new());
    if cancelled() { return Some(cancellation()); }
    let root = overlay::canonical(root)?;
    let stage_path = overlay::canonical(stage_path)?;
    if root.starts_with(&stage_path) { return None; }
    let owner = Workspace::new(&stage_path).ok()?;
    let max_file = source::bound("maximumFileBytes");
    let (document_prior, bytes) = observe(&owner, "stage.json", max_file, cancelled).ok()??;
    let document = Document::parse(&bytes)?;
    let tree = if owner.entry_facts("tree", cancelled).ok()?.is_some() {
        Some(owner.anchored_directory("tree", cancelled).ok()?)
    } else { None };
    let staged_files = match &tree {
        Some(tree) => source::scan(&stage_path.join("tree"), tree, false, cancelled)?.files,
        None => BTreeMap::new(),
    };
    let hashes = staged_files.iter().map(|(path, (_, bytes))| (path.as_str(), sha256_hex(bytes))).collect();
    if !document.changes_manifests(&hashes)? && matches!(operation, ingress::Operation::Lock) {
        return Some(answer(Path::new(""), "passed", vec![text(language, "none.lock", &[])]));
    }
    let tree = tree?;
    if !document.deletes.is_empty() { return None; }
    let mut manifests = staged_files.iter().filter(|(path, _)| path.rsplit('/').next() == Some(MANIFEST));
    let (manifest_path, (manifest_prior, manifest)) = manifests.next()?;
    if manifests.next().is_some() { return None; }
    if matches!(operation, ingress::Operation::Metadata { manifest, .. } if *manifest != manifest_path.as_str()) {
        return None;
    }
    let directory = manifest_path.rsplit_once('/').map_or("", |(parent, _)| parent);
    let lock_path = if directory.is_empty() { LOCK.to_owned() } else { format!("{directory}/{LOCK}") };
    if staged_files.keys().chain(document.bases.keys()).any(|name| name != manifest_path && name != &lock_path) {
        return None;
    }
    let lock_prior = staged_files.get(&lock_path);
    let checkout_root = Workspace::new(&root).ok()?;
    let working = root.join(directory);
    if stage_path.starts_with(&working) { return None; }
    let checkout = if directory.is_empty() { checkout_root } else { checkout_root.anchored_directory(directory, cancelled).ok()? };
    let sources = source::scan(&working, &checkout, true, cancelled)?;
    sources.cargo_scope(manifest, !directory.is_empty(), cancelled)?;
    let destination = if directory.is_empty() { None } else { Some(tree.anchored_directory(directory, cancelled).ok()?) };
    let overlay_path = overlay::path(&root, &stage_path, &document.lane, base?)?;
    let cargo_directory = if matches!(operation, ingress::Operation::Metadata { .. }) { directory } else { "" };
    let overlay = overlay::create(&overlay_path, cargo_directory, &sources, manifest, lock_prior.map(|(_, bytes)| bytes.as_slice()), cancelled)?;
    if let ingress::Operation::Metadata { store, configuration, args, .. } = operation {
        notice(&text(language, "progress.cargo", &[("arguments", &args.join(" ")), ("store", store), ("configuration", configuration)]));
        let argv = args.iter().map(String::as_str).collect::<Vec<_>>();
        let outcome = cargo(&overlay.path, &argv);
        if cancelled() { return Some(answer(&overlay.path, "cancelled", Vec::new())); }
        let output = outcome.output.split('\n').filter(|line| !line.is_empty()).collect::<Vec<_>>();
        let tail = output[output.len().saturating_sub(ingress::tail_lines())..].iter().map(|line| (*line).to_owned()).collect();
        return Some(answer(&overlay.path, if outcome.status == Some(0) { "passed" } else { "failed" }, tail));
    }
    notice(&text(language, "progress.lock.scan", &[]));
    notice(&text(language, "progress.lock.affected", &[("affected", "1"), ("total", "1")]));
    let plan = LockPlan { regenerate: vec![".".into()], remove: Vec::new(), total: 1 };
    let result = execution::execute(&plan, cancelled, |operation, _, _, args| {
        if operation == Operation::Update {
            notice(&text(language, "progress.lock", &[("workspace", "."), ("index", "1"), ("count", "1")]));
        }
        cargo(&overlay.path, args)
    }, |path| observe(&overlay.workspace, path, max_file, cancelled)
        .map_err(|error| error.detail)?.map(|(_, bytes)| bytes).ok_or_else(|| "Cargo.lock".into()),
        |_, bytes| source::verify_dependency_free_lock(manifest, bytes, cancelled));
    let mut ready = match result {
        Ok(ready) => ready,
        Err(execution::Error::Cancelled) => return Some(answer(&overlay.path, "cancelled", Vec::new())),
        Err(execution::Error::Child { operation, status, output, .. }) => {
            let mut last = output.lines().filter(|line| !line.is_empty()).rev().take(3).collect::<Vec<_>>();
            last.reverse();
            let detail = last.join(" | ").chars().take(300).collect::<String>();
            let status = status.map(|value| value.to_string()).unwrap_or_else(|| "-".into());
            let line = match operation {
                Operation::Update => text(language, "lock.failed", &[("workspace", "."), ("status", &status), ("detail", &detail)]),
                Operation::Verify => text(language, "lock.unresolved", &[("file", MANIFEST), ("item", LOCK), ("code", &detail)]),
            };
            return Some(answer(&overlay.path, "failed", vec![line]));
        }
        Err(execution::Error::ReadLock { path, detail }) => return Some(answer(&overlay.path, "failed",
            vec![text(language, "lock.unresolved", &[("file", MANIFEST), ("item", &path), ("code", &detail)])])),
    };
    let (_, bytes) = ready.writes.pop()?;
    let custody = || {
        let stage_named = Workspace::new(&stage_path)?.root_identity()? == owner.root_identity()?;
        let overlay_named = Workspace::new(&overlay.path)?.root_identity()? == overlay.workspace.root_identity()?;
        let stage_current = owner.entry_facts("stage.json", cancelled)?.as_ref() == Some(&document_prior)
            && tree.entry_facts(manifest_path, cancelled)?.as_ref() == Some(manifest_prior);
        if stage_named && overlay_named && stage_current && overlay.lock.verify().is_ok() { return Ok(()); }
        Err(fs::Error { kind: fs::ErrorKind::Conflict, path: stage_label.clone(), detail: "Stage source changed".into(), recovery_path: None })
    };
    if cancelled() { return Some(answer(&overlay.path, "cancelled", Vec::new())); }
    let unchanged = sources.still_current(&working, &checkout, cancelled);
    if cancelled() { return Some(answer(&overlay.path, "cancelled", Vec::new())); }
    let staged = if unchanged && custody().is_ok() {
        publication::write(Publication {
            stage: &owner, tree: destination.as_ref().unwrap_or(&tree), path: &lock_path, document, document_prior: &document_prior, lock_prior,
            live_lock: sources.files.get(LOCK).map(|(_, bytes)| bytes.as_slice()),
        }, &bytes, &custody)
    } else { Err("Stage source changed".into()) };
    let (status, line) = match staged {
        Ok(true) => ("passed", text(language, "lock.staged", &[("path", &lock_path)])),
        Ok(false) => ("passed", text(language, "lock.current", &[("path", &lock_path)])),
        Err(_detail) if cancelled() => return Some(answer(&overlay.path, "cancelled", Vec::new())),
        Err(detail) => ("failed", text(language, "lock.unresolved", &[("file", MANIFEST), ("item", LOCK), ("code", &detail)])),
    };
    Some(answer(&overlay.path, status, vec![line]))
}
