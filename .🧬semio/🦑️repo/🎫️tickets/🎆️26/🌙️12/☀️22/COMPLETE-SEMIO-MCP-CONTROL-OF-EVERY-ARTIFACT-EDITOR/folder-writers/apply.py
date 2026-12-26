#!/usr/bin/env python3
"""🤝️ Several writers on one folder (host only): a writer waits for the log lock instead of failing, the gateway holds one
turn per document from reading the stored record to saving over it, takes up what others wrote before it runs a command,
and answers a typed refusal when nothing was applied. python3 apply.py --root <tree> [--check] (safe to run twice)."""
import argparse
import pathlib
import re
import sys

OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
SYNC = OS + "🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/"
ROUTING = OS + "🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs"
PORT = OS + "🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs"

EDITS = [
    (SYNC + "🧹️compaction.rs", "fn wait_for_lock", [(
        """pub(super) fn lock_current(path: &Path) -> Result<File, TryLockError> {
    loop {""",
        """pub(super) fn lock_current(path: &Path) -> Result<File, TryLockError> {
    wait_for_lock(FOLDER_LOCK_PATIENCE, &mut || true, || lock_current_now(path))
}

/// ⏳️ How long a writer or reader waits for another one's lock on a folder log before it reports the log busy.
pub(super) const FOLDER_LOCK_PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// ⏳️ Repeats `attempt` with growing pauses until it holds its lock, `patience` ends or `keep_waiting` says stop.
pub(super) fn wait_for_lock<T>(patience: std::time::Duration, keep_waiting: &mut dyn FnMut() -> bool, mut attempt: impl FnMut() -> Result<T, TryLockError>) -> Result<T, TryLockError> {
    let started = std::time::Instant::now();
    let mut pause = std::time::Duration::from_millis(2);
    loop {
        match attempt() {
            Err(TryLockError::WouldBlock) if started.elapsed() < patience && keep_waiting() => std::thread::sleep(pause),
            outcome => return outcome,
        }
        pause = (pause * 2).min(std::time::Duration::from_millis(50));
    }
}

fn lock_current_now(path: &Path) -> Result<File, TryLockError> {
    loop {""")]),
    (SYNC + "🦀️.rs", "pub fn writer_turn", [
        (
            """    /// 🗜️ Writes the newest document as one full record when appended records follow its last one""",
            """    /// 🎟️ One writer's turn on `document_id`, held from reading the stored record to saving over it, so no other turn of this
    /// or another process slips between; dropping the file ends it, and so does the death of its process. `None` when
    /// `patience` ends or `keep_waiting` says stop first. The lock is the operating system's advisory file lock.
    pub fn writer_turn(&self, document_id: &str, patience: std::time::Duration, keep_waiting: &mut dyn FnMut() -> bool) -> std::io::Result<Option<std::fs::File>> {
        let directory = self.folder.join(".semio").join("turns");
        std::fs::create_dir_all(&directory)?;
        let name: String = semio_framework_hash::Sha256::digest(document_id.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect();
        let file = std::fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(directory.join(name))?;
        match compaction::wait_for_lock(patience, keep_waiting, || file.try_lock()) {
            Ok(()) => Ok(Some(file)),
            Err(std::fs::TryLockError::WouldBlock) => Ok(None),
            Err(std::fs::TryLockError::Error(error)) => Err(error),
        }
    }
    /// 🗜️ Writes the newest document as one full record when appended records follow its last one""",
        ),
        (
            """mod folder_durability_tests;""",
            """mod folder_durability_tests;
#[cfg(test)]
#[path = "../../🧪️tests/🤝️writers/🦀️.rs"]
mod folder_writer_laws;""",
        ),
    ]),
    (SYNC + "📖️archive-source.rs", "compaction::wait_for_lock", [
        ("""file.try_lock_shared().map_err(|error| io::Error::new(ErrorKind::WouldBlock, error))?;""",
         """compaction::wait_for_lock(compaction::FOLDER_LOCK_PATIENCE, &mut || !cancelled(), || file.try_lock_shared()).map_err(|error| io::Error::new(ErrorKind::WouldBlock, error))?;""", 2),
    ]),
    (SYNC + "📖️archive-source.rs", "use super::compaction;", [
        ("use std::fs::File;\n", "use super::compaction;\nuse std::fs::File;\n"),
    ]),
    (OS + "🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/🦀️.rs", "edits: edits.try_into()", [
        ("semio_os_spr::HistorySeal { state, edits, transitions: 0 }", "semio_os_spr::HistorySeal { state, edits: edits.try_into().expect(\"edit count fits usize\"), transitions: 0 }"),
    ]),
    (OS + "🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/appends.json", "growthBytesMax", [
        ('"documentSizes": [10, 10000]', '"documentSizes": [10, 10000],\n  "growthBytesMax": 8'),
    ]),
    (ROUTING, "fn take_up_folder_writes", [
        (
            """    fn persist_folder_guest(""",
            """    /// 📥️ Takes what another writer stored for `artifact_id` into its binding, so the next seeding loads it; true when the
    /// stored history is not the bound one.
    fn take_up_folder_writes(&self, folder: &std::path::Path, artifact_id: &str) -> Result<bool, Fault> {
        let held = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).and_then(|binding| Some((binding.document.clone()?, binding.archive.clone())));
        let Some((document, archive)) = held else { return Ok(false) };
        let storage = store::sync::FolderEventLogStorage::new(folder.to_path_buf());
        let stored = semio_framework_async::block_on(storage.read_snapshot(artifact_id)).map_err(|error| Fault { code: "folder.persistence".into(), message: format!("the stored document could not be read: {error}") })?;
        let Some((pack, spr, members)) = stored else { return Ok(false) };
        if store::sync::FolderEventLogStorage::same_history(&spr, &document.spr) && store::sync::FolderEventLogStorage::same_members(archive.as_deref().map(Vec::as_slice), members.as_deref()) {
            return Ok(false);
        }
        if let Some(binding) = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_mut(artifact_id) {
            binding.document = Some(Arc::new(SessionDocumentPair { pack, spr }));
            binding.archive = members.map(Arc::new);
        }
        Ok(true)
    }

    fn persist_folder_guest(""",
        ),
        (
            """        let Some(archive) = published else { return Err(Fault { code: "folder.persistence".into(), message: "persisted artifact changed; reopen the exact artifact before retrying".into() }); };""",
            """        let Some(archive) = published else { return Err(Fault { code: "folder.changed".into(), message: "another writer stored this document while the command ran; nothing was saved, and the next call reads the stored document".into() }); };""",
        ),
        (
            """        let take = carries_hub_inbound(&commands);
        let session_document = self.session_document_for(instance, &route);
        let hub_bound = self.hub.is_some() && session_document.is_some();""",
            """        let take = carries_hub_inbound(&commands);
        let mutates = commands.iter().any(|command| matches!(command, AppCommand::View(ViewRequest::Run { .. }) | AppCommand::ReplaceDocument { .. } | AppCommand::FrameworkHistory { .. } | AppCommand::HistoryVerb { .. } | AppCommand::ResolveConflict { .. } | AppCommand::SetMergePolicy { .. } | AppCommand::TransactionCommit { .. } | AppCommand::TransactionUndo { .. } | AppCommand::TransactionRedo { .. }));
        let mut _turn = None;
        if let (Some(folder), Some(artifact_id)) = (&self.folder, session_artifact_id.as_deref()) {
            if mutates {
                let storage = store::sync::FolderEventLogStorage::new(folder.clone());
                _turn = storage.writer_turn(artifact_id, std::time::Duration::from_secs(30), &mut || scope.checkpoint().is_ok()).map_err(|error| Fault { code: "folder.persistence".into(), message: format!("the writer turn of this folder could not be taken: {error}") })?;
                scope.checkpoint()?;
                if _turn.is_none() {
                    return Err(Fault { code: "folder.writer-busy".into(), message: "another writer holds this document; nothing was applied".into() });
                }
            }
            if self.take_up_folder_writes(folder, artifact_id)? && mutates {
                return Err(Fault { code: "folder.changed".into(), message: "another writer changed this document; nothing was applied, and the next call reads the stored document".into() });
            }
        }
        let session_document = self.session_document_for(instance, &route);
        let hub_bound = self.hub.is_some() && session_document.is_some();""",
        ),
        (
            """        let mutates = commands.iter().any(|command| matches!(command, AppCommand::View(ViewRequest::Run { .. }) | AppCommand::ReplaceDocument { .. } | AppCommand::FrameworkHistory { .. } | AppCommand::HistoryVerb { .. } | AppCommand::ResolveConflict { .. } | AppCommand::SetMergePolicy { .. } | AppCommand::TransactionCommit { .. } | AppCommand::TransactionUndo { .. } | AppCommand::TransactionRedo { .. }));
        let choices: Vec<GuestChoice>""",
            """        let choices: Vec<GuestChoice>""",
        ),
        (
            """                    if replaces || fault.code == semio_os_mcp_port::channel_port::HISTORY_MISMATCH_FAULT_CODE {""",
            """                    if replaces || fault.code == "folder.changed" || fault.code == semio_os_mcp_port::channel_port::HISTORY_MISMATCH_FAULT_CODE {""",
        ),
    ]),
    (PORT, '"folder.writer-busy"', [(
        """        "transaction.generation-mismatch" => GatewayError::new(GatewayErrorCode::RevisionConflict, fault.message.clone()),\n""",
        """        "folder.writer-busy" => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": "folder.writer-busy", "remedy": { "en": "Another writer of this folder is at work; nothing was applied. Call again.", "de": "Ein anderer Schreiber dieses Ordners arbeitet gerade; nichts wurde angewendet. Erneut aufrufen." } }))
            .retryable(),
        "folder.changed" => GatewayError::new(GatewayErrorCode::RevisionConflict, fault.message.clone())
            .with_details(serde_json::json!({ "faultCode": "folder.changed", "remedy": { "en": "Read the current revision and call again.", "de": "Die aktuelle Revision lesen und erneut aufrufen." } }))
            .retryable(),
        "transaction.generation-mismatch" => GatewayError::new(GatewayErrorCode::RevisionConflict, fault.message.clone()),\n""")]),
]
FILES = [(SYNC + "../../🧪️tests/🤝️writers/🦀️.rs", "laws.rs"), (SYNC + "../../🧪️tests/🤝️writers/🧫️fixtures/🤝️writers.json", "cases.json")]


