"""🔎 Read-only native frontend release admission check; never starts a build."""
import hashlib
import json
import shutil
from pathlib import Path
import subprocess
import sys

ROOT = Path.cwd()
BASE = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime"
PINS = {
    "🦀️.rs": "f07898b6e1c0562861a0811a72ab1c2d12b244ffc696c60aa962fa34a3c86123",
    "🧪️tests/🦀️.rs": "e611489c270171cc744df3db9262a95a3ecf6bc08650071ba3b5458b3ce6f565",
    "🧪️tests/🔣️.json": "d1d79b96dc02122ad5b778ee202b49f9e76027e48383d49eb3cad9414dec9afd",
}

def main():
    pins = {name: hashlib.sha256((BASE / name).read_bytes()).hexdigest() == digest for name, digest in PINS.items()}
    result = subprocess.run(["repo", "capacity", "status", "--json"], check=True, capture_output=True, timeout=30)
    status = json.loads(result.stdout)
    disk, host, evaluation = status["disk"], status["host"], status["evaluation"]
    rust, = [image for image in disk["images"] if image["id"] == "rust"]
    def free(path):
        return shutil.disk_usage(path).free
    host_free = min(free(ROOT), disk["volume"]["freeBytes"])
    rust_free = min(free(ROOT / ".cache/b/r/m"), rust["freeBytes"])
    floor = disk["thresholds"]["hardBytes"] + disk["floor"]["lookaheadBytes"]
    running = ROOT / ".cache/f/ready/running.json"
    ready = json.loads(running.read_bytes()) if running.exists() else None
    ready_active = ready is not None
    active = [row for key in ("grants", "idleGrants", "waiters") for row in status[key]]
    checks = {
        "sourcePins": all(pins.values()),
        "disk": disk["level"] != "hard" and rust["level"] != "hard" and host_free >= floor and rust_free >= 8 * 1024**3,
        "memory": evaluation["headroomMegabytes"] >= 2441 and evaluation["reachableMegabytes"] >= 2441,
        "pressure": host["pressure"] == "normal" and host["swapOutMegabytesPerSecond"] == 0,
        "noCompetingManagedWork": not active and not ready_active,
    }
    print(json.dumps({"eligible": all(checks.values()), "checks": checks, "pins": pins, "hostFreeBytes": host_free, "hostFloorBytes": floor, "rustFreeBytes": rust_free, "headroomMiB": evaluation["headroomMegabytes"], "reachableMiB": evaluation["reachableMegabytes"], "readyOwner": {key: ready.get(key) for key in ("pid", "stage", "startedMs")} if ready_active else None, "managedWork": [{key: row.get(key) for key in ("pid", "label", "operation")} for row in active]}, ensure_ascii=False))
    return 0 if all(checks.values()) else 3

try:
    sys.exit(main())
except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
    print(json.dumps({"eligible": False, "error": str(error)}))
    sys.exit(2)
