"""🐍️ Independent Python model of the reservation reconciliation: reads {cases:[{grants, bootId, alive}]} on stdin and writes one result per case."""
import json
import sys


def key_of(owner):
    return "%d:%d:%s" % (owner["pid"], owner["startMs"], owner["bootId"])


def reconcile(case):
    released, trees = [], {}
    for grant in case["grants"]:
        key = key_of(grant["owner"])
        if grant["owner"]["bootId"] != case["bootId"]:
            released.append({"id": grant["id"], "reason": "stale-boot"})
        elif key not in case["alive"]:
            released.append({"id": grant["id"], "reason": "owner-dead"})
        elif grant["ended"]:
            released.append({"id": grant["id"], "reason": "phase-ended"})
        else:
            trees.setdefault(key, []).append(grant)
    reservations = []
    for key, rows in trees.items():
        ordered = sorted(rows, key=lambda g: (-(1 if g["kind"] == "explicit" else 0), -g["sinceMs"], -g["megabytes"], g["id"]))
        winner = ordered[0]
        released.extend({"id": g["id"], "reason": "superseded"} for g in ordered[1:])
        reservations.append({"key": key, "megabytes": winner["megabytes"], "grantId": winner["id"], "kind": winner["kind"], "phase": winner["phase"]})
    reservations.sort(key=lambda r: r["key"])
    released.sort(key=lambda r: r["id"])
    return {"reservations": reservations, "totalMegabytes": sum(r["megabytes"] for r in reservations), "released": released}


data = json.load(sys.stdin)
json.dump([reconcile(case) for case in data["cases"]], sys.stdout)
