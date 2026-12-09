#!/usr/bin/env python3
"""🗺️ Assembles the TS oracle's real graph from the sealed generation assembly: every project without its declared inputs, plus the whole-graph edges.
Usage: run-native-plan-assemble.py <workspace> <output.json>"""
import json, sys, os
root, out = sys.argv[1:3]
generations = os.path.join(root, ".cache/b/g/m/generations")
pointer = json.load(open(os.path.join(generations, "current.json")))
manifest = json.load(open(os.path.join(generations, "m", pointer["manifest"] + ".json")))
path = os.path.join(generations, "o", manifest["assembly"]["sha256"] + ".graph")
projects, tail = {}, None
with open(path, encoding="utf8") as source:
    for line in source:
        row = json.loads(line)
        if row["kind"] == "member":
            project = row["project"]
            for target in project["targets"].values():
                target.pop("inputs", None)
            projects[row["name"]] = project
        elif row["kind"] == "end":
            tail = row
json.dump({"version": 1, "generation": pointer["generation"], "projects": projects, "dependencies": tail["dependencies"]}, open(out, "w", encoding="utf8"), ensure_ascii=False, separators=(",", ":"))
print(len(projects), "projects", len(tail["dependencies"]), "edges", "generation", pointer["generation"])
