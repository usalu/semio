#!/usr/bin/env python3
"""🚪️ One writer gate per folder log, `.semio/events.lock`, held by every writer while it appends: the native ones and the
browser shell's dev server, which appended without any lock and could cut off another writer's record. Goes after
folder-writers. python3 apply.py --root <tree> [--check] (safe to run twice)."""
import argparse
import pathlib
import sys

OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
SYNC = OS + "🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/"
TESTS = OS + "🏪️store/🔄️sync/🖥️native/🧪️tests/🤝️writers/"
LOG = OS + "🧑‍💻dev/🔌️vite-plugins/🗄️backbone-storage/📜️event-log/🟦️.ts"


def gate(error):
    return f"let _gate = compaction::gate(&self.event_path()).map_err(|error| {error})?;\n        "


BUSY = 'semio_os_vcs::VcsError::Backbone(format!("folder event writer busy: {error}"))'
SHORT = 'backbone(format!("folder event writer busy: {error}"))'
EDITS = [
    (SYNC + "🧹️compaction.rs", "fn gate(", [(
        "/// ⏳️ How long a writer or reader waits",
        """/// 🚪️ The writer gate of a folder log: a file beside it that every writer holds while it appends, the script writer of the
/// browser shell's dev server included. Dropping the file, or the death of its process, opens it.
pub(super) fn gate(path: &Path) -> Result<File, TryLockError> {
    let file = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(path.with_file_name("events.lock")).map_err(TryLockError::Error)?;
    wait_for_lock(FOLDER_LOCK_PATIENCE, &mut || true, || file.try_lock())?;
    Ok(file)
}

/// ⏳️ How long a writer or reader waits""", 1)]),
    (SYNC + "🦀️.rs", "compaction::gate(", [
        (f"let mut file = compaction::lock_current(&self.event_path()).map_err(|error| {BUSY})?;", gate(BUSY) + f"let mut file = compaction::lock_current(&self.event_path()).map_err(|error| {BUSY})?;", 2),
        (f"let mut file = compaction::lock_current(&self.event_path()).map_err(|error| {SHORT})?;", gate(SHORT) + f"let mut file = compaction::lock_current(&self.event_path()).map_err(|error| {SHORT})?;", 2),
        ("""mod folder_writer_laws;""", """mod folder_writer_laws;
#[cfg(test)]
#[path = "../../🧪️tests/🤝️writers/🚪️gate/🦀️.rs"]
mod folder_gate_laws;""", 1),
    ]),
    (SYNC + "📦️blob-batch.rs", "compaction::gate(", [
        ("pub struct NativeFolderBlobBatch<'a>{_guard:", "pub struct NativeFolderBlobBatch<'a>{_gate:File,_guard:", 1),
        ("let mut file=OpenOptions::new().create(true).read(true).write(true).open(path)?;", "let _gate=super::compaction::gate(&path).map_err(|error|io::Error::new(ErrorKind::WouldBlock,error))?;let mut file=OpenOptions::new().create(true).read(true).write(true).open(path)?;", 1),
        ("Ok(NativeFolderBlobBatch{_guard:guard,", "Ok(NativeFolderBlobBatch{_gate,_guard:guard,", 1),
    ]),
    (LOG, "events.lock", [
        ('import { dirname, join } from "node:path";\n',
         'import { dirname, join } from "node:path";\nimport { preparePersistentPhysicalLockV1 } from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";\n', 1),
        ("/** 📍️ The canonical event log path", """/** ⏳️ How long an append waits for another writer of the folder; the native writers wait as long. */
export const FOLDER_EVENT_LOCK_PATIENCE_MS = 10_000;

/** 🚪️ Runs `operation` while this process holds the writer gate of the log at `path` (`events.lock` beside it), which every native writer holds too. Nothing is written without it: a runtime without system file locks refuses here. */
export function withFolderWriterGate<T>(path: string, operation: () => T, patienceMs = FOLDER_EVENT_LOCK_PATIENCE_MS): T {
  const gate = preparePersistentPhysicalLockV1(join(dirname(path), "events.lock"));
  try {
    const deadline = Date.now() + patienceMs;
    const pause = new Int32Array(new SharedArrayBuffer(4));
    while (!gate.tryLock("exclusive")) {
      if (Date.now() >= deadline) throw new Error("folder event log: another writer holds the folder, nothing was written / Ein anderer Schreiber hält den Ordner, es wurde nichts geschrieben");
      Atomics.wait(pause, 0, 0, 5);
    }
    gate.verify();
    return operation();
  } finally {
    gate.close();
  }
}

/** 📍️ The canonical event log path""", 1),
        ("export function appendArchive(path: string, documentId: string, schema: string, archive: Uint8Array): void {\n",
         "export function appendArchive(path: string, documentId: string, schema: string, archive: Uint8Array): void {\n  withFolderWriterGate(path, () => appendRecord(path, documentId, schema, archive));\n}\n\nfunction appendRecord(path: string, documentId: string, schema: string, archive: Uint8Array): void {\n", 1),
        ("if (replaced) return appendArchive(path, documentId, schema, archive);", "if (replaced) return appendRecord(path, documentId, schema, archive);", 1),
    ]),
]
FILES = [(TESTS + "🚪️gate/🦀️.rs", "laws.rs"), (TESTS + "✍️writer.ts", "writer.ts")]


def main():
    arguments = argparse.ArgumentParser()
    arguments.add_argument("--root", required=True, type=pathlib.Path)
    arguments.add_argument("--check", action="store_true")
    options = arguments.parse_args()
    planned = []
    for relative, marker, edits in EDITS:
        path = options.root / relative
        source = path.read_text(encoding="utf-8")
        if marker in source:
            print(f"applied already: {relative}")
            continue
        for anchor, text, expected in edits:
            if source.count(anchor) != expected:
                sys.exit(f"anchor found {source.count(anchor)} times, wanted {expected}, in {relative}: {anchor[:90]!r}")
            source = source.replace(anchor, text)
        planned.append((path, source, relative))
    for target, name in FILES:
        content = (pathlib.Path(__file__).parent / name).read_text(encoding="utf-8")
        path = options.root / target
        if not path.is_file() or path.read_text(encoding="utf-8") != content:
            planned.append((path, content, target))
    for path, text, relative in planned:
        if not options.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        print(f"{'would change' if options.check else 'changed'}: {relative}")


if __name__ == "__main__":
    main()