DURABILITY = OS + "🏪️store/🔄️sync/🖥️native/🧪️tests/💾️durability/🦀️.rs"
SCRATCH = """use super::*;

/// 🗄️ The output root of one test: the folder `SEMIO_TEST_ARTIFACT_DIR` names, else one of its own below the system's
/// temporary folder, removed with this value.
struct ArtifactRoot(std::path::PathBuf, bool);

impl Drop for ArtifactRoot {
    fn drop(&mut self) {
        if self.1 {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

fn artifact_root() -> ArtifactRoot {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if let Some(named) = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR") {
        return ArtifactRoot(named.into(), false);
    }
    let path = std::env::temp_dir().join(format!("semio-durability-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&path).expect("temporary output root");
    ArtifactRoot(path, true)
}
"""
ROOT_LINE = re.compile(r'^( *)let (\w+) = std::path::PathBuf::from\(std::env::var\("SEMIO_TEST_ARTIFACT_DIR"\)\.(?:expect\("[^"]*"\)|unwrap\(\))\)(.*);$', re.M)


def scratch(source):
    """🗄️ Every durability test takes its root from one helper, so it needs no runner variable."""
    if "fn artifact_root" in source:
        return source
    source, found = ROOT_LINE.subn(lambda line: f"{line[1]}let scratch = artifact_root();\n{line[1]}let {line[2]} = scratch.0.clone(){line[3]};", source)
    if not found or source.count("SEMIO_TEST_ARTIFACT_DIR") != 0 or not source.startswith("use super::*;\n"):
        sys.exit(f"the durability tests name their root another way ({found} lines taken)")
    return source.replace("use super::*;\n", SCRATCH, 1)


