//! 🧾️ The up-to-date record of a generated-source producer: the digest of the files its declared input patterns name and of the files below its declared output roots, kept under the cache, so a producer whose inputs hash as at its last successful run and whose outputs are present and unchanged is skipped without a process.
//! @see ../🧬️schema/generated.json

use super::{glob_match, policy, Producer};
use semio_framework_repo_cargo_lanes::normalize;
use semio_framework_hash::sha256_hex;
use semio_framework_repo_cargo_lanes::posix;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "🕸️imports/🦀️.rs"]
pub mod imports;

pub(crate) struct Files { pub(crate) found: BTreeSet<PathBuf>, pub(crate) budget: usize, pub(crate) externals: BTreeSet<String> }

impl Files {
    fn insert(&mut self, path: PathBuf) -> bool {
        if !self.found.contains(&path) { if self.budget == 0 { return false; } self.budget -= 1; self.found.insert(path); }
        true
    }
}

fn names(directory: &Path) -> Vec<(String, bool)> {
    let mut rows: Vec<(String, bool)> = std::fs::read_dir(directory).map(|entries| entries.flatten().map(|entry| (entry.file_name().to_string_lossy().into_owned(), entry.file_type().is_ok_and(|kind| kind.is_dir()))).collect()).unwrap_or_default();
    rows.sort();
    rows
}

fn skipped(name: &str) -> bool { policy()["skippedDirectories"].as_array().expect("skipped").iter().any(|skip| skip.as_str() == Some(name)) }

fn below(at: &Path, literal: bool, files: &mut Files) -> bool {
    match std::fs::symlink_metadata(at) {
        Err(_) => !literal || files.insert(at.to_owned()),
        Ok(facts) if facts.is_dir() => names(at).into_iter().filter(|(name, directory)| !(*directory && skipped(name))).all(|(name, _)| below(&at.join(name), literal, files)),
        Ok(_) => files.insert(at.to_owned()),
    }
}

fn descend(at: &Path, segments: &[&str], literal: bool, files: &mut Files) -> bool {
    let Some((head, rest)) = segments.split_first() else { return below(at, literal, files) };
    if *head == "**" { return descend(at, rest, literal, files) && names(at).into_iter().filter(|(name, directory)| *directory && !skipped(name)).all(|(name, _)| descend(&at.join(name), segments, literal, files)); }
    if head.contains(['*', '?']) {
        let wanted: Vec<char> = head.chars().collect();
        return names(at).into_iter().filter(|(name, _)| glob_match(&wanted, &name.chars().collect::<Vec<_>>())).all(|(name, _)| descend(&at.join(name), rest, literal, files));
    }
    descend(&at.join(head), rest, literal, files)
}

fn gather(root: &Path, patterns: &[String], files: &mut Files) -> bool {
    for pattern in patterns {
        let segments: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty() && *part != ".").collect();
        if !descend(root, &segments, !pattern.contains(['*', '?']), files) { return false; }
    }
    true
}

fn files_of(root: &Path, patterns: &[String], script: Option<&Path>) -> Option<Files> {
    let mut files = Files { found: BTreeSet::new(), budget: policy()["maximumInputFiles"].as_u64().expect("limit") as usize, externals: BTreeSet::new() };
    (gather(root, patterns, &mut files) && script.is_none_or(|script| imports::closure(root, script, &mut files))).then_some(files)
}

/// 🧾️ The salt and the content digest of every file a producer is stamped by, keyed by repository path; its aggregate digest is the one the record keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stamp { pub salt: String, pub files: BTreeMap<String, String> }

impl Stamp {
    /// 🔢️ The sha256 over the salt and the sorted `path\tdigest` rows.
    pub fn digest(&self) -> String {
        let rows: String = self.files.iter().map(|(path, sum)| format!("{path}\t{sum}\n")).collect();
        sha256_hex(format!("{}\n{rows}", self.salt).as_bytes())
    }

    fn json(&self) -> serde_json::Value { serde_json::json!({"digest": self.digest(), "salt": self.salt, "files": self.files}) }

    fn of(value: &serde_json::Value) -> Option<Self> {
        let files = value["files"].as_object()?.iter().map(|(path, sum)| sum.as_str().map(|sum| (path.clone(), sum.to_owned()))).collect::<Option<_>>()?;
        Some(Self { salt: value["salt"].as_str()?.to_owned(), files })
    }

    /// 🔍️ The paths whose digest differs, one per row prefixed `~` (changed), `+` (new) or `-` (gone), in path order.
    pub fn differences(&self, now: &Self) -> Vec<String> {
        let paths: BTreeSet<&String> = self.files.keys().chain(now.files.keys()).collect();
        paths.into_iter().filter_map(|path| match (self.files.get(path), now.files.get(path)) {
            (Some(before), Some(after)) if before != after => Some(format!("~{path}")),
            (None, Some(_)) => Some(format!("+{path}")),
            (Some(_), None) => Some(format!("-{path}")),
            _ => None,
        }).collect()
    }
}

