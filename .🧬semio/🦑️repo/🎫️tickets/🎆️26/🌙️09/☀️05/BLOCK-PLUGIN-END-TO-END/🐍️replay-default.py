"""🔁️ Applies (`apply`) or takes back (`revert`) the replaying default of the three surface traits; edits only its own lines."""
import sys
from pathlib import Path

base = Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration"
imports = ("use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_initialization_job;",
           "use semio_plugin_store_lifecycle::store_lifecycle::{bounded_document_store_initialization_job, cold_replay_document_store_owners, cold_replay_document_store_owners_source_demands};")
doc = "    /// 🔁️ A persisted document may hold history without a head, as one kept for undo does, so the default catalog replays it; an override keeps a replay authority.\n"
swaps = [
    ("{store::os_store::document_store_owners::bounded_artifact_store_owners_source_demands::<Self::Snapshot,Self::Mutation>()}",
     "{cold_replay_document_store_owners_source_demands::<Self::Snapshot,Self::Mutation>()}"),
    ("Some(store::os_store::document_store_owners::bounded_artifact_store_owners::<Self::Snapshot, Self::Mutation>(grant))",
     "Some(cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant))"),
]
direction = sys.argv[1]
assert direction in ("apply", "revert")


def swap(text, before, after, path):
    if direction == "revert":
        before, after = after, before
    assert text.count(before) == 1, (path, before)
    return text.replace(before, after)


writes = {}
for name in ["🧩️app/🦀️.rs", "🪟️surface/🦀️.rs"]:
    path = base / name
    writes[path] = swap(path.read_text(), *imports, path)
for name in ["🧩️app/🎛️artifact-app-trait/🦀️.rs", "🪟️surface/✏️artifact-editor-trait/🦀️.rs", "🪟️surface/👁️artifact-viewer-trait/🦀️.rs"]:
    path = base / name
    text = path.read_text()
    for before, after in swaps:
        text = swap(text, before, after, path)
    head = "    type Mutation: ::semio_os_kernel::StoreMutationFor<Self::Snapshot>"
    lines = text.split("\n")
    row = [index for index, line in enumerate(lines) if line.startswith(head)]
    assert len(row) == 1, (path, "type Mutation")
    lines[row[0]] = swap(lines[row[0]], " + Send + ::protocol::OpText", " + Send + Sync + ::protocol::OpText", path)
    text = "\n".join(lines)
    build = "    fn build_document_store_owners(grant: RetainedCloneGrant)"
    text = swap(text, build, doc + build, path)
    text = text.replace("paired with [`Self::build_document_store_owners`]' " + ("bounded default" if direction == "apply" else "replaying default"),
                        "paired with [`Self::build_document_store_owners`]' " + ("replaying default" if direction == "apply" else "bounded default"))
    writes[path] = text
for path, text in writes.items():
    path.write_text(text)
    print(direction, path.relative_to(base))
