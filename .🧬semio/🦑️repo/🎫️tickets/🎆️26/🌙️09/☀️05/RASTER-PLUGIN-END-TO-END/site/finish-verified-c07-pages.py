"""📦️ Stage the exact pinned Raster distribution after its official build and input checks."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time

workspace = Path.cwd()
ticket = Path(__file__).parent.parent
generated = ticket / "🗑️generated"
log, stamp, source, cache, checkout = map(Path, sys.argv[1:6])
cut, wasm = sys.argv[6:8]
if not all(re.fullmatch(r"[a-f0-9]{64}", digest) for digest in (cut, wasm)):
    raise SystemExit("Full component source and Wasm SHA-256 digests are required")

def run(*args, env=None):
    subprocess.run(["repo", *map(str, args)], check=True, env=env)

def json_file(path):
    return json.loads(path.read_text(encoding="utf-8"))

def completed_distribution(contents: str) -> str | None:
    """🚦 Wait for the registered site owner to finish after announcing its output."""
    distribution = None
    finished = None
    for line in contents.splitlines():
        if re.fullmatch(r"Bun v[0-9].+", line) or re.match(r"^Run .+ ended with exit code [1-9]", line):
            raise SystemExit("The official Raster site build failed")
        if line.startswith("Local site raster: "):
            distribution = line.removeprefix("Local site raster: ").strip()
            finished = None
        if distribution and line.startswith("[script] {") and line.endswith("}"):
            try:
                event = json.loads(line.removeprefix("[script] "))
            except json.JSONDecodeError:
                continue
            if (event.get("owner"), event.get("command"), event.get("stage")) == ("workspace-root", "dev", "complete"):
                finished = distribution
    return finished

deadline = time.monotonic() + 1800
while time.monotonic() < deadline:
    contents = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    completed = completed_distribution(contents)
    if completed is not None:
        distribution = Path(completed).resolve(strict=True)
        break
    time.sleep(5)
else:
    raise SystemExit("No completed Raster site distribution appeared during observation")
print(f"Official Raster distribution {distribution}", flush=True)

run("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", "-", f"--check={stamp}")
run("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", source, cache, cut)
module = distribution / "🔌️plugin-modules/🖨️raster"
authority = json_file(cache / "modules/🖨️raster/🧾️receipt.json")
if authority.get("wasmSha256") != wasm:
    raise SystemExit("Native Raster receipt has a different Wasm digest")
if json_file(module / "🧾️receipt.json") != authority:
    raise SystemExit("Raster distribution receipt differs from the native receipt")
if json_file(module / "🧾️transpile.json").get("optimization") != "applied":
    raise SystemExit("Raster distribution does not attest Wasm optimization")

capture_name = stamp.name.replace("raster-interface-", "raster-provenance-", 1)
capture = (generated / capture_name).read_bytes()
if json.loads(capture).get("componentSource") != cut:
    raise SystemExit("Raster frontend stamp identifies a different component source")
pending = generated / "raster-provenance.pending.json"
pending.write_bytes(capture)
pending.replace(generated / "raster-provenance.json")
env = dict(os.environ, CARGO_NET_OFFLINE="true", npm_config_offline="true", RASTER_EDIT_PHASES="1")
env.pop("RASTER_SCENARIOS", None)
run("tools", "exec", "--light", "bun", "--", ticket / "site/raster-release-inventory.ts",
    source, workspace, f"--component-module={module}", f"--distribution={distribution}",
    f"--engine-packages={cache / 'wasm-packages'}", f"--component-source={cut}", env=env)
run("capacity", "run", "--memory=3072", "--cpu=1", "--",
    "repo", "tools", "exec", "--light", "bun", "--", ticket / "site/stage-raster-pages.ts",
    distribution, checkout, env=env)
