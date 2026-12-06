"""🎯 Verify the native named worker decision through a read-only public refusal."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import uuid

binary, sha256, root = sys.argv[1:]
with Path(binary).open("rb") as stream:
    assert hashlib.file_digest(stream, "sha256").hexdigest() == sha256
worker = "placement-proof-" + uuid.uuid4().hex
args = ["--lang=en", "fleet", "run", "--on=" + worker, "leases", "status"]
probe_env = dict(os.environ, SEMIO_REPO_PROFILE="json", SEMIO_FLEET_RUN_WIRE="1")
for inherited in ("SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_SCRIPT_PROCESS_INVOCATION"):
    probe_env.pop(inherited, None)
result = subprocess.run([binary, *args], cwd=root, env=probe_env, input=b"", capture_output=True, timeout=30)
stdout = result.stdout.decode()
stderr = result.stderr.decode()
profiles = [json.loads(line) for line in stderr.splitlines() if line.startswith('{"pid":')]
phases = [row for document in profiles for row in document.get("rows", []) if row["phase"] == "tool.fleet.placement.native"]
wire = next((json.loads(line) for line in stdout.splitlines() if line.startswith('{"version":1,"operation":')), None)
print(json.dumps({"worker":worker,"exit":result.returncode,"wire":wire,"nativePhases":phases,"stdout":stdout,"stderr":stderr}))
assert result.returncode == 2 and wire is not None and wire["kind"] == "fault"
assert wire["fault"]["code"] in {"worker-observation-missing", "worker-observation-timeout", "worker-registration-missing"}
assert len(phases) == 1 and phases[0]["duration"] > 0
assert worker in wire["fault"]["en"] and worker in wire["fault"]["de"]
