import hashlib
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path


def run(args):
    return subprocess.run(args, capture_output=True, text=True, timeout=10)


def fingerprint(value):
    return hashlib.sha256(value.encode()).hexdigest()[:12] if value else None


scope = {
    5097: "describe-qualified-local-cache-capture.json",
    13407: "release-local-cache-capture.json",
    39941: "release-fleet-unit-capture.json",
    98017: "release-local-cache-capture.json",
    12650: "describe-qualified-local-cache-capture.json",
    59618: "describe-qualified-local-cache-capture.json",
}
tree = {}
for row in run(["ps", "-axo", "pid=,ppid=,comm="]).stdout.splitlines():
    pid, parent, command = row.split(maxsplit=2)
    tree[int(pid)] = (int(parent), Path(command).name)

status = run([shutil.which("repo"), "capacity", "status", "--json"])
status.check_returncode()
ledger = {entry["id"]: entry for entry in json.loads(status.stdout)["grants"]}
observed = []
for root in map(int, sys.argv[1:]):
    command = run(["ps", "-ww", "-p", str(root), "-o", "command="])
    if command.returncode or scope[root] not in command.stdout:
        continue
    members = {root}
    while True:
        expanded = members | {pid for pid, (parent, _) in tree.items() if parent in members}
        if expanded == members:
            break
        members = expanded
    for pid in sorted(members):
        name = tree[pid][1]
        if name != "repo" and name != "cargo" and not name.startswith("rustc"):
            continue
        environment = run(["ps", "eww", "-p", str(pid), "-o", "command="])
        if environment.returncode:
            continue
        safe = {
            field: (re.search(r"(?:^| )" + field + r"=([^ ]+)", environment.stdout) or [None, None])[1]
            for field in ("SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_DIRECTORY")
        }
        receipt = safe["SEMIO_HOST_CAPACITY_GRANT"]
        grant = ledger.get(receipt, {})
        observed.append({
            "root": root, "pid": pid,
            "operation": "growth" if " --hold-capacity-growth-v1 " in environment.stdout else name.split("-")[0],
            "parent": fingerprint(receipt), "ledgerPath": fingerprint(safe["SEMIO_HOST_CAPACITY_DIRECTORY"]),
            "liveOwner": grant.get("pid"), "reservedMb": grant.get("reservedMegabytes"),
            "cargoCacheChain": bool(re.search(r"(?:^| )SEMIO_UNIT_CACHE_INNER=", environment.stdout)),
            "offloadEnabled": bool(re.search(r"(?:^| )SEMIO_OFFLOAD=(?:distribute|finals|pin:[^ ]+)(?: |$)", environment.stdout)),
        })
print(json.dumps(observed, ensure_ascii=False))
