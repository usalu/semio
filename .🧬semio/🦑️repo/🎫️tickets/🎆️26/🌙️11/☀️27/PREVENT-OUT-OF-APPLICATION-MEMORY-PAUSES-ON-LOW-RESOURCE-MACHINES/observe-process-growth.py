"""📈 Record short-lived native capacity bookings for one owned Process Hub."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import time


def grants(directory):
    """📒 Read complete grant records from the existing local ledger."""
    for path in directory.glob("*.json"):
        try:
            row = json.loads(path.read_bytes())
        except (OSError, ValueError):
            continue
        if isinstance(row, dict):
            yield row


def alive(pid):
    """🧷 Check whether the monitored capacity owner still exists."""
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def main():
    """🕰️ Sample booking changes and owner growth lines on the same clock."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--grant-owner", type=int, required=True)
    parser.add_argument("--hub-owner", type=int, required=True)
    parser.add_argument("--ledger", type=Path, required=True)
    parser.add_argument("--hub-log", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    pattern = re.compile(r"^\[(?:capacity|admission)\].*(?:growth request|admitted cargo-growth|the memory grant grew|asking the host to grow)")
    seen = set()
    parent = None
    with args.hub_log.open(encoding="utf-8", errors="replace") as log, args.output.open("x", encoding="utf-8", buffering=1) as output:
        log.seek(0, os.SEEK_END)
        while alive(args.grant_owner):
            rows = list(grants(args.ledger))
            for row in rows:
                if row.get("pid") == args.grant_owner and row.get("operation") == "command":
                    parent = row.get("id")
            for row in rows:
                grant, label = row.get("id"), row.get("label") or ""
                if not isinstance(grant, str) or parent is None:
                    continue
                if grant != parent and row.get("pid") != args.hub_owner and label != "unit-growth:" + parent:
                    continue
                recorded = {key: row.get(key) for key in ("pid", "operation", "jobs", "reservedMegabytes", "observedMegabytes", "admittedAtMs")}
                recorded["link"] = "parent" if grant == parent else "growth"
                recorded["idSha256"] = hashlib.sha256(grant.encode()).hexdigest()
                identity = (grant, recorded["reservedMegabytes"], recorded["jobs"])
                if identity not in seen:
                    seen.add(identity)
                    print(json.dumps({"observedAtMs": int(time.time() * 1000), **recorded}), file=output)
            for _ in range(512):
                position = log.tell()
                line = log.readline()
                if not line.endswith("\n"):
                    log.seek(position)
                    break
                if pattern.search(line):
                    print(json.dumps({"observedAtMs": int(time.time() * 1000), "message": line.strip()[:420]}), file=output)
            time.sleep(0.25)


if __name__ == "__main__":
    main()
