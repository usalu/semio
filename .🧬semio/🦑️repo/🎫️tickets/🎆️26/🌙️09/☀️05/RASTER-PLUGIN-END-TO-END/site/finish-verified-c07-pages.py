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

deadline = time.monotonic() + 1800
while time.monotonic() < deadline:
    lines = log.read_text(encoding="utf-8", errors="replace")
    matches = re.findall(r"^Local site raster: (.+)$", lines, re.MULTILINE)
    if matches:
        distribution = Path(matches[-1]).resolve(strict=True)
        break
    if re.search(r"^Bun v[0-9].+$", lines, re.MULTILINE) or re.search(r"^Run .+ ended with exit code [1-9]", lines, re.MULTILINE):
        raise SystemExit("The official Raster site build terminated before producing a distribution")
    time.sleep(5)
else:
    raise SystemExit("No completed Raster site distribution appeared during observation")
print(f"Official Raster distribution {distribution}", flush=True)

run("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", "-", f"--check={stamp}")
run("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", source, cache, cut)
module = distribution / "🔌️plugin-modules/🖨️raster"
authority = json_file(cache / "modules/🖨️raster/🧾️receipt.json")
assert authority["wasmSha256"] == wasm
assert json_file(module / "🧾️receipt.json") == authority
assert json_file(module / "🧾️transpile.json")["optimization"] == "applied"

capture_name = stamp.name.replace("raster-interface-", "raster-provenance-", 1)
capture = (generated / capture_name).read_bytes()
assert json.loads(capture)["componentSource"] == cut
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
