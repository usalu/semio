"""🪟 Build private Raster browser proof once the exact registered descriptor run is complete."""
import json
from pathlib import Path
import re
import subprocess
import sys
import time

workspace = Path.cwd()
ticket = Path(__file__).parent.parent
generated = ticket / "🗑️generated"
if len(sys.argv) != 6:
    raise SystemExit("Provide descriptor log, held source, browser cache, component source and proof label")
descriptor_log, snapshot, cache = map(Path, sys.argv[1:4])
cut, label = sys.argv[4:6]
if not re.fullmatch(r"[a-f0-9]{64}", cut) or not re.fullmatch(r"[a-z0-9-]{1,28}", label):
    raise SystemExit("Require the full component source digest and a short proof label")

def repo(*command):
    subprocess.run(["repo", *map(str, command)], check=True)

def read_event(line):
    if not line.startswith("[script] {"):
        return None
    try:
        event = json.loads(line.removeprefix("[script] "))
    except json.JSONDecodeError:
        return None
    return event.get("owner"), event.get("command"), event.get("stage")

print(f"Waiting for the managed Raster descriptor run for {cut}", flush=True)
deadline = time.monotonic() + 1800
described = False
with descriptor_log.open(encoding="utf-8", errors="replace") as log:
    while time.monotonic() < deadline:
        previous = log.tell()
        line = log.readline()
        if not line.endswith(chr(10)):
            log.seek(previous)
            time.sleep(2)
            continue
        event = read_event(line)
        if event == ("workspace-root", "components:describe", "complete") or re.fullmatch(r"components describe: [1-9][0-9]* component\(s\) described from release bytes; report .+", line.rstrip()):
            described = True
        success = (event == ("workspace-root", "dev", "complete")
                   or event == ("repository:build", "repo", "complete")
                   or re.match(r"^Run .+ ended with exit code 0:", line))
        if described and success:
            break
        if event == ("workspace-root", "dev", "failed") or re.match(r"^Run .+ ended with exit code [1-9]", line) or re.fullmatch(r"Bun v[0-9].+", line.strip()):
            raise SystemExit("The registered descriptor run failed")
    else:
        raise SystemExit("The descriptor owner has not reached completion within the observation window")

repo("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", snapshot, cache, cut, "--model-only")
stamp = generated / f"raster-interface-{label}.json"
provenance = generated / f"raster-provenance-{label}.json"
repo("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", snapshot, f"--record={stamp}", f"--provenance={provenance}")

distribution = None
with subprocess.Popen(
    ["repo", "dev", "browser-site", "raster", "release", f"--component-source={cut}"],
    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace",
) as build:
    for line in build.stdout:
        print(line, end="", flush=True)
        if line.startswith("Local site raster: "):
            distribution = Path(line.removeprefix("Local site raster: ").strip())
    if build.wait() or distribution is None:
        raise SystemExit("The registered Raster browser build did not finish")
distribution = distribution.resolve(strict=True)
repo("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", "-", f"--check={stamp}")

repo("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", snapshot, cache, cut)

module = distribution / "🔌️plugin-modules/🖨️raster"
authority = json.loads((cache / "modules/🖨️raster/🧾️receipt.json").read_text())
dist_receipt = json.loads((module / "🧾️receipt.json").read_text())
if authority != dist_receipt or json.loads((module / "🧾️transpile.json").read_text()).get("optimization") != "applied":
    raise SystemExit("The browser proof output differs from the optimized pinned component")
print(f"Verified private Raster browser distribution {distribution}", flush=True)
