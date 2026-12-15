#!/usr/bin/env python3
"""🐍️ Independent oracle of the holders text of `memoryUnreachableNamed`: reads the vector file (argument 1) and the policy constants (argument 2, the `RefusalHolders` constant of the schema) and prints the holders string of every case. Python 3.9 compatible, standard library only."""
import json,sys
vectors=json.load(open(sys.argv[1]));limit=json.load(open(sys.argv[2]))
out=[]
for case in vectors["cases"]:
    rows=sorted(case["others"],key=lambda row:(-row["megabytes"],row["command"]))[:limit["maximum"]]
    out.append(", ".join("%s %d MB"%(row["command"][:limit["commandCharacters"]],row["megabytes"]) for row in rows))
json.dump(out,sys.stdout,ensure_ascii=False)
