"""🪙 Build the current sealer and assembly together against the retained dependency graph."""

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
root = Path.cwd()
assembly_crate = "semio_os_store_snapshot_clone"
record = ctx["build"] / assembly_crate.replace("_", "-") / "5aa9a471f58003a2" / "fingerprint" / f"lib-{assembly_crate}.json"
deps = dict(ctx["dependency"](record))
sealer_crate = "semio_os_store_one_item_publication"
sealer_record = deps[sealer_crate].with_suffix(".json")
sealer_deps = dict(ctx["dependency"](sealer_record))
graph = set().union(*(ctx["closure"](child) for child in list(deps.values()) + list(sealer_deps.values())))
ctx["directories"].update(ctx["library"](child).parent for child in graph)
out = ctx["output"]
compile_rust = ctx["compile_rust"]
sealer_owner = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust"
assembly_owner = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧬️snapshot-clone/📦️packages/🦀️rust"
def source(owner):
    return (owner / tomllib.loads((owner / "Cargo.toml").read_text())["lib"]["path"]).resolve()
def flags(record, tag):
    features = json.loads(json.loads(record.read_text())["features"])
    return ["--crate-type=rlib", "-C", f"metadata={tag}", "-C", f"extra-filename=-{tag}"] + [item for feature in features for item in ("--cfg", f'feature="{feature}"')]
watched = (sealer_owner.parent.parent / "📥️lifted/🧵️canonical-edit/🦀️.rs", sealer_owner.parent.parent / "📥️lifted/🧵️canonical-edit/♻️active-close/🦀️.rs", assembly_owner.parent.parent / "📦️assembly/🦀️.rs", assembly_owner.parent.parent / "📦️assembly/♻️terminal-sealer/🦀️.rs")
before = tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
sealer_library = out / f"lib{sealer_crate}-assembly_sealer_current.rlib"
assembly_library = out / f"lib{assembly_crate}-assembly_sealer_current.rlib"
print("Rebuilding the current canonical sealer and shared assembly together", flush=True)
compile_rust(source(sealer_owner), sealer_library, sealer_crate, sealer_owner, sealer_deps, flags(sealer_record, "assembly_sealer_current"))
ctx["snapshot_library"] = sealer_library
deps[sealer_crate] = sealer_library
compile_rust(source(assembly_owner), assembly_library, assembly_crate, assembly_owner, deps, flags(record, "assembly_sealer_current"))
ctx["snapshot_library"] = assembly_library
external = {name: deps[name] for name in ("semio_framework_trace", "semio_framework_value", "semio_framework_value_original_vector")}
external["serde_json"] = ctx["test_direct"]["serde_json"]
exe = out / ("assembly-sealer.exe" if os.name == "nt" else "assembly-sealer")
link = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
compile_rust(ticket / "assembly-work.rs", exe, "assembly_sealer_work", assembly_owner, {**external, assembly_crate: assembly_library}, link)
assert before == tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
