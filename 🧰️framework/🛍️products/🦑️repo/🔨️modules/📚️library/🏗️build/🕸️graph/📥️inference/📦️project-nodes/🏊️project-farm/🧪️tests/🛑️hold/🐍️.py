#!/usr/bin/env python3
"""🐍️ Independent model of the hold of the project farm (standard library only): the tree rule holds when parent plus children plus one more child pass the hard share of the rebuild grant; the funded rule holds when the children plus one more child pass the hard share of what the host booked for them. Prints one object per row."""
import json, sys

rule = json.load(open(sys.argv[1], encoding="utf-8"))["funded"]
hard, child, grant = rule["hardPercent"], rule["allowanceMegabytes"], rule["grantMegabytes"]
rows = []
for row in rule["cases"]:
    tree = (row["parentMegabytes"] + row["childrenMegabytes"] + child) * 100 > grant * hard
    funded = (row["childrenMegabytes"] + child) * 100 > row["workers"] * row["workerMegabytes"] * hard
    rows.append({"tree": tree, "funded": funded})
print(json.dumps(rows))
