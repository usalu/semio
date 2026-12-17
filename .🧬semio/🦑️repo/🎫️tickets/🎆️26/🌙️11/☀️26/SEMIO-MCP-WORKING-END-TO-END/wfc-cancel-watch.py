import hashlib
import json
import os
import subprocess
import sys
import time
import uuid
from pathlib import Path

here = Path(__file__).resolve().parent
generated = here / "🗑️generated"
marker = generated / "tested-model-wfc.json"
binary = generated / "semio-os-mcp-build44"
claim = generated / "wfc-cancel-watch.claim"
claim.mkdir()
try:
    print("Waiting for the staged WFC model", flush=True)
    while True:
        if marker.is_file():
            try:
                raw = marker.read_bytes()
                env = json.loads(raw)
                models = json.loads(env["SEMIO_MCP_COMPONENT_MODELS"])["models"]
                model = next(m for m in models if m["pluginId"] == "wfc")
                actor = model["preparedActor"]
                assert len(actor["imageSha256"]) == 64 and actor["imageBytes"] > 0
                assert Path(model["root"]).is_dir() and binary.is_file()
                break
            except (OSError, KeyError, ValueError, TypeError, StopIteration, AssertionError, json.JSONDecodeError):
                pass
        time.sleep(2)
    frozen = generated / "wfc-cancel-model-frozen.json"
    frozen.write_bytes(raw)
    folder = generated / ("wfc-cancel-isolated-" + uuid.uuid4().hex)
    folder.mkdir()
    runenv = dict(os.environ, WFC_CANCEL_FIXTURE_OPT_IN="yes", NATIVE_BINARY=str(binary), NATIVE_ENV=str(frozen), PROBE_FOLDER=str(folder))
    print("Starting one WFC cancellation probe", flush=True)
    status = subprocess.run([sys.executable, str(here / "wfc-cancel-probe.py")], cwd=here.parents[6], env=runenv).returncode
    record = {"exitCode": status, "fixtureFolder": str(folder), "modelSha256": hashlib.sha256(raw).hexdigest(), "binarySha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "preparedActor": actor}
    (generated / "wfc-cancel-watch-outcome.json").write_text(json.dumps(record) + "\n")
    print(json.dumps(record), flush=True)
    raise SystemExit(status)
finally:
    claim.rmdir()
