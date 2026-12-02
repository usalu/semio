"""🪙 Build the live Store assembly and exercise its Original Work admission."""

from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
ctx = {"__file__": str(reference)}
exec(compile(reference.read_text().split('print("Compiling current snapshot library', 1)[0], str(reference), "exec"), ctx)
crate = "semio_os_store_snapshot_clone"
variant = "5aa9a471f58003a2"
record = ctx["build"] / crate.replace("_", "-") / variant / "fingerprint" / f"lib-{crate}.json"
deps = dict(ctx["dependency"](record))
graph = set().union(*(ctx["closure"](child) for child in deps.values()))
root = Path.cwd()
store = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️snapshot-clone"
owner = store / "📦️packages/🦀️rust"
manifest = tomllib.loads((owner / "Cargo.toml").read_text())
source = (owner / manifest["lib"]["path"]).resolve()
out = ctx["output"]
library_out = out / f"lib{crate}-assembly_work_current.rlib"
ctx["directories"].update(ctx["library"](child).parent for child in graph)
compile_rust = ctx["compile_rust"]
assembly = store / "📦️assembly/🦀️.rs"
before = sha256(assembly.read_bytes()).hexdigest()
print("Rebuilding the authored shared Store assembly for the Original Work law", flush=True)
features = json.loads(json.loads(record.read_text())["features"])
flags = ["--crate-type=rlib", "-C", "metadata=assembly_work_current", "-C", "extra-filename=-assembly_work_current"]
flags.extend(item for feature in features for item in ("--cfg", f'feature="{feature}"'))
compile_rust(source, library_out, crate, owner, deps, flags)
ctx["snapshot_library"] = library_out
tool = out / ("assembly-work.exe" if os.name == "nt" else "assembly-work")
fixture = ("semio_framework_trace", "semio_framework_value")
external = {name: deps[name] for name in fixture}
json_records = [child for child in graph if child.name == "lib-serde_json"]
external["serde_json"] = json_records[0] if len(json_records) == 1 else ctx["test_direct"]["serde_json"]
link = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
compile_rust(ticket / "assembly-work.rs", tool, "assembly_work_current", owner, {**external, crate: library_out}, link)
assert sha256(assembly.read_bytes()).hexdigest() == before
listed = subprocess.check_output([tool, "--list"], text=True)
assert "original_assembly_requires_work_before_post_birth: test" in listed, listed
raise SystemExit(subprocess.run([tool, "--test-threads=1"]).returncode)
