#!/usr/bin/env python3
"""🧵️Brings the live folder storage (folder_record with readback, compaction, the lifted native storage, its durability laws) into the build copy as one unit, plus the actor's and the crate root's own lines. `--list` names the files it touches."""
import pathlib, shutil, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio"); COPY = LIVE / ".cache/native-mcp/src"
S = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/"
N = S + "🖥️native/"; L = N + "📥️lifted/🔄️sync/"; A = N + "🎭️actor/"; D = N + "🧪️tests/💾️durability/"
WHOLE = [S + "📜️folder-record/🦀️.rs", S + "📜️folder-record/📖️readback/🦀️.rs", L + "🦀️.rs", L + "🧹️compaction.rs", L + "📖️archive-source.rs", *[D + name for name in ["🦀️.rs", "appends.json", "forked-log.json", "forked-log.semio", "flush.csv", "archive.csv", "schema.json"]]]
W = "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/"
WHOLE += [L + "🧪️tests/👯️archive-pair-source/🦀️.rs", W + "📇️head-schedule/🦀️.rs", W + "📇️head-schedule/🧪️tests/🧫️fixtures/schedule.json"]
BUDGETS = W + "📨️plugin-artifact-channel/💰️budgets-and-limits/🦀️.rs"
GONE = [L + "📖️archive-readback.rs"]
ROOT, SOCKET, WATCHER, HUB = S + "🦀️.rs", A + "🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs", A + "📁️actor-folder-persistence-and-watcher/🦀️.rs", A + "🔗️actor-hub-link-and-bootstrap/🦀️.rs"
HUNKS = {
    BUDGETS: [('/// ⏱️ How long one whole-document load (', '#[cfg(not(target_arch = "wasm32"))]\nimpl PluginArtifactChannel {\n    /// ⏱️ How long one command, a state read among them, may keep taking turns before the instance is discarded: [`COMMAND_RESUME_WALL_BUDGET`].\n    pub fn head_call_limit_milliseconds(&self) -> u64 {\n        u64::try_from(COMMAND_RESUME_WALL_BUDGET.as_millis()).unwrap_or(u64::MAX)\n    }\n}\n\n/// ⏱️ How long one whole-document load (')],
    ROOT: [('#[path = "📬️artifact-mailbox/🦀️.rs"]', '#[cfg(not(target_arch = "wasm32"))]\n#[path = "📜️folder-record/🦀️.rs"]\npub mod folder_record;\n\n#[path = "📬️artifact-mailbox/🦀️.rs"]')],
    SOCKET: [
        ("    /// 🗃️ Persists one exact versioned recursive-document archive and its root text mirrors.\n    pub async fn write_archive(&self, archive_bytes: &[u8]) -> Result<(), String> {", "    /// 🗃️ Persists one exact versioned recursive-document archive and its root text mirrors; answers the archive the folder now reads.\n    pub async fn write_archive(&self, archive_bytes: &[u8]) -> Result<Vec<u8>, String> {"),
        ("storage.write_archive(document_id, schema, archive_bytes).await.map_err", "storage.append_archive_history(document_id, schema, archive_bytes).await.map_err"),
        ("storage.write_archive(document_id, extension, archive_bytes, &pack_files, &mirror.dsl).await.map_err(|error| error.to_string())", "storage.write_archive(document_id, extension, archive_bytes, &pack_files, &mirror.dsl).await.map(|()| archive_bytes.to_vec()).map_err(|error| error.to_string())"),
    ],
    WATCHER: [("        let written = folder.write_archive(archive).await.is_ok();\n        if written {\n            self.last_written_hash = Some(hash.clone());\n            self.folder_held_hash = Some(hash);", "        let stored = folder.write_archive(archive).await.ok();\n        let written = stored.is_some();\n        if let Some(stored) = stored {\n            let hash = document_archive_hash(&stored);\n            self.last_written_hash = Some(hash.clone());\n            self.folder_held_hash = Some(hash);")],
    HUB: [
        ('        if let Some(folder) = self.folder.as_ref() {\n            folder.write_archive(&archive_bytes).await.map_err(|error| format!("artifact bootstrap persistence failed: {error}"))?;\n        }', '        let stored = match self.folder.as_ref() {\n            Some(folder) => Some(folder.write_archive(&archive_bytes).await.map_err(|error| format!("artifact bootstrap persistence failed: {error}"))?),\n            None => None,\n        };'),
        ("        if self.folder.is_some() {\n            self.last_written_hash = Some(document_archive_hash(&archive_bytes));\n        }", "        if let Some(stored) = stored {\n            self.last_written_hash = Some(document_archive_hash(&stored));\n        }"),
    ],
}

if "--list" in sys.argv:
    print("\n".join([*WHOLE, *GONE, *HUNKS])); sys.exit()
planned = {}
for path, hunks in HUNKS.items():
    text = (COPY / path).read_text()
    for old, new in hunks:
        if new in text:
            continue
        if text.count(old) != 1:
            sys.exit(f"anchor {text.count(old)} times in {path}: {old[:80]!r}")
        text = text.replace(old, new)
    planned[path] = text
if "--check" not in sys.argv:
    for path, text in planned.items():
        (COPY / path).write_text(text)
    for path in WHOLE:
        (COPY / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(LIVE / path, COPY / path)
    for path in GONE:
        (COPY / path).unlink(missing_ok=True)
print("applied" if "--check" not in sys.argv else "anchors hold")