LAW = [
    ("/// 🧷️ LAW: saving one more edit writes the same number of bytes for a short and for a long document, and reads back as the history a full rewrite holds.\n",
     "/// 🧷️ LAW: saving one more edit writes what the edit needs, whatever the document holds: for a short and a long document the bytes differ by at most\n/// `growthBytesMax`, the width of the variable-length numbers the record names (dictionary entries and edit ordinals, which grow with the logarithm of\n/// the edit count), and it reads back as the history a full rewrite holds.\n"),
    ('        assert!(grown.windows(2).all(|pair| pair[0] == pair[1]), "bytes written per edit for {}: {grown:?}", law["documentSizes"]);\n',
     '        let spread = grown.iter().max().unwrap() - grown.iter().min().unwrap();\n        assert!(spread <= law["growthBytesMax"].as_u64().unwrap(), "bytes written per edit for {}: {grown:?}", law["documentSizes"]);\n'),
]


def bounded(source):
    """📏️ The append law states its true bound instead of equality."""
    if "growthBytesMax" in source:
        return source
    for anchor, text in LAW:
        if source.count(anchor) != 1:
            sys.exit(f"anchor found {source.count(anchor)} times in the durability tests: {anchor[:90]!r}")
        source = source.replace(anchor, text)
    return source


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for relative, marker, edits in EDITS:
        path = options.root / relative
        source = next((text for planned_path, text, _ in reversed(planned) if planned_path == path), None)
        source = path.read_text(encoding="utf-8") if source is None else source
        if marker in source:
            print(f"applied already: {relative}")
            continue
        for anchor, text, *count in edits:
            expected = count[0] if count else 1
            if source.count(anchor) != expected:
                sys.exit(f"anchor found {source.count(anchor)} times, wanted {expected}, in {relative}: {anchor[:90]!r}")
            source = source.replace(anchor, text)
        planned.append((path, source, relative))
    path = options.root / DURABILITY
    before = next((text for planned_path, text, _ in reversed(planned) if planned_path == path), None)
    before = path.read_text(encoding="utf-8") if before is None else before
    after = bounded(scratch(before))
    if after != before:
        planned.append((path, after, DURABILITY))
    for target, name in FILES:
        content = (pathlib.Path(__file__).parent / name).read_text(encoding="utf-8")
        path = pathlib.Path(str(options.root / target).replace("📥️lifted/🔄️sync/../../", ""))
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            planned.append((path, content, target))
    for path, text, relative in planned:
        if not options.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print(f"{'would change' if options.check else 'changed'}: {relative}")


if __name__ == "__main__":
    main()
