"""Independent oracle of `staleGenerationsV1`: the resident generations that started before the promotion ended, oldest first (ties by pid)."""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))
rows = [g for g in data["generations"] if g["startedAt"] < data["promotedAtMs"]]
rows.sort(key=lambda g: (g["startedAt"], g["pid"]))
print(json.dumps([g["pid"] for g in rows]))
