"""🧭 Admit one browser journey after the owned listener serves the corrected worker."""
import hashlib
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
require_compact = os.environ.get("SEMIO_JOURNEY_REQUIRE_COMPACT_BRIDGE") == "1"
expected = "c8714dbd1f241489a085573db4b4b3706c2c1b006307b899d85f8ec77ba7325b"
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
                with urllib.request.urlopen(base + worker, timeout=10) as response:
                    digest = hashlib.sha256(response.read()).hexdigest()
                if require_compact:
                    with urllib.request.urlopen(base + bridge, timeout=10) as response:
                        source_bytes = response.read()
                    codec_marker = b"const actorInputWire=("
                    offset_at = source_bytes.index(codec_marker)
                    offset_end = source_bytes.index(b"\nfunction originalContextBudgetWit", offset_at)
                    codec_start = source_bytes[offset_at:offset_end]
                    if b"instanceof ArrayBuffer" not in codec_start:
                        raise RuntimeError("The served actor input codec does not preserve ArrayBuffer values")
                    print(f"Served Layout bridge SHA-256: {hashlib.sha256(source_bytes).hexdigest()}", flush=True)
            except (urllib.error.URLError, TimeoutError, RuntimeError, ValueError) as error:
                print(f"Listener verification failed: {error}", flush=True)
                sys.exit(1)
            print(f"Served worker SHA-256: {digest}", flush=True)
            if digest != expected:
                print("Worker digest mismatch; browser not started", flush=True)
                sys.exit(1)
            env = dict(os.environ, SEMIO_PROBE_URL=base + "/?plugin=layout&example=demo", SEMIO_PROBE_OUT=output, NODE_PATH=str(generated / "browser-deps/node_modules"))
            env.pop("SEMIO_LAYOUT_BRIDGE_DIAGNOSTIC", None)
            print("Worker verified; starting one managed browser journey", flush=True)
            sys.exit(subprocess.run(["repo", "tools", "exec", "bun", "--", str(ticket / "browser-react-journey.mjs")], cwd=root, env=env).returncode)
    time.sleep(3)
print("Timed out waiting for the owned listener", flush=True)
sys.exit(124)
