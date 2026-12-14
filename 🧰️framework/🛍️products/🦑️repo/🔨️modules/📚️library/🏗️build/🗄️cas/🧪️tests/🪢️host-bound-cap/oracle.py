import json,sys
v=json.load(sys.stdin)
print(json.dumps([r["hostFree"]<max(0,r["total"]-r["allocated"]) for r in v["rows"]]))
