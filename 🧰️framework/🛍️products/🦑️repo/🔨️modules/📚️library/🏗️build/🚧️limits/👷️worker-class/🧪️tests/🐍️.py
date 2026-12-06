import json,sys
"""🐍️ Independent recomputation of the newly-over-budget law: a predicted row that is over after the change is refused when the same row (kind and subject) was not over before or grew by more than the tolerance share. Reads the fixture from argv[1], prints the refused subjects per case as one JSON array."""
def refused(data,case):
    before={(r["kind"],r["subject"]):r["value"] for r in case["before"] if r.get("status")=="over"}
    out=[]
    for row in case["after"]:
        was=before.get((row["kind"],row["subject"]))
        if was is None or row["value"]>was*(1+data["growthBasisPoints"]/10000):
            out.append(row["subject"])
    return out
data=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([refused(data,case) for case in data["cases"]]))
