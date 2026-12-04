"""📂 Compare physical source hashing under a private process descriptor ceiling."""

import hashlib
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import tempfile
import time

native, bun, store, parent = map(Path, sys.argv[1:])
readonly_limit = 64

def descriptor_limit():
    _, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    resource.setrlimit(resource.RLIMIT_NOFILE, (readonly_limit, hard))

retained_digest = '''
import {pathToFileURL} from "node:url";
const {semioFileDigestV1}=await import(pathToFileURL(process.env.SEMIO_FIXTURE_STORE).href);
const {paths}=await Bun.stdin.json();
const result=await Promise.allSettled(paths.map(path=>semioFileDigestV1(path)));
console.log(JSON.stringify({ok:result.filter(row=>row.status==="fulfilled").length,
  codes:result.filter(row=>row.status==="rejected").map(row=>row.reason.code)}));
'''

payload = b"source bytes\0\n" * 256
expected = hashlib.sha256(payload).hexdigest()
with tempfile.TemporaryDirectory(prefix="hash-fd-", dir=parent) as directory:
    root = Path(directory)
    (root / "sources").mkdir()
    paths = [f"sources/source-{index}.txt" for index in range(1024)]
    for path in paths:
        (root / path).write_bytes(payload)
    request = json.dumps({"version": 1, "paths": paths})
    started = time.monotonic()
    observed = subprocess.run([native, "--inventory-source-digests-v1"], cwd=root, input=request,
                              text=True, capture_output=True, timeout=30, preexec_fn=descriptor_limit)
    native_ms = round((time.monotonic() - started) * 1000, 1)
    assert observed.returncode == 0 and not observed.stderr, observed.stderr
    assert json.loads(observed.stdout) == {"version": 1, "digests": [expected] * len(paths)}
    started = time.monotonic()
    baseline = subprocess.run([bun, "-e", retained_digest], cwd=root, input=request,
                              env={**os.environ, "SEMIO_FIXTURE_STORE": str(store)}, text=True,
                              capture_output=True, timeout=30, preexec_fn=descriptor_limit)
    retained_ms = round((time.monotonic() - started) * 1000, 1)
    assert baseline.returncode == 0 and not baseline.stderr, baseline.stderr
    old = json.loads(baseline.stdout)
    assert old["ok"] + len(old["codes"]) == len(paths)
    print(json.dumps({"descriptorLimit": readonly_limit, "paths": len(paths), "nativeComplete": len(paths),
                      "retainedComplete": old["ok"], "retainedLimitFailures": old["codes"].count("EMFILE"),
                      "nativeMs": native_ms, "retainedMs": retained_ms}))
