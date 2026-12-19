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

pub use overlay::{override_name, Placement};

/// 🗺️ Runs Stage lock or bounded Cargo commands within their shared physical overlay.
pub fn run_selected(
    root: &Path,
    stage_path: &Path,
    placement: &Placement<'_>,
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
    let (staged_files, staged_directories) = match &tree {
        Some(tree) => {
            let current = source::scan(&stage_path.join("tree"), tree, false, cancelled)?;
            (current.files, current.directories)
        }
        None => (BTreeMap::new(), Default::default()),
    };
    let hashes = staged_files.iter().map(|(path, (_, bytes))| (path.as_str(), sha256_hex(bytes))).collect();
    if !document.changes_manifests(&hashes)? && matches!(operation, ingress::Operation::Lock) {
        return Some(answer(Path::new(""), "passed", vec![text(language, "none.lock", &[])]));
    }
    let tree = tree?;
    if !document.deletes.is_empty() { return None; }
    let compiler = match operation {
        ingress::Operation::Cargo { kind, targets, .. } if kind.compiler() => Some((*kind, targets.as_slice())),
        _ => None,
    };
    let mut manifests = staged_files.iter().filter(|(path, _)| path.rsplit('/').next() == Some(MANIFEST));
    let staged_manifest = manifests.next();
    if manifests.next().is_some() { return None; }
    let manifest_path = match (staged_manifest, operation) {
        (Some((path, _)), ingress::Operation::Cargo { manifest, .. }) if path.as_str() != *manifest => return None,
        (Some((path, _)), _) => path.as_str(),
        (None, ingress::Operation::Cargo { manifest, .. }) if compiler.is_some() => *manifest,
        _ => return None,
    };
    let manifest_prior = staged_manifest.map(|(_, (facts, _))| facts);
    let directory = manifest_path.rsplit_once('/').map_or("", |(parent, _)| parent);
    let lock_path = if directory.is_empty() { LOCK.to_owned() } else { format!("{directory}/{LOCK}") };
    if document.bases.keys().any(|name| name != manifest_path && name != &lock_path && !staged_files.contains_key(name)) {
        return None;
    }
    let lock_prior = staged_files.get(&lock_path);
    let checkout_root = Workspace::new(&root).ok()?;
    let working = root.join(directory);
    if stage_path.starts_with(&working) { return None; }
    let checkout = if directory.is_empty() { checkout_root } else { checkout_root.anchored_directory(directory, cancelled).ok()? };
    let sources = source::scan(&working, &checkout, true, cancelled)?;
    let live_manifest = &sources.files.get(MANIFEST)?.1;
    let manifest = staged_manifest.map_or(live_manifest, |(_, (_, bytes))| bytes);
    sources.cargo_scope(manifest, !directory.is_empty(), cancelled)?;
    let mut extra = staged_files.iter().filter(|(path, _)| path.as_str() != manifest_path && *path != &lock_path);
    let replacements = if compiler.is_some() {
        let lock = lock_prior.or_else(|| sources.files.get(LOCK))?;
        if source::verify_dependency_free_lock(manifest, &lock.1, cancelled) != Some(Ok(())) { return None; }
        sources.staged_rust_replacements(directory, &document, extra.map(|(path, (_, bytes))| (path.as_str(), bytes.as_slice())), cancelled)?
    } else {
        if extra.next().is_some() { return None; }
        BTreeMap::new()
    };
    let destination = if directory.is_empty() || !matches!(operation, ingress::Operation::Lock) { None }
        else { Some(tree.anchored_directory(directory, cancelled).ok()?) };
    let overlay_path = overlay::path(&root, &stage_path, &document.lane, placement, cancelled)?;
    let cargo_directory = if matches!(operation, ingress::Operation::Cargo { .. }) { directory } else { "" };
    let overlay = overlay::create(&overlay_path, cargo_directory, &sources, manifest, lock_prior.map(|(_, bytes)| bytes.as_slice()), &replacements, cancelled)?;
    let custody = || {
        let stage_named = Workspace::new(&stage_path)?.root_identity()? == owner.root_identity()?;
        let tree_named = owner.anchored_directory("tree", cancelled)?.root_identity()? == tree.root_identity()?;
        let overlay_named = Workspace::new(&overlay.path)?.root_identity()? == overlay.workspace.root_identity()?;
        let stage_current = owner.entry_facts("stage.json", cancelled)?.as_ref() == Some(&document_prior)
            && tree.entry_facts(manifest_path, cancelled)?.as_ref() == manifest_prior;
        if stage_named && tree_named && overlay_named && stage_current && overlay.lock.verify().is_ok() { return Ok(()); }
        Err(fs::Error { kind: fs::ErrorKind::Conflict, path: stage_label.clone(), detail: "Stage source changed".into(), recovery_path: None })
    };
    if let ingress::Operation::Cargo { store, configuration, args, .. } = operation {
        let absolute = overlay.path.join(manifest_path);
        let argv = if let Some((kind, targets)) = compiler { ingress::compiler_arguments(kind, targets, absolute.to_str()?) }
            else { args.iter().map(String::as_str).collect::<Vec<_>>() };
        notice(&text(language, "progress.cargo", &[("arguments", &args.join(" ")), ("store", store), ("configuration", configuration)]));
        if cancelled() { return Some(answer(&overlay.path, "cancelled", Vec::new())); }
        let checked_paths = || [manifest_path, lock_path.as_str()].into_iter().chain(staged_files.keys().map(String::as_str)
            .filter(|path| *path != manifest_path && *path != lock_path));
        let stage_inputs_held = || source::scan(&stage_path.join("tree"), &tree, false, cancelled)
            .is_some_and(|current| current.files == staged_files && current.directories == staged_directories);
        let compiler_inputs = || {
            checked_paths().map(|path| overlay.workspace.entry_facts(path, cancelled).ok().flatten()).collect::<Vec<_>>()
        };
        let proof = compiler.map(|_| compiler_inputs());
        let changed = || answer(&overlay.path, "failed", vec![text(language, "cargo.source-changed", &[])]);
        if proof.as_ref().is_some_and(|facts| facts.iter().any(Option::is_none) || custody().is_err() || !stage_inputs_held()) {
            return Some(if cancelled() { cancellation() } else { changed() });
        }
        let outcome = cargo(&overlay.path, &argv);
        if cancelled() { return Some(answer(&overlay.path, "cancelled", Vec::new())); }
        if proof.as_ref().is_some_and(|before| *before != compiler_inputs() || custody().is_err() || !stage_inputs_held()
            || !sources.still_current(&working, &checkout, cancelled))
        {
            return Some(if cancelled() { cancellation() } else { changed() });
        }
        let output = outcome.output.split('\n').filter(|line| !line.is_empty()).collect::<Vec<_>>();
        let tail = output[output.len().saturating_sub(ingress::tail_lines())..].iter().map(|line| (*line).to_owned()).collect();
        return Some(answer(&overlay.path, if outcome.status == Some(0) { "passed" } else { "failed" }, tail));
    }
    notice(&text(language, "progress.lock.scan", &[]));
    notice(&text(language, "progress.lock.affected", &[("affected", "1"), ("total", "1")]));
    let plan = LockPlan { regenerate: vec![".".into()], remove: Vec::new(), total: 1 };
    notice(&text(language, "progress.lock", &[("workspace", "."), ("index", "1"), ("count", "1")]));
    let result = execution::execute(&plan, cancelled, |_, _, _, args| cargo(&overlay.path, args), |path| observe(&overlay.workspace, path, max_file, cancelled)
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
