"""🧪 Verify the public declarations command from the attested held release."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
if len(sys.argv) == 3:
    candidate = Path(sys.argv[1]).resolve(strict=True)
    identity_expected = sys.argv[2]
    source = "recovered-link"
else:
    run = Path(".cache/f/runs", sys.argv[1], "output.log")
    deadline = time.monotonic() + 900
    while time.monotonic() < deadline:
        for line in run.read_text(errors="replace").splitlines():
            if line.startswith('{"reason":"semio-repo-release-qualified",'):
                qualified = json.loads(line)
                break
        else:
            time.sleep(5)
            continue
        break
    else:
        raise SystemExit("Held release has no qualification record")

    candidate = Path(qualified["candidate"]).resolve(strict=True)
    identity_expected = qualified["sha256"]
    source = "held-receipt"
assert candidate.is_relative_to(ticket / "🗑️generated"), candidate
with candidate.open("rb") as binary:
    identity = hashlib.file_digest(binary, "sha256").hexdigest()
assert identity == identity_expected, (candidate, identity)
environment = os.environ | {"SEMIO_REPO_PROFILE": "1"}
result = subprocess.run(
    [candidate, "--language=en", "verify", "tool-declarations", "--json", "--report"],
    env=environment, capture_output=True, timeout=600, check=False,
)
try:
    report = json.loads(result.stdout)
    assert b"verify.tool-declarations.native" in result.stderr, result.stderr[-4000:]
    assert result.returncode == bool(report["findings"]), result.returncode
    assert report["scanned"] > 0 and report["allowed"] >= 0, report
except (ValueError, KeyError, AssertionError):
    print(result.stdout[-4000:].decode(errors="replace"), file=sys.stderr)
    print(result.stderr[-4000:].decode(errors="replace"), file=sys.stderr)
    raise
print(json.dumps(dict(
    candidate_source=source, executable=identity, status=result.returncode, marker="verify.tool-declarations.native",
    scanned=report["scanned"], findings=len(report["findings"]), allowed=report["allowed"],
    report_sha256=hashlib.sha256(result.stdout).hexdigest(),
)), flush=True)
