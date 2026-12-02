"""🪺 Exercise the native typed Arc driver using the real current Puzzle snapshot library."""

from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
context = {"__file__": str(reference)}
exec(compile(reference.read_text().split('print("Compiling current snapshot library', 1)[0], str(reference), "exec"), context)
source = context["schema"].parent / "✏️editor/🧰️kit/🔗️typed-arc"
input = source / "🦀️.rs"
output = context["output"]
harness = output / "typed-arc.rs"
harness.write_text(
    "pub use semio_s_artifact_puzzle_2d_snapshot::Puzzle2dSnapshot;\n"
    f"#[path = {json.dumps(input.as_posix(), ensure_ascii=False)}]\nmod typed_arc;\n",
    encoding="utf-8",
)
watched = (input, source / "🧪️tests.rs", source / "🧪️cases.json")
before = tuple(sha256(path.read_bytes()).hexdigest() if path.exists() else None for path in watched)
exe = output / ("typed-arc.exe" if os.name == "nt" else "typed-arc")
snapshot = "semio_s_artifact_puzzle_2d_snapshot"
names = ("semio_framework_trace", "semio_framework_value", "serde_json", "semio_s_artifact_puzzle_2d_records")
external = {name: context["test_direct"][name] for name in names}
flags = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
context["compile_rust"](harness, exe, "typed_arc_current", context["test_owner"],
                        {**external, snapshot: context["snapshot_library"]}, flags)
assert before == tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
listed = subprocess.check_output([exe, "--list"], text=True)
assert "typed_arc_uses_the_same_backing_and_releases_only_empty_storage: test" in listed, listed
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
