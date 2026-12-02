"""🪙 Build the current canonical sealer and its focused active-close law."""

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
assembly = ctx["build"] / "semio-os-store-snapshot-clone" / "5aa9a471f58003a2" / "fingerprint" / "lib-semio_os_store_snapshot_clone.json"
assembly_deps = dict(ctx["dependency"](assembly))
record = assembly_deps["semio_os_store_one_item_publication"].with_suffix(".json")
deps = dict(ctx["dependency"](record))
graph = set().union(*(ctx["closure"](child) for child in deps.values()))
root = Path.cwd()
package = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust"
manifest = tomllib.loads((package / "Cargo.toml").read_text())
source = (package / manifest["lib"]["path"]).resolve()
sealer = package.parent.parent / "📥️lifted/🧵️canonical-edit/🦀️.rs"
helper = sealer.parent / "♻️active-close/🦀️.rs"
watched = (sealer, helper)
hashes = tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
out = ctx["output"]
crate = "semio_os_store_one_item_publication"
library = out / f"lib{crate}-sealer_close_current.rlib"
ctx["directories"].update(ctx["library"](child).parent for child in graph)
compile_rust = ctx["compile_rust"]
features = json.loads(json.loads(record.read_text())["features"])
flags = ["--crate-type=rlib", "-C", "metadata=sealer_close_current", "-C", "extra-filename=-sealer_close_current"]
flags.extend(item for feature in features for item in ("--cfg", f'feature="{feature}"'))
print("Rebuilding the current canonical sealer and its active-close helper", flush=True)
compile_rust(source, library, crate, package, deps, flags)
ctx["snapshot_library"] = library
names = ("semio_framework_trace", "serde_json")
external = {name: ctx["test_direct"][name] for name in names}
external["semio_framework_value"] = deps["semio_framework_value"]
exe = out / ("sealer-close.exe" if os.name == "nt" else "sealer-close")
link = ["--test", "-C", "link-arg=-Wl,--strip-debug"] if sys.platform == "linux" else ["--test"]
compile_rust(ticket / "sealer-active-close.rs", exe, "sealer_close_current", package, external, link)
assert hashes == tuple(sha256(path.read_bytes()).hexdigest() for path in watched)
raise SystemExit(subprocess.run([exe, "--test-threads=1"]).returncode)
