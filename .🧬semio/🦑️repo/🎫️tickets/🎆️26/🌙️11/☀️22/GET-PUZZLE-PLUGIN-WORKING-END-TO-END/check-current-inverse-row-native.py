"""📋 Verify the authored inverse row function and its original Rust effect fixture."""

from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
anchor = {"__file__": str(reference)}
exec(compile(reference.read_text().split('if sys.argv[1:] == ["--plan"]:', 1)[0], str(reference), "exec"), anchor)
root = Path.cwd()
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️snapshot-clone"
implementation = store / "📋️inverse-row/🦀️.rs"
effect_fixture = store / "🧪️effect/🦀️.rs"
tests = store / "🧪️tests/📋️inverse-row/🦀️.rs"
oracle = store / "🧪️tests/🧫️fixtures/📋️inverse-row/🔣️.json"
watched = (implementation, effect_fixture, tests, oracle)
before = tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
names = ("semio_framework_job", "semio_framework_value", "semio_framework_value_persistent",
         "semio_framework_trace")
record = (anchor["build"] / "semio-os-store-snapshot-clone/5aa9a471f58003a2/fingerprint"
          / "lib-semio_os_store_snapshot_clone.json")
fixture_graph = dict(anchor["dependency"](record))
direct = {name: fixture_graph[name] for name in names}
graph = set().union(*(anchor["closure"](record) for record in direct.values()))
fixture_json = [record for record in graph if record.name == "lib-serde_json"]
direct["serde_json"] = fixture_json[0] if len(fixture_json) == 1 else anchor["direct"]["serde_json"]
graph.update(anchor["closure"](direct["serde_json"]))
library = anchor["library"]
rustc = anchor["rustc"]
output = anchor["output"].parent / "inverse-row-native"
output.mkdir(exist_ok=True)
harness = output / "inverse.rs"
declarations = [(implementation, "inverse_row"), (effect_fixture, "effect_fixture")]
harness.write_text("".join(
    f"#[path = {json.dumps(path.as_posix(), ensure_ascii=False)}]\nmod {module};\n"
    for path, module in declarations
), encoding="utf-8")
exe = output / ("inverse.exe" if os.name == "nt" else "inverse")
args = [
    str(harness), "-o", str(exe), "--test", "--crate-name", "inverse_row_current", "--edition=2024",
    "-C", "debuginfo=0", "-Z", "threads=1", "-Z", "no-parallel-backend", "--error-format=short",
]
if sys.platform == "linux":
    args.extend(("-C", "link-arg=-Wl,--strip-debug"))
for alias, record in direct.items():
    path = library(record)
    if path.suffix == ".rlib" and path.with_suffix(".rmeta").is_file():
        args.extend(("--extern", f"{alias}={path.with_suffix('.rmeta')}"))
    args.extend(("--extern", f"{alias}={path}"))
for directory in sorted({library(record).parent for record in graph}):
    args.extend(("-L", f"dependency={directory}"))
response = output / "inverse.args"
response.write_text("\n".join(args) + "\n")
print(f"Linking original inverse fixture with {len(direct)} direct dependencies and {len(graph)} reachable libraries", flush=True)
subprocess.run([rustc, f"@{response}"], check=True)
assert before == tuple(sha256(path.read_bytes()).hexdigest() for path in watched), "An audited source changed during compilation"
listed = subprocess.check_output([exe, "--list"], text=True)
assert "one_inverse_row_moves_once_from_paged_owner_to_vector: test" in listed, listed
assert "one_inverse_row_rejects_missing_or_duplicated_original_custody: test" in listed, listed
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
