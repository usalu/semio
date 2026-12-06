"""Run release-specific public checks against the same immutable planner and interface subject."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
routes = generated / "routes"
qualification, source, pid, *features = sys.argv[1:]
if any(feature not in ("--fleet-stream","--checkpoint") for feature in features):
    raise SystemExit("unknown qualification feature")
while True:
    rows = (routes / qualification).read_text(errors="replace").splitlines()
    if rows and rows[-1].startswith('{"subject":'):
        evidence = json.loads(rows[-1])
        break
    os.kill(int(pid), 0)
    time.sleep(2)
subject = evidence["subject"]
assert subject["sourceDigest"] == source
digest = subject["binaryDigest"]
binary = generated / "accepted" / (digest[:16] + "-" + subject["receiptDigest"][:16]) / "repo"
with binary.open("rb") as stream:
    assert hashlib.file_digest(stream, "sha256").hexdigest() == digest
short = Path("/Volumes/semio-input-proof/n")
reference = generated / "accepted/b46da09fb5dbdaf5-ac3788a8a3ee30f9/repo"
cargo = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/cargo"
installed_root = Path.home()/".local/share/semio/repo"
generation = json.loads((installed_root/"current.json").read_bytes())["generation"]
assert len(generation)==64 and all(char in "0123456789abcdef" for char in generation)
checks = [
    ("startup", "measure-gate-startup.py", [Path.home()/".local/bin/repo",installed_root/"g"/generation/"repo",binary]),
    ("mcp-init", "verify-mcp-init-latency.py", [binary,digest,root,"--bench"]),
    ("placement", "verify-native-named-placement.py", [binary,digest,root]),
    ("stage-default", "verify-public-stage-lock-default.py", [binary,reference,short]),
    ("stage-cargo", "verify-public-native-stage-lock.py", [binary,cargo,short]),
]
if "--fleet-stream" in features or "--checkpoint" in features:
    checks.append(("fleet-output-stream","verify-fleet-output-session.py",[binary,*(["--checkpoint"] if "--checkpoint" in features else [])]))
if "--checkpoint" in features:
    checks.append(("checkout-output-continuation","verify-stream-decoder-checkpoint.py",[binary]))
for label, script, arguments in checks:
    with (routes / f"{source[:12]}-macos-{label}.log").open("wb") as stream:
        subprocess.run([sys.executable,ticket / script,*arguments],cwd=root,stdout=stream,stderr=subprocess.STDOUT,check=True)
    print(label, "passed", flush=True)
print(json.dumps(evidence), flush=True)
