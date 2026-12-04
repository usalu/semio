"""🔎 Verify the real generator with pinned rustc and an independent JSON reader."""
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "cli-build-policy.json").read_bytes())
root = Path.cwd()
manifest = (root / fixture["entry"]).parent
deps = Path(sys.argv[2]).resolve(strict=True)
scratch = ticket / "🗑️generated/compile-door"
scratch.mkdir(exist_ok=True)
executable = scratch / "build-script"
command = [sys.argv[1], "--crate-name", "build_script_build", "--edition=2024",
           "-L", f"dependency={deps}", "--emit=link,dep-info", "--out-dir", str(scratch),
           "-o", str(executable), (root / fixture["entry"])]
serde_libraries = sorted(deps.glob("libserde-*.rlib"))
json_libraries = sorted(deps.glob("libserde_json-*.rlib"))
assert serde_libraries and json_libraries
for serde in serde_libraries:
    for serde_json in json_libraries:
        result = subprocess.run([*command, "--extern", f"serde={serde}",
                                 "--extern", f"serde_json={serde_json}"],
                                stderr=subprocess.PIPE, timeout=30)
        if result.returncode == 0:
            break
    else:
        continue
    break
else:
    raise SystemExit(result.stderr.decode("utf8"))
dependency = executable.with_suffix(".d").read_text()
inputs = {Path(line[:-1].replace("\\ ", " ")).resolve() for line in dependency.splitlines() if line.endswith(":")}
assert root / fixture["policy"] in inputs
process = subprocess.run([executable], check=True, stdout=subprocess.PIPE, cwd=manifest,
                         env=dict(os.environ, OUT_DIR=str(scratch), CARGO_MANIFEST_DIR=str(manifest)),
                         text=True, timeout=10)
assert "cargo:rerun-if-changed=" + fixture["rerun"] in process.stdout.splitlines()
wire = json.loads((root / fixture["policy"]).read_bytes())
generated = (scratch / fixture["generated"]).read_text()
rust_strings = lambda values: json.dumps(values, ensure_ascii=False)
for alias in wire["aliases"]:
    assert (
        f"BuildAlias {{ command: {rust_strings(alias['command'])}, operation: "
        f"{rust_strings(alias['operation'])}, required: &{rust_strings(alias['launcherRequires'])}, "
        f"insert: &{rust_strings(alias['insert'])} }},"
    ) in generated
print(f"Pinned rustc recorded the door input and emitted all {len(wire['aliases'])} aliases")
