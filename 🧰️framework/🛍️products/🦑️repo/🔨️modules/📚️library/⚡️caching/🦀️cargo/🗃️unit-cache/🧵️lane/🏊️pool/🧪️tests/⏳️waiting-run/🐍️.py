"""Independent oracle of the lanes a waiting run holds. Usage: python -I oracle.py <vectors.json>"""
import json, sys


def plan(case):
    run = case["run"]
    chosen = []
    for lane in case["lanes"]:
        if lane["claimed"] or lane.get("product") or lane.get("owner") != run["owner"]:
            continue
        if (lane.get("origin") or "") != (run.get("origin") or ""):
            continue
        if run.get("workspace") is not None and lane.get("workspace") is not None and lane["workspace"] != run["workspace"]:
            continue
        if run.get("crateKey") is None:
            if not lane.get("held"):
                continue
        elif lane["crateKey"] != run["crateKey"]:
            continue
        chosen.append(lane)
    return [lane["id"] for lane in sorted(chosen, key=lambda lane: (lane["lastUsedMs"], lane["id"]))]


if __name__ == "__main__":
    print(json.dumps([plan(case) for case in json.load(open(sys.argv[1], encoding="utf-8"))]))
