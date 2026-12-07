"""🧭 Admit browser journeys after the owned listener serves the selected publication."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
from urllib.parse import quote
import urllib.error
import urllib.request

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
source = generated / os.environ.get("SEMIO_JOURNEY_SERVER_LOG", "layout-react-worker-serve.log")
output = os.environ.get("SEMIO_PROBE_OUT", "layout-react-worker-journal")
drivers = {
    "editor": "browser-react-journey.mjs",
    "editor-windows": "browser-react-journey.mjs",
    "editor-selection": "browser-react-journey.mjs",
    "editor-transfer": "browser-react-journey.mjs",
    "editor-linked": "browser-react-linked-asset.mjs",
    "editor-linked-placement": "browser-react-linked-asset.mjs",
    "viewer-page": "browser-react-viewer-page.mjs",
    "viewer-camera": "browser-react-viewer-camera.mjs",
    "viewer-fidelity": "browser-react-viewer-fidelity.mjs",
    "viewer-drawing": "browser-react-viewer-drawing.mjs",
    "clipboard": "browser-react-clipboard.mjs",
    "clipboard-window": "browser-react-clipboard.mjs",
    "clipboard-identity": "browser-react-clipboard.mjs",
    "clipboard-remount": "browser-react-clipboard.mjs",
}
driver_env = {
    "editor-windows": {"SEMIO_LAYOUT_WINDOW_COVERAGE": "1"},
    "editor-selection": {"SEMIO_LAYOUT_SELECTION_COVERAGE": "1"},
    "editor-transfer": {"SEMIO_LAYOUT_TRANSFER_COVERAGE": "1"},
    "editor-linked-placement": {"SEMIO_LAYOUT_LINKED_PLACEMENT": "1"},
    "clipboard-window": {"SEMIO_LAYOUT_CLIPBOARD_WINDOW_COVERAGE": "1"},
    "clipboard-identity": {"SEMIO_LAYOUT_CLIPBOARD_IDENTITY_COVERAGE": "1"},
    "clipboard-remount": {"SEMIO_LAYOUT_CLIPBOARD_REMOUNT_COVERAGE": "1"},
}
selected = os.environ.get("SEMIO_JOURNEY_DRIVERS", "editor").split(",")
if len(selected) != len(set(selected)) or any(key not in drivers for key in selected):
    sys.exit("Provide unique Layout journey names: " + ", ".join(drivers))
plan = [
    {
        "driver": drivers[key],
        "output": output if len(selected) == 1 else f"{output}-{key}",
        **({"env": driver_env[key]} if key in driver_env else {}),
    }
    for key in selected
]
if sys.argv[1:] == ["--plan"]:
    print(json.dumps(plan))
    sys.exit(0)
if sys.argv[1:]:
    sys.exit("Expected no arguments or --plan")
require_compact = os.environ.get("SEMIO_JOURNEY_REQUIRE_COMPACT_BRIDGE") == "1"
require_no_hmr = os.environ.get("SEMIO_JOURNEY_REQUIRE_HMR_OFF") == "1"
expected = os.environ.get("SEMIO_JOURNEY_EXPECTED_WORKER_SHA256")
if not expected or not re.fullmatch(r"[0-9a-f]{64}", expected):
    sys.exit("Provide the published worker SHA-256")
expected_bridge = os.environ.get("SEMIO_JOURNEY_EXPECTED_BRIDGE_SHA256")
module_proof = os.environ.get("SEMIO_JOURNEY_EXPECTED_MODULE_PROOF")
if not module_proof:
    sys.exit("Provide the selected Layout module proof")
expected_module = json.loads(Path(module_proof).read_text(encoding="utf-8"))
if not isinstance(expected_module, dict) or not {"🔣️.json", "🌉️bridge.js"} <= expected_module.keys() or not any(name.endswith(".wasm") for name in expected_module):
    sys.exit("Expected the Layout descriptor, actor bridge, and Wasm cores in the proof")
for name, sha256 in expected_module.items():
    if Path(name).name != name or not isinstance(sha256, str) or not re.fullmatch(r"[0-9a-f]{64}", sha256):
        sys.exit(f"Invalid Layout module proof entry {name!r}")
worker = quote("/🔌️plugin-modules/🧵️shard/🟨️shard-worker.js")
bridge = quote("/🔌️plugin-modules/📏️layout/🌉️bridge.js")
deadline = time.monotonic() + 7200
offset = 0
pending = ""
while time.monotonic() < deadline:
    if source.exists():
        with source.open(encoding="utf-8", errors="replace") as stream:
            stream.seek(offset)
            pending += stream.read()
            offset = stream.tell()
        lines = pending.split("\n")
        pending = lines.pop()
        for line in lines:
            match = re.search(r"\[dev\] serving layout for agent \S+ at (http://127\.0\.0\.1:\d+)", line)
            if not match:
                continue
            base = match.group(1)
            print(f"Owned listener: {base}", flush=True)
            try:
                with urllib.request.urlopen(base + "/", timeout=10) as response:
                    if response.status != 200:
                        raise RuntimeError(f"HTTP {response.status}")
                    if require_no_hmr and b"hmr off" not in response.read(1024 * 1024):
                        raise RuntimeError("The Layout acceptance listener has hot reload enabled")
                with urllib.request.urlopen(base + worker, timeout=10) as response:
                    digest = hashlib.sha256(response.read()).hexdigest()
                for name, sha256 in expected_module.items():
                    spec = quote(f"/🔌️plugin-modules/📏️layout/{name}")
                    with urllib.request.urlopen(base + spec, timeout=30) as response:
                        published = hashlib.file_digest(response, "sha256").hexdigest()
                    if published != sha256:
                        raise RuntimeError(f"Served Layout module {name!r} differs from the selected publication")
                    print(f"Served Layout module {name}: {published}", flush=True)
                if require_compact:
                    with urllib.request.urlopen(base + bridge, timeout=10) as response:
                        source_bytes = response.read()
                    codec_marker = b"const actorInputWire=("
                    offset_at = source_bytes.index(codec_marker)
                    offset_end = source_bytes.index(b"\nfunction originalContextBudgetWit", offset_at)
                    codec_start = source_bytes[offset_at:offset_end]
                    if b"instanceof ArrayBuffer" not in codec_start:
                        raise RuntimeError("The served actor input codec does not preserve ArrayBuffer values")
                    bridge_digest = hashlib.sha256(source_bytes).hexdigest()
                    print(f"Served Layout bridge SHA-256: {bridge_digest}", flush=True)
                    if expected_bridge is not None and bridge_digest != expected_bridge:
                        raise RuntimeError("Served Layout bridge differs from the selected publication")
            except (urllib.error.URLError, TimeoutError, RuntimeError, ValueError) as error:
                print(f"Listener verification failed: {error}", flush=True)
                sys.exit(1)
            print(f"Served worker SHA-256: {digest}", flush=True)
            if digest != expected:
                print("Worker digest mismatch; browser not started", flush=True)
                sys.exit(1)
            env = dict(os.environ, SEMIO_PROBE_URL=base + "/?plugin=layout&example=demo", NODE_PATH=str(generated / "browser-deps/node_modules"))
            env.pop("SEMIO_LAYOUT_BRIDGE_DIAGNOSTIC", None)
            for flags in driver_env.values():
                for flag in flags:
                    env.pop(flag, None)
            repo_executable = os.environ.get("SEMIO_LAYOUT_REPO", "repo")
            failure = 0
            for entry in plan:
                print(f"Publication verified, starting {entry['driver']}", flush=True)
                result = subprocess.run(
                    [repo_executable, "capacity", "run", "--memory=2048", "--cpu=1", "--",
                     repo_executable, "tools", "exec", "bun", "--", str(ticket / entry["driver"])],
                    cwd=root, env={**env, **entry.get("env", {}), "SEMIO_PROBE_OUT": entry["output"]},
                )
                status = result.returncode if result.returncode >= 0 else 128 - result.returncode
                if status in (130, 143):
                    sys.exit(status)
                if status and not failure:
                    failure = status
            sys.exit(failure)
    time.sleep(3)
print("Timed out waiting for the owned listener", flush=True)
sys.exit(124)
