"""⏳️ Await the two existing private browser owners, then run one source-bound CAD acceptance."""
import sys
sys.dont_write_bytecode = True
from watch_priority_owners import alive
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
SNAPSHOT = "sha256:63d8848e1a09d78c3b96f6b5c282d474180ef86ec9f42cb6679be262a1608a46"
OWNERS = {"obj": 56791, "archive-chain": 99334, "archive-waiter": 99392}
WAIT_SECONDS = 21600
RUN_SECONDS = 7200

def sha(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

def verified_inputs():
    receipt_path = GENERATED / "cad-obj-frozen-component-receipt.json"
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    digest = receipt.get("sha256")
    if not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest):
        raise ValueError("corrected component digest is missing")
    witness_info = receipt.get("sourceWitness", {})
    witness_name = witness_info.get("file", "")
    if not re.fullmatch(r"cad-obj-frozen-component-build(?:-[a-z0-9-]+)?-source-witness\.json", witness_name):
        raise ValueError("corrected component source witness is missing")
    witness_path = GENERATED / witness_name
    if not witness_path.is_file() or sha(witness_path) != witness_info.get("sha256"):
        raise ValueError("corrected component source witness changed")
    witness = json.loads(witness_path.read_text(encoding="utf-8"))
    tracked = receipt.get("trackedSources", {})
    if witness.get("fullSnapshot") != SNAPSHOT or witness.get("snapshot") != receipt.get("snapshot") or not SNAPSHOT.startswith(receipt.get("snapshot", "!")) or witness.get("trackedSources") != tracked or not isinstance(tracked, dict) or len(tracked) != 2 or not all(isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value) for value in tracked.values()) or not isinstance(witness.get("leaseOwner"), int) or witness["leaseOwner"] <= 0 or not re.fullmatch(r"[a-f0-9]{64}", witness.get("snapshotReceiptSha256", "")):
        raise ValueError("corrected component snapshot witness mismatch")
    component = Path(receipt["component"]).resolve(strict=True)
    if component.stat().st_size != receipt.get("size") or sha(component) != digest:
        raise ValueError("corrected component bytes changed")
    stage_log = GENERATED / "cad-obj-corrected-private-stage.log"
    paths = re.findall(r"^Prepared private CAD instance (.+)$", stage_log.read_text(encoding="utf-8"), re.MULTILINE)
    if len(paths) != 1:
        raise ValueError("successful private stage did not name exactly one instance")
    instance = Path(paths[0]).resolve(strict=True)
    if instance.name != "instance.json" or not instance.parent.name.startswith("private-") or instance.parent.parent != GENERATED.resolve():
        raise ValueError("private stage instance is outside its ticket")
    row = json.loads(instance.read_text(encoding="utf-8"))
    if row.get("version") != 1 or row.get("digest") != digest or row.get("snapshot") != receipt.get("snapshot"):
        raise ValueError("private instance does not bind the component")
    transpiled = Path(row["transpiled"]).resolve(strict=True)
    if not transpiled.is_relative_to(instance.parent):
        raise ValueError("private transpiler output escaped its instance")
    return digest, instance

def main():
    print(f"Private acceptance watcher PID {os.getpid()}; exact snapshot {SNAPSHOT}; waiting for {OWNERS}", flush=True)
    deadline = time.monotonic() + WAIT_SECONDS
    pending = dict(OWNERS)
    while pending and time.monotonic() < deadline:
        for name, pid in list(pending.items()):
            if not alive(pid):
                print(f"Prior {name} owner PID {pid} ended; its own log retains its verdict", flush=True)
                del pending[name]
        if pending:
            time.sleep(10)
    if pending:
        print(f"SKIPPED: prior browser owners did not all end within {WAIT_SECONDS} seconds: {pending}", flush=True)
        return 124
    try:
        digest, instance = verified_inputs()
    except (OSError, ValueError, KeyError, TypeError, json.JSONDecodeError) as error:
        print(f"SKIPPED: corrected component or private stage evidence unavailable or invalid: {error}", flush=True)
        return 2
    print(f"Verified corrected component {digest}; private instance {instance}; starting one private acceptance", flush=True)
    command = ["repo", "tools", "exec", "--light", "python", "--", str(TICKET / "run-cad-obj-roundtrip.py"), digest, "--journey", "acceptance", "--private-receipt", str(instance), "--label", "corrected"]
    child = subprocess.Popen(command, cwd=TICKET.parents[6])
    try:
        code = child.wait(timeout=RUN_SECONDS)
    except subprocess.TimeoutExpired:
        print(f"Private acceptance driver exceeded {RUN_SECONDS} seconds; stopping it", flush=True)
        child.terminate()
        try:
            child.wait(timeout=30)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
        return 124
    print(f"Private acceptance driver exit {code}", flush=True)
    return code

if __name__ == "__main__":
    raise SystemExit(main())
