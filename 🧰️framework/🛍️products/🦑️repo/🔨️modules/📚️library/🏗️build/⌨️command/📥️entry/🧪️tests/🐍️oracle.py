# -*- coding: utf-8 -*-
import json, sys
vector = json.load(open(sys.argv[1], encoding="utf8"))
roles = {vector["roles"]["graph"]: "graph-farm-worker", vector["roles"]["slice"]: "slice-worker", vector["roles"]["walk"]: "walk-farm-child"}
print(json.dumps([roles.get(case["args"][0]) if len(case["args"]) == 1 else None for case in vector["cases"]]))
