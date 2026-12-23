"""Watch the issued managed Remodel React listener and run the registered journey."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import subprocess
import time
from watch_model_proof import model_pair_matches_v1, read_hub_ready_v1, admin_capability_path_v1

parser = argparse.ArgumentParser()
parser.add_argument("react_log", type=Path)
parser.add_argument("output", type=Path)
parser.add_argument("--fixed-guest", type=Path)
parser.add_argument("--guest-not-before", type=int, default=0)
parser.add_argument("--expected-contract")
parser.add_argument("--prototype-model", type=Path)
parser.add_argument("--release-model", type=Path)
parser.add_argument("--hub-ready-log", type=Path)
parser.add_argument("--expected-source-digest")
args = parser.parse_args()
model_gate = args.expected_contract is not None or args.prototype_model is not None or args.release_model is not None
hub_gate = args.hub_ready_log is not None or args.expected_source_digest is not None
if model_gate and (args.expected_contract is None or args.prototype_model is None or args.fixed_guest is None):
    parser.error("--expected-contract, --prototype-model and --fixed-guest are required together")
if hub_gate and (args.hub_ready_log is None or args.expected_source_digest is None):
    parser.error("--hub-ready-log and --expected-source-digest are required together")
ready = re.compile(r"\[dev\] serving remodel(?:-hub)? for agent [A-Za-z0-9._:-]+ at http://127\.0\.0\.1:(\d{4,5})$")
react_port = None
admin_capability = None
causal_owner = Path("✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎛️artifact-editor/🦀️.rs")
causal_sha = hashlib.sha256(causal_owner.read_bytes()).hexdigest() if args.fixed_guest else None
publication_version = None
published_fixed_guest = args.fixed_guest is None
deadline = time.monotonic() + 8 * 60 * 60


def listens(port):
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=0.5):
            return True
    except OSError:
        return False


def publication_identity(path):
    info = path.stat()
    return info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns


def read_guest_proof(directory, causal_owner, causal_sha, not_before, previous):
    source = directory / "🧾️sources.json"
    receipt = directory / "🧾️receipt.json"
    try:
        version = publication_identity(source), publication_identity(receipt)
        if previous[0] == version:
            return previous
        proof = json.loads(source.read_text(encoding="utf-8"))
        component = json.loads(receipt.read_text(encoding="utf-8"))
        if version != (publication_identity(source), publication_identity(receipt)):
            return None, False
        current = (
            min(version[0][-1], version[1][-1]) >= not_before * 10**9
            and proof["sourceTreeDigest"] == component["sourceTreeDigest"]
            and [causal_owner.as_posix(), causal_sha] in proof["rows"]
        )
        return version, current
    except (OSError, ValueError, KeyError, TypeError):
        return None, False


with args.react_log.open(encoding="utf-8", errors="replace") as log:
    pending = ""
    while time.monotonic() < deadline:
        lines = (pending + log.read()).split("\n")
        pending = lines.pop()
        for line in lines:
            match = ready.fullmatch(line)
            if match:
                react_port = int(match.group(1))
        if args.fixed_guest:
            publication_version, published_fixed_guest = read_guest_proof(
                args.fixed_guest, causal_owner, causal_sha, args.guest_not_before,
                (publication_version, published_fixed_guest),
            )
        if published_fixed_guest and react_port and listens(react_port) and listens(8787):
            model_ready = not model_gate or model_pair_matches_v1(args.prototype_model, args.fixed_guest, args.expected_contract, args.release_model)
            hub_ready = read_hub_ready_v1(args.hub_ready_log, args.expected_source_digest) if hub_gate else None
            if model_ready and (not hub_gate or hub_ready is not None):
                if args.fixed_guest:
                    publication_version, published_fixed_guest = read_guest_proof(
                        args.fixed_guest, causal_owner, causal_sha, args.guest_not_before, (None, False),
                    )
                current_hub = read_hub_ready_v1(args.hub_ready_log, args.expected_source_digest) if hub_gate else None
                admin_capability = admin_capability_path_v1(current_hub) if current_hub is not None else None
                if published_fixed_guest and (not model_gate or model_pair_matches_v1(args.prototype_model, args.fixed_guest, args.expected_contract, args.release_model)) and (not hub_gate or (current_hub == hub_ready and admin_capability is not None)):
                    break
        time.sleep(5)
    else:
        raise SystemExit("Managed Remodel and Hub listener deadline elapsed")

origin = f"http://127.0.0.1:{react_port}"
print(f"Verified the issued Remodel listener at {origin} and the local Hub at port 8787.", flush=True)
environment = dict(os.environ, SEMIO_MACHINE_STATE_DIRECTORY="/Volumes/SemioBuild/state", SEMIO_LANGUAGE="en")
command = [
    "repo", "run", "@semio-tech/remodel-js:browser-acceptance", "--",
    "--hub", "http://127.0.0.1:8787", "--serve", origin,
    "--locale", "en", "--kinds", "3d.remodeling", "--journey", "edit",
    "--out", str(args.output.resolve()),
]
if hub_gate:
    if admin_capability_path_v1(current_hub) != admin_capability or read_hub_ready_v1(args.hub_ready_log, args.expected_source_digest) != current_hub:
        raise SystemExit("Matched Hub capability or ready receipt changed before launch")
    command.extend(["--admin-capability", str(admin_capability)])
raise SystemExit(subprocess.run(command, env=environment, check=False).returncode)
