"""🕰️ Runs native BIM acceptance after the managed release installs successfully."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
from time import monotonic, sleep


def sha256(path):
    """🔎 Computes the digest of a published file or executable."""
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def verify_installation(root, frontend_before):
    """🧾 Checks the activated frontend and dispatcher against their receipts."""
    current = root / "current.json"
    dispatcher = root / "dispatch-native.json"
    current_bytes = current.read_bytes()
    dispatcher_bytes = dispatcher.read_bytes()
    frontend = json.loads(current_bytes)["generation"]
    if frontend == frontend_before:
        raise RuntimeError("The installer did not activate a new frontend generation")
    active_frontend = root / "g" / frontend
    installed = Path.home() / ".local/bin/repo"
    pair = json.loads((active_frontend / "pair.json").read_bytes())
    dispatch = json.loads(dispatcher_bytes)
    dispatcher_path = root / "g" / dispatch["generation"] / "repo-dispatch"
    if not all((
        sha256(active_frontend / "repo") == pair["frontend"],
        sha256(active_frontend / "release-source.json") == pair["release"],
        sha256(dispatcher_path) == dispatch["digest"] == sha256(installed),
        current.read_bytes() == current_bytes,
        dispatcher.read_bytes() == dispatcher_bytes,
    )):
        raise RuntimeError("The active frontend or dispatcher does not match its release receipt")
    print(f"Verified installed frontend {frontend} with dispatcher {dispatch['generation']}", flush=True)
    return installed


def latest_install_attempt(log):
    """🔁 Reads the latest owned attempt, including the native launcher's retries."""
    runs = set(re.findall(r"^Run ([0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+):", log.read_text(errors="replace"), re.M))
    for identifier in sorted(runs, reverse=True):
        receipt = Path(".cache/f/runs") / identifier / "run.json"
        if not receipt.exists():
            continue
        record = json.loads(receipt.read_bytes())
        if record.get("command") == "repo run repo-mcp:install --parallel=1 --source=live":
            return record
    raise RuntimeError(f"No exact managed installer attempt found in {log}")


def main():
    """🧪 Submits both registered BIM tests through the public native command."""
    parser = argparse.ArgumentParser()
    parser.add_argument("installer_log", type=Path)
    parser.add_argument("frontend_before")
    parser.add_argument("capture", type=Path)
    args = parser.parse_args()
    deadline = monotonic() + 2 * 60 * 60
    while monotonic() < deadline:
        record = latest_install_attempt(args.installer_log)
        if record.get("finishedAtMs") and record.get("exitCode") != 75:
            if record.get("exitCode") != 0:
                raise RuntimeError(f"Managed installer exited {record.get('exitCode')}")
            break
        sleep(5)
    else:
        raise TimeoutError("Managed installer did not finish in time")

    installed = verify_installation(Path.home() / ".local/share/semio/repo", args.frontend_before)
    manifest = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/📦️packages/🦀️rust/Cargo.toml"
    environment = dict(os.environ, SEMIO_REPO_SELF_REINSTALL="off", SEMIO_OFFLOAD="never",
                       SEMIO_UNIT_CACHE_REMOTE="off", CARGO_PROFILE_DEV_DEBUG="0", CARGO_INCREMENTAL="0")
    return subprocess.run([
        str(installed), "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--offload=never",
        f"--capture={args.capture.resolve()}", "--", "test", "--locked", "--manifest-path", manifest,
        "--test", "registered_surfaces", "--test", "ifc_round_trip",
    ], env=environment).returncode


if __name__ == "__main__":
    raise SystemExit(main())
