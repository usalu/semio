#!/usr/bin/python3
"""🔎️ Record the actual overlay worker reply without substituting a comparison result."""
import json
import os
import subprocess
import sys
import time
from pathlib import Path

assert sys.argv[1:] == ["--compare-overlay-bytes-v1"]
request = sys.stdin.buffer.read()
start = time.monotonic()
result = subprocess.run([os.environ["SEMIO_STAGE_BENCH_REPO"], *sys.argv[1:]], input=request, capture_output=True)
if result.returncode == 0:
    reply = json.loads(result.stdout)["matches"]
    with open(os.environ["SEMIO_STAGE_BENCH_TRACE"], "a", encoding="utf-8") as trace:
        trace.write(json.dumps({"paths": len(reply), "stable": sum(value is not None for value in reply),
                               "milliseconds": (time.monotonic()-start)*1000}) + "\n")
if result.returncode == 0 and (mutated := os.environ.get("SEMIO_STAGE_PROOF_MUTATE")):
    path = Path(mutated)
    request_source = Path(json.loads(request)["source"])
    assert path.parent == request_source and path.name == "sample"
    original = path.stat()
    data = path.read_bytes()
    path.write_bytes(bytes([data[0] ^ 1]) + data[1:])
    os.utime(path, ns=(original.st_atime_ns, original.st_mtime_ns))
sys.stdout.buffer.write(result.stdout)
sys.stderr.buffer.write(result.stderr)
raise SystemExit(result.returncode)
