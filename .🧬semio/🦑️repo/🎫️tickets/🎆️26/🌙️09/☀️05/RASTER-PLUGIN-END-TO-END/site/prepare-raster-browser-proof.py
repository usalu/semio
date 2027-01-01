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
arguments = sys.argv[1:]
frontend_options = [arg for arg in arguments if arg.startswith(("--frontend-root=", "--frontend-digest="))]
arguments = [arg for arg in arguments if arg not in frontend_options]
if len(arguments) not in (5, 6):
    raise SystemExit("Provide descriptor log, held source, browser cache, component source, proof label and optional completed site log")
descriptor_log, snapshot, cache = map(Path, arguments[:3])
cut, label = arguments[3:5]
front = dict(arg.split("=", 1) for arg in frontend_options)
if frontend_options and (len(frontend_options) != 2 or set(front) != {"--frontend-root", "--frontend-digest"}):
    raise SystemExit("Require the exact frontend checkout root and digest together")
frontend = Path(front.get("--frontend-root", snapshot))
frontend_digest = front.get("--frontend-digest", cut)
if not re.fullmatch(r"[a-f0-9]{64}", frontend_digest) or (front and json.loads((frontend / ".snapshot.json").read_text())["digest"] != frontend_digest):
    raise SystemExit("Exact managed Raster frontend source required")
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
idle_limit = 30 * 60
deadline = time.monotonic() + idle_limit
described = False
with descriptor_log.open(encoding="utf-8", errors="replace") as log:
    while time.monotonic() < deadline:
        previous = log.tell()
        line = log.readline()
        if not line.endswith(chr(10)):
            log.seek(previous)
            time.sleep(2)
            continue
        deadline = time.monotonic() + idle_limit
        event = read_event(line)
        if event == ("workspace-root", "components:describe", "complete") or re.fullmatch(r"components describe: [1-9][0-9]* component\(s\) described from release bytes; report .+", line.rstrip()):
            described = True
        success = (event == ("workspace-root", "dev", "complete")
                   or event == ("repository:build", "repo", "complete")
                   or re.match(r"^Run .+ ended with exit code 0:", line))
        if described and success:
            break
        if event == ("workspace-root", "dev", "failed") or re.match(r"^Run .+ ended with exit code [1-9]", line) or re.fullmatch(r"Bun v[0-9].+|Cancelled \(SIG(?:INT|TERM)\); leases released\.", line.strip()):
            raise SystemExit("The registered descriptor run failed")
    else:
        raise SystemExit("The descriptor owner has provided no output within the inactivity window")

repo("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", snapshot, cache, cut, "--model-only")
stamp = generated / f"raster-interface-{label}.json"
provenance = generated / f"raster-provenance-{label}.json"
repo("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", frontend, "--frozen", f"--record={stamp}", f"--provenance={provenance}", *([f"--component-source={cut}"] if front else []))

def completed_site(lines, echo):
    """🔍️ Admit only a completed native site owner that compiled the exact frozen frontend."""
    frontend_compiled = False
    distribution = None
    finished = None
    for line in lines:
        if echo:
            print(line, end="", flush=True)
        status = read_event(line.rstrip())
        if status == ("workspace-root", "dev", "loading"):
            frontend_compiled = False
            distribution = None
            finished = None
        if line.startswith("Frozen browser frontend compiled from "):
            frontend_compiled = line.rstrip() == f"Frozen browser frontend compiled from {frontend_digest}"
        if line.startswith("Local site raster: "):
            distribution = Path(line.removeprefix("Local site raster: ").strip())
            finished = None
        if frontend_compiled and distribution and status == ("workspace-root", "dev", "complete"):
            finished = distribution, line
    if not finished:
        raise SystemExit("The registered Raster site has no completed proof of the exact frozen frontend")
    return finished


if len(arguments) == 6:
    with Path(arguments[5]).open(encoding="utf-8", errors="replace") as retained:
        distribution, terminal = completed_site(retained, False)
    print(f"Frozen browser frontend compiled from {frontend_digest}", flush=True)
    print(f"Local site raster: {distribution}", flush=True)
    print(terminal, end="", flush=True)
else:
    with subprocess.Popen(
        ["repo", "dev", "browser-site", "raster", "release", f"--component-source={cut}", *([f"--frontend-source={frontend_digest}"] if front else [])],
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace",
    ) as build:
        distribution, _ = completed_site(build.stdout, True)
        if build.wait():
            raise SystemExit("The registered Raster browser build did not finish")
distribution = distribution.resolve(strict=True)
repo("tools", "exec", "--light", "bun", "--", ticket / "site/source-parity.ts", frontend, "--frozen", f"--check={stamp}")

repo("tools", "exec", "--light", "python", "--", ticket / "site/verify-raster-component-cut.py", snapshot, cache, cut)

module = distribution / "🔌️plugin-modules/🖨️raster"
authority = json.loads((cache / "modules/🖨️raster/🧾️receipt.json").read_text())
dist_receipt = json.loads((module / "🧾️receipt.json").read_text())
if authority != dist_receipt or json.loads((module / "🧾️transpile.json").read_text()).get("optimization") != "applied":
    raise SystemExit("The browser proof output differs from the optimized pinned component")
print(f"Verified private Raster browser distribution {distribution}", flush=True)
