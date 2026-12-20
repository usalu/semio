"""Verify the governed Raster browser from its launcher's own cut and listening trace."""
from argparse import ArgumentParser
from hashlib import file_digest, sha256
from pathlib import Path
from urllib.parse import urlparse
import json
import os
import re
import subprocess
import time

parser = ArgumentParser()
parser.add_argument("run")
parser.add_argument("source", nargs="+")
parser.add_argument("--timeout-seconds", type=float, default=7200)
parser.add_argument("--retained-root", type=Path)
options = parser.parse_args()
assert re.fullmatch(r"[a-zA-Z0-9-]+", options.run)
ticket = Path(__file__).parent
run = Path(".cache/f/runs") / options.run
snapshot = re.compile(r"^\[snapshot\] source root (.*?) digest ([0-9a-f]{64})$")
ready = re.compile(r"^WGPU browser ready: (http://127\.0\.0\.1:[0-9]+/\?plugin=raster)$")
deadline = time.monotonic() + options.timeout_seconds
held = digest = endpoint = None
if options.retained_root is not None:
    held = options.retained_root.resolve(strict=True)
    metadata = json.loads((held / ".snapshot.json").read_bytes())
    digest = metadata["digest"]
    assert metadata["version"] == 1 and re.fullmatch(r"[a-f0-9]{64}", digest)
    launcher = json.loads((run / "run.json").read_bytes())
    pin = f"--source-cut={digest}"
    launched = launcher["command"].split()
    if pin not in launched:
        launched = subprocess.check_output(
            ["ps", "-ww", "-p", str(launcher["pid"]), "-o", "command="], text=True
        ).split()
    assert pin in launched
    print("Requested retained Raster cut", held, digest, flush=True)

def check_running():
    state = json.loads((run / "run.json").read_bytes())["state"]
    if state != "running":
        raise RuntimeError(f"Managed launch stopped before verification completed ({state})")

with (run / "output.log").open(errors="replace") as log:
    while time.monotonic() < deadline:
        for line in log:
            binding = snapshot.fullmatch(line.strip())
            if binding:
                bound_root, bound_digest = Path(binding[1]), binding[2]
                if options.retained_root is not None:
                    assert (bound_root.resolve(), bound_digest) == (held, digest)
                held, digest = bound_root, bound_digest
                print("Managed Raster cut", held, digest, flush=True)
            announced = ready.fullmatch(line.strip())
            if announced:
                endpoint = urlparse(announced[1]).netloc
        if held and digest and endpoint:
            break
        check_running()
        time.sleep(4)
    else:
        raise TimeoutError("Managed Raster browser did not publish and listen before the test deadline")

url = f"http://{endpoint}/?plugin=raster&renderer=wgpu&example=demo"
guest = Path(".cache/b/p/m/c") / digest / "browser/prototype/modules/🖨️raster"
sources = json.loads((guest / "🧾️sources.json").read_bytes())
receipt = json.loads((guest / "🧾️receipt.json").read_bytes())
rows = sources["rows"]
canonical = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
assert sha256(canonical).hexdigest() == sources["sourceTreeDigest"] == receipt["sourceTreeDigest"]
assert receipt["pluginId"] == "raster" and receipt["profile"] == "prototype"
rows = dict(rows)
for item in options.source:
    with (held / item).open("rb") as source:
        expected = file_digest(source, "sha256").hexdigest()
    assert rows[item] == expected, (item, rows[item], expected)
    print("Exact guest source", expected, item, flush=True)

def execute(runtime, script, args, **settings):
    check_running()
    print("Raster check starting", script, flush=True)
    env = {**os.environ, "SEMIO_HOST_CAPACITY": "off", **settings}
    result = subprocess.run(["repo", "tools", "exec", "--light", runtime, "--", str(ticket / script), *args], env=env)
    print("Raster check completed", script, result.returncode, flush=True)
    return result.returncode

attest = execute("python", "raster-wgpu-http-attest-2026-12-10.py", [digest, "--guest-digest", digest, "--url", f"http://{endpoint}"])
if attest:
    raise SystemExit(attest)
roster = execute("python", "raster-viewer-roster-oracle-2026-12-10.py", [str(guest / "🔣️.json")])
viewer = "wgpu-raster-viewer-smoke-2026-12-10.ts"
viewer_exit = execute("bun", viewer, [url], RASTER_WGPU_VIEWER_EDITED="1", RASTER_WGPU_VIEWER_TRANSFER_TRACE="0", RASTER_WGPU_GUEST_RECEIVING_TRACE="0")
if viewer_exit:
    execute("bun", viewer, [url], RASTER_WGPU_VIEWER_EDITED="1", RASTER_WGPU_VIEWER_TRANSFER_TRACE="1", RASTER_WGPU_GUEST_RECEIVING_TRACE="1")
editor = execute("bun", "raster-wgpu-transfer-launch-2026-12-10.ts", [url, str(held / "🌎️hub/🧩️compositions/🖨️raster/🧩️component/🔣️.json"), str(held / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🖼️semio-emblem.png")])
close = execute("bun", "wgpu-close-transport-probe-2026-12-10.ts", [url], RASTER_WGPU_CLOSE_TIMEOUT_MS="90000", RASTER_WGPU_CLOSE_GATE_DIAGNOSTICS="1")
print("Raster managed acceptance", json.dumps({"descriptor": roster, "viewer": viewer_exit, "editor": editor, "close": close}), flush=True)
raise SystemExit(any([roster, viewer_exit, editor, close]))
