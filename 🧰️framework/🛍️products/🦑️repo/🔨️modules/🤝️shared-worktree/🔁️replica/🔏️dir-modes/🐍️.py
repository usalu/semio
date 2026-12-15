#!/usr/bin/env python3
"""🐍️ Independent oracle of `dirModeFindingsV1`: reads the vector file (argument 1) and the policy constant (argument 2) and prints {count, sample} per case. Python 3.9 compatible, standard library only."""
import json,sys
vectors=json.load(open(sys.argv[1]));policy=json.load(open(sys.argv[2]))
out=[]
for case in vectors["cases"]:
    bad=sorted(row["path"] for row in case["rows"] if row["mode"]&policy["requiredOwnerBits"]!=policy["requiredOwnerBits"])
    out.append({"count":len(bad),"sample":bad[:policy["sampleMaximum"]]})
json.dump(out,sys.stdout,ensure_ascii=False)
