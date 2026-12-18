"""📇️ Independent Python oracle of the machine totals at the end of the fleet status summary (standard library only): recomputes every `expected` of the cases from their records and prints the mismatches. usage: 📇️summary.py <cases.json> <fleet-status-schema.json>; prints {"mismatches": [...]}."""
import json, math, sys

cases = json.load(open(sys.argv[1]))["cases"]
schema = json.load(open(sys.argv[2]))["definitions"]
live_seconds = schema["Policy"]["const"]["summary"]["hostsSummary"]["liveSeconds"]
messages = schema["Messages"]["const"]["hosts.summary"]


def half(value):
    return math.floor(value * 10 + 0.5) / 10


mismatches = []
for case in cases:
    live = [r for r in case["records"] if math.floor(max(0, case["nowMs"] - r["atMs"]) / 1000) <= live_seconds]
    used = sum(r["cpu"]["cores"] * r["cpu"]["busyPercent"] / 100 if r["cpu"]["busyPercent"] is not None else min(r["cpu"]["cores"], (r["cpu"]["load"] or [0])[0]) for r in live)
    got = {
        "workers": case["origins"], "reporting": len(live), "silent": max(0, case["origins"] - len(live)), "usedCores": half(used),
        "totalCores": sum(r["cpu"]["cores"] for r in live), "availableMegabytes": sum(r["memory"]["availableMegabytes"] for r in live),
        "totalMegabytes": sum(r["memory"]["totalMegabytes"] for r in live), "watts": half(sum(r["power"]["watts"] or 0 for r in live)),
    }
    fields = {"reporting": got["reporting"], "workers": got["workers"], "silent": got["silent"], "used": "%.1f" % got["usedCores"], "total": got["totalCores"],
              "available": "%.1f" % half(got["availableMegabytes"] / 1024), "capacity": "%.1f" % half(got["totalMegabytes"] / 1024), "watts": "%.1f" % got["watts"]}
    for language in ("en", "de"):
        got[language] = messages[language].format(**fields)
    if got != case["expected"]:
        mismatches.append(case["name"])
print(json.dumps({"mismatches": mismatches}))
