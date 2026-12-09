"""🐍️ Independent oracle of the host log: its path and the files that remain after a start prepared it (own file plus the newest keep-1 others by age)."""
import json, os
v = json.load(open(os.path.join(os.path.dirname(__file__), "🔣️.json"), encoding="utf8"))
paths = [row["state"] + "/f/host-log/host-" + row["tag"] + ".log" if row["state"] else row["directory"] + "/host-" + row["tag"] + ".log" for row in v["path"]]
others = ["host-%012x.log" % i for i in range(v["existing"])]
kept = others[len(others) - (v["keep"] - 1):]
print(json.dumps({"paths": paths, "kept": sorted(kept)}))
