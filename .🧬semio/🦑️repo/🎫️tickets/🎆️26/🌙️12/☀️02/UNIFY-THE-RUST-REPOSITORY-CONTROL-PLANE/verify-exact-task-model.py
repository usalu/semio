"""Compile and run the actual task-model sources at a selected checkout using verified Cargo dependencies."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tomllib

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("checkout", type=Path)
parser.add_argument("rustc", type=Path)
args = parser.parse_args()
checkout = args.checkout.resolve()
generated = Path(__file__).resolve().parent / "🗑️generated"
debug = generated / "entry/debug"
fingerprints = debug / ".fingerprint"
manifest = next(checkout.glob("🧰️framework/*/🦑️repo/*/📚️library/🏗️build/*task-model/**/Cargo.toml"))
package = tomllib.loads(manifest.read_text())
record = max(fingerprints.glob(package["package"]["name"] + "-*/test-lib-*.json"), key=lambda f: f.stat().st_mtime_ns)
directory = generated / "exact-task-model" / checkout.name
directory.mkdir(parents=True, exist_ok=True)
binary = directory / ("tests.exe" if os.name == "nt" else "tests")
command = [args.rustc, "--edition=" + package["package"]["edition"], "--crate-name", "task_model_tests", "--test",
           manifest.parent / package["lib"]["path"], "-L", "dependency=" + str(debug / "deps"), "-o", binary]
for _, name, _, digest in json.loads(record.read_text())["deps"]:
    marker = next(m for m in fingerprints.glob("*/lib-" + name)
                  if int.from_bytes(bytes.fromhex(m.read_text()), "little") == digest)
    library = debug / "deps" / ("lib" + name + "-" + marker.parent.name.rsplit("-", 1)[1] + ".rlib")
    command.extend(["--extern", name + "=" + str(library)])
with (directory / "result.log").open("wb") as log:
    subprocess.run(command, env={**os.environ, "CARGO_MANIFEST_DIR":str(manifest.parent)}, check=True, stdout=log, stderr=log)
    result = subprocess.run([binary], cwd=manifest.parent, stdout=log, stderr=log)
print(directory, result.returncode)
raise SystemExit(result.returncode)
