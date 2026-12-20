"""Independent oracle of `remoteImplementationFloorMetV1`: prints, for every world of the vectors (no floor, no implementation, same digest, other digest at every time), whether the floor is met."""
import json, sys

v = json.load(open(sys.argv[1], encoding="utf8"))
floor = v["floor"]
rows = [{"floor": None, "have": None, "met": True}, {"floor": floor, "have": None, "met": False}]
for digest in (floor["digest"], v["other"]):
    for t in v["times"]:
        have = {"digest": digest, "promotedAtMs": t}
        rows.append({"floor": floor, "have": have, "met": digest == floor["digest"] or t >= floor["promotedAtMs"]})
rows.append({"floor": None, "have": {"digest": v["other"], "promotedAtMs": 0}, "met": True})
print(json.dumps(rows, sort_keys=True))
