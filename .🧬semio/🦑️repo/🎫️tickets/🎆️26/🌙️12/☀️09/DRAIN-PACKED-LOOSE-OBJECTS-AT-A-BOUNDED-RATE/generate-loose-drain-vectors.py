"""Generates the shared vectors 🧫️fixtures/🪨️loose-drain.json of the loose-object drain (budget counts from the token bucket arithmetic of the schema). Usage: python3 generate-loose-drain-vectors.py <schema> <out>"""
import json, sys
schema = json.load(open(sys.argv[1]))
P = schema["definitions"]["LooseDrainPolicy"]["const"]
def take(budget, now, wanted):
    credit, at = budget
    credit = min(P["burst"] * P["windowMilliseconds"], credit + max(0, now - at) * P["ratePerMinute"])
    taken = min(wanted, credit // P["windowMilliseconds"])
    return taken, (credit - taken * P["windowMilliseconds"], max(at, now))
def play(id, start, plan):
    budget, steps = (0, start), []
    for now, wanted in plan:
        taken, budget = take(budget, now, wanted)
        steps.append({"now": now, "wanted": wanted, "taken": taken})
    return {"id": id, "start": start, "steps": steps}
h = "0123456789abcdef"
oid = "3b18e512dba79e4c8300dd08aeb37f8e728b8dad"
budgets = [
    play("steady-step-cadence", 0, [(15000 * k, 100000) for k in range(1, 9)]),
    play("idle-then-burst-then-paced", 0, [(600000, 100000), (600001, 100000), (615000, 100000), (630000, 100000), (645000, 100000), (660000, 100000)]),
    play("small-demand-keeps-credit", 0, [(60000, 3), (60000, 100000), (61000, 100000)]),
    play("clock-steps-back", 100000, [(160000, 1000), (100000, 1000), (175000, 1000)]),
    play("restart-starts-empty", 0, [(0, 100), (40, 100), (39, 100), (80, 100)]),
    play("one-second-cadence", 0, [(1000 * k, 100000) for k in range(1, 151)]),
    play("demand-below-rate", 0, [(15000 * k, 300) for k in range(1, 9)]),
]
fixture = {
 "objectIds": [
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:], "oid": oid},
  {"path": ".git/objects/00/" + "0" * 38, "oid": "0" * 40},
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:].upper(), "oid": None},
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:] + ".tmp-7ad572b369", "oid": None},
  {"path": ".git/objects/" + oid[:2] + "/tmp_obj_zuQDGi", "oid": None},
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:] + "aabbccddeeff00112233445566", "oid": None},
  {"path": ".git/objects/pack/pack-" + oid + ".pack", "oid": None},
  {"path": ".git/objects/info/alternates", "oid": None},
  {"path": ".git/objects/" + oid[:3] + "/" + oid[3:], "oid": None},
  {"path": "objects/" + oid[:2] + "/" + oid[2:], "oid": None},
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:] + "/x", "oid": None},
  {"path": ".git/objects/" + oid[:2] + "/" + oid[2:-1], "oid": None},
 ],
 "budgets": budgets,
 "witnesses": [],
 "verdicts": [],
}
keys = ["packPut", "idxPut", "keepPut", "packLive", "idxLive", "packComplete"]
base = {k: True for k in keys} | {"retireAuthorised": False}
fixture["witnesses"].append({"id": "kept-applied-complete", "facts": base, "witness": True})
for k in keys:
    fixture["witnesses"].append({"id": "without-" + k, "facts": base | {k: False}, "witness": False})
fixture["witnesses"].append({"id": "authorised-to-retire", "facts": base | {"retireAuthorised": True}, "witness": False})
fixture["witnesses"].append({"id": "nothing-known", "facts": {k: False for k in keys} | {"retireAuthorised": False}, "witness": False})
loose = ".git/objects/" + oid[:2] + "/" + oid[2:]
age = P["minimumAgeMilliseconds"]
v = lambda id, facts, verdict: fixture["verdicts"].append({"id": id, "facts": facts, "verdict": verdict})
v("old-witnessed-idle", {"path": loose, "witnessed": True, "ageMilliseconds": age * 10, "queued": False}, "drain")
v("exactly-minimum-age", {"path": loose, "witnessed": True, "ageMilliseconds": age, "queued": False}, "drain")
v("one-millisecond-too-young", {"path": loose, "witnessed": True, "ageMilliseconds": age - 1, "queued": False}, "young")
v("modified-in-the-future", {"path": loose, "witnessed": True, "ageMilliseconds": -5000, "queued": False}, "young")
v("unwitnessed-old", {"path": loose, "witnessed": False, "ageMilliseconds": age * 10, "queued": False}, "unwitnessed")
v("unwitnessed-young", {"path": loose, "witnessed": False, "ageMilliseconds": 0, "queued": False}, "unwitnessed")
v("queued-wins-over-witness", {"path": loose, "witnessed": True, "ageMilliseconds": age * 10, "queued": True}, "queued")
v("queued-unwitnessed", {"path": loose, "witnessed": False, "ageMilliseconds": age * 10, "queued": True}, "queued")
v("pack-file", {"path": ".git/objects/pack/pack-" + oid + ".pack", "witnessed": True, "ageMilliseconds": age * 10, "queued": False}, "not-object")
v("temporary-object", {"path": ".git/objects/" + oid[:2] + "/tmp_obj_zuQDGi", "witnessed": True, "ageMilliseconds": age * 10, "queued": True}, "not-object")
v("sha256-loose-object", {"path": ".git/objects/" + oid[:2] + "/" + oid[2:] + "aabbccddeeff00112233445566", "witnessed": True, "ageMilliseconds": age * 10, "queued": False}, "not-object")
v("worktree-file", {"path": "README.md", "witnessed": True, "ageMilliseconds": age * 10, "queued": False}, "not-object")
open(sys.argv[2], "w").write(json.dumps(fixture, indent=1) + "\n")
