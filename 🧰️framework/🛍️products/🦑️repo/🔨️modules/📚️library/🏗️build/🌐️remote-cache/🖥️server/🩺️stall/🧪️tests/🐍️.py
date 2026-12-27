"""🩺️ Independent model of the self-check of the cache server: two sets of slots (all, writes) each with a limit; a set is stalled when it holds its limit and, since the later of the tick that first saw it full and the last finish of one of its members, the bound passed; then every member older than the bound is released. Reads the vectors from stdin and writes {"results": [...]} (per scenario the releases with their time).
Der unabhängige Rechner der Selbstprüfung des Cache-Servers."""
import json
import sys


def run(scenario):
    bound = scenario["stallMilliseconds"]
    held = {}
    sets = [{"limit": scenario["ceiling"], "writes": False, "full": None, "finished": 0}, {"limit": scenario["writeCeiling"], "writes": True, "full": None, "finished": 0}]
    out = []
    for event in scenario["events"]:
        now = event["at"]
        if event["op"] == "hold":
            held[event["id"]] = {"since": now, "write": bool(event.get("write"))}
        elif event["op"] == "done":
            row = held.pop(event["id"], None)
            if row is not None:
                for group in sets:
                    if row["write"] or not group["writes"]:
                        group["finished"] = now
        else:
            released = []
            for group in sets:
                members = [name for name, row in held.items() if row["write"] or not group["writes"]]
                if len(members) < group["limit"]:
                    group["full"] = None
                    continue
                if group["full"] is None:
                    group["full"] = now
                if now - max(group["full"], group["finished"]) < bound:
                    continue
                old = [name for name in members if now - held[name]["since"] >= bound]
                if not old:
                    continue
                for name in old:
                    del held[name]
                released += old
                group["full"] = None
            if released:
                out.append({"at": now, "released": released})
    return out


json.dump({"results": [run(scenario) for scenario in json.load(sys.stdin)["scenarios"]]}, sys.stdout)
