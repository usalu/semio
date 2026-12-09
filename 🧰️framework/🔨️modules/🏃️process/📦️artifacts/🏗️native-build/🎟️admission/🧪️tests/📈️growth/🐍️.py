"""📈️ Independent Python oracle of the grant growth law (standard library only): holdable = floor(max(0, total - floor - interactive) * budget / 10000); a unit that needs at most its grant fits; else, when it needs at most what this host holds, it grows when the room above floor and the part of the interactive reserve that other processes do not already hold (reserve less `foreignMegabytes`, never below 0: what they hold is already out of the available memory) covers the difference and waits otherwise; else, when no machine of the fleet holds it and the physical memory beside the floor (total - floor) carries it, it is `alone` (compiled here under the memory warden); else it is beyond-host when the fleet is unknown or another machine holds it, and refused when none does. usage: 🐍️.py <vectors.json> prints a JSON list of verdicts, one per case."""
import json, sys

def holdable(h):
    return max(0, h["totalMegabytes"] - h["floorMegabytes"] - h["interactiveReserveMegabytes"]) * h["budgetBasisPoints"] // 10000

def decide(case):
    need, grant, local, fleet = case["need"], case["grant"], case["local"], case["fleet"]
    if need <= grant:
        return {"kind": "fits"}
    mine = holdable(local)
    if need <= mine:
        kept = max(0, local["interactiveReserveMegabytes"] - local.get("foreignMegabytes", 0))
        room = max(0, local["availableMegabytes"] - local["floorMegabytes"] - kept)
        extra, step = need - grant, case.get("step")
        if extra <= room:
            return {"kind": "grow", "extraMegabytes": extra, "roomMegabytes": room, "holdableMegabytes": mine}
        if step and step <= max(0, local["availableMegabytes"] - local["floorMegabytes"]):
            return {"kind": "step", "extraMegabytes": min(extra, step), "wantedMegabytes": extra, "roomMegabytes": room, "holdableMegabytes": mine}
        return {"kind": "wait", "extraMegabytes": extra, "roomMegabytes": room, "holdableMegabytes": mine}
    best = (mine, local["origin"])
    for host in fleet or []:
        if host["origin"] != local["origin"] and holdable(host) > best[0]:
            best = (holdable(host), host["origin"])
    if (best[0] < need or case.get("offered")) and need <= local["totalMegabytes"] - local["floorMegabytes"]:
        return {"kind": "alone", "holdableMegabytes": mine, "physicalMegabytes": local["totalMegabytes"] - local["floorMegabytes"], "largestMegabytes": best[0], "largestOrigin": best[1]}
    if fleet is None or best[0] >= need:
        return {"kind": "beyond-host", "holdableMegabytes": mine, "largestMegabytes": best[0], "largestOrigin": best[1]}
    return {"kind": "refused", "largestMegabytes": best[0], "largestOrigin": best[1]}

print(json.dumps([decide(case) for case in json.load(open(sys.argv[1]))["cases"]]))