fn stamp(root: &Path, files: &Files, salt: &str) -> Stamp {
    let mut rows: BTreeMap<String, String> = files.found.iter().map(|path| (path.strip_prefix(root).map_or_else(|_| posix(path), posix), std::fs::read(path).map_or_else(|_| "-".to_owned(), |bytes| sha256_hex(&bytes)))).collect();
    rows.extend(imports::rows(root, &files.externals));
    Stamp { salt: salt.to_owned(), files: rows }
}

fn salt(producer: &Producer) -> String { format!("{}\t{}", producer.target, producer.args.join(" ")) }

/// 📥️ The stamp of the declared input files of a producer and of the import closure of its script (a missing literal input counts as missing), or `None` when they are more files than the policy admits.
pub fn stamp_inputs(root: &Path, producer: &Producer) -> Option<Stamp> {
    let script = producer.args.first().map(|script| normalize(&root.join(&producer.cwd).join(script.trim_start_matches("./"))));
    files_of(root, &producer.inputs, script.as_deref()).map(|files| stamp(root, &files, &salt(producer)))
}

/// 📤️ The stamp of the files below the declared output roots of a producer, or `None` when it declares none or one is missing or they are more files than the policy admits.
pub fn stamp_outputs(root: &Path, producer: &Producer) -> Option<Stamp> {
    if producer.outputs.is_empty() || producer.outputs.iter().any(|path| std::fs::symlink_metadata(root.join(path)).is_err()) { return None; }
    let roots: Vec<String> = producer.outputs.iter().map(|path| path.trim_end_matches('/').to_owned()).collect();
    files_of(root, &roots, None).map(|files| stamp(root, &files, &salt(producer)))
}

/// 📥️ The digest of the stamp of the inputs of a producer.
pub fn inputs(root: &Path, producer: &Producer) -> Option<String> { stamp_inputs(root, producer).map(|stamp| stamp.digest()) }

/// 📤️ The digest of the stamp of the outputs of a producer.
pub fn outputs(root: &Path, producer: &Producer) -> Option<String> { stamp_outputs(root, producer).map(|stamp| stamp.digest()) }

fn file_of(directory: &Path, producer: &Producer) -> PathBuf {
    let readable: String = producer.id.chars().map(|character| if character.is_ascii_alphanumeric() || character == '-' { character } else { '_' }).collect();
    directory.join(format!("{readable}-{}.json", &sha256_hex(producer.id.as_bytes())[..8]))
}

fn read(directory: &Path, producer: &Producer) -> Option<(Stamp, Stamp)> {
    let row: serde_json::Value = serde_json::from_slice(&std::fs::read(file_of(directory, producer)).ok()?).ok()?;
    (row["version"] == policy()["recordVersion"] && row["id"] == producer.id.as_str()).then_some(())?;
    Some((Stamp::of(&row["inputs"])?, Stamp::of(&row["outputs"])?))
}

/// 💬️ Why a producer is not skipped: the message key of the schema and its values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason { pub key: &'static str, pub paths: Vec<String> }

fn why(key: &'static str, paths: Vec<String>) -> Option<Reason> { Some(Reason { key, paths }) }

/// ⏭️ `None` when the record of the producer under `directory` holds the stamp of its inputs now and the stamp of the outputs on disk now; otherwise why the producer must run: no record, a changed command, the paths whose input digest differs, a missing output root, or the paths whose output digest differs.
pub fn verdict(directory: &Path, root: &Path, producer: &Producer, inputs: Option<&Stamp>) -> Option<Reason> {
    let Some(inputs) = inputs else { return why("reasonUnstamped", Vec::new()) };
    let Some((recorded, written)) = read(directory, producer) else { return why("reasonNoRecord", Vec::new()) };
    if recorded.salt != inputs.salt { return why("reasonCommand", Vec::new()); }
    if &recorded != inputs { return why("reasonInputs", recorded.differences(inputs)); }
    let Some(now) = stamp_outputs(root, producer) else { return why("reasonOutputsMissing", Vec::new()) };
    if written != now { return why("reasonOutputs", written.differences(&now)); }
    None
}

/// 📝️ Records the stamp of the inputs a successful run started from and of the outputs it left, atomically.
pub fn record(directory: &Path, root: &Path, producer: &Producer, inputs: &Stamp) -> std::io::Result<()> {
    let Some(written) = stamp_outputs(root, producer) else { return match std::fs::remove_file(file_of(directory, producer)) { Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error), _ => Ok(()) } };
    std::fs::create_dir_all(directory)?;
    let target = file_of(directory, producer);
    let staged = target.with_extension(format!("tmp-{}", std::process::id()));
    std::fs::write(&staged, serde_json::json!({"version": policy()["recordVersion"], "id": producer.id, "inputs": inputs.json(), "outputs": written.json()}).to_string())?;
    std::fs::rename(&staged, &target)
}
