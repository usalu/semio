"""🔏 Verify scoped input and selected Go plan source custody with the managed receipt."""
from pathlib import Path
import hashlib
import json
import sys

cut = Path(sys.argv[1]).resolve(strict=True)
previous = Path(sys.argv[3]).resolve(strict=True)
meta = json.loads((cut / ".snapshot.json").read_text())
assert meta["digest"] == sys.argv[2]
modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
library = modules / "📚️library"
build = library / "🏗️build"
graph = build / "🕸️graph"
projection = graph / "🔍️projection"
assembly = projection / "🧩️assembly"
producer = graph / "🏭️native-producer"
runtime = modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime"
registry = Path("📋️build-owners.json")
go = next(row for row in json.loads(registry.read_text())["owners"] if row["name"] == "@semio-tech/repo-launcher-go")
inputs = [
    graph / "🕰️generations/📖️documents/current_assembly.rs", projection / "current.rs", assembly / "🦀️.rs",
    assembly / "project_frame.rs", assembly / "task_inputs.rs", projection / "🧪️tests/scoped-task-inputs.json",
    build / "🗂️queries/🦀️.rs",
]
go_files = [
    runtime / "selected_source.rs", runtime / "fresh_direct.rs", runtime / "🦀️.rs",
    projection / "🧪️tests/direct-script-overlay.json", projection / "task_overlay.rs", assembly / "task_plan.rs",
    graph / "🚪️admission/📇️registry/🦀️.rs", build / "🧭️selection/🏃️run-many/pinned_plan.rs",
    registry, library / "🔣️taxonomy.json", Path(go["manifest"]), Path(go["root"]) / "📜️script.ts", Path(go["root"]) / "go.mod",
    *(producer / name for name in ("🦀️.rs", "assembly.rs", "targets.rs", "native.rs", "seal.rs", "🧬️schema/task-overlay.json")),
]
reconnect = {}
if "--reconnect" in sys.argv:
    terminal = modules / "🎛️dashboard/🖥️terminal"
    window_tests = terminal / "🧪️tests/🔬️unit/🖼️window-focus-and-sessions"
    reconnect = {
        terminal / "📡️sessions/🦀️.rs": "1419f4094561441ab732b0d244bbfef54dce56bc891414f21f265c2bb3f3c8de",
        window_tests / "🦀️.rs": "9a8d1ba99c68c9165898107b6efe4c770763148589021aa2280312f9439f51b0",
        window_tests / "reconnect-session-authority.json": "4e69ee4d5ee2de9231efaf74cdc9b16cb9d3b254ed2cf425cded238d43518aab",
    }
files = set([*inputs, *go_files, *reconnect])
expected = {str(file) for file in files}
rows = {}
with (cut / ".snapshot.rows").open() as stream:
    for line in stream:
        kind, name, *facts = line.rstrip("\n").split("\t", 3)
        if name in expected:
            assert kind == "f", (kind, name)
            rows[name] = facts[0]
assert rows.keys() == expected, expected - rows.keys()

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

mismatches = []
for group, subset in [("scoped-inputs", inputs), ("fresh-Go", go_files), ("dashboard-reconnect", reconnect)]:
    print(group)
    for file in subset:
        snapshot = digest(cut / file)
        matches = digest(file) == snapshot == rows[str(file)] == reconnect.get(file, snapshot)
        old = previous / file
        changes = "same as previous cut" if old.is_file() and digest(old) == snapshot else "post-previous-cut source"
        print(file.name, "live matches receipt" if matches else "DIFFERENT", snapshot, changes)
        if not matches:
            mismatches.append(str(file))
assert not mismatches, mismatches
print(len(files), "verified authored files, source cut", meta["digest"])
