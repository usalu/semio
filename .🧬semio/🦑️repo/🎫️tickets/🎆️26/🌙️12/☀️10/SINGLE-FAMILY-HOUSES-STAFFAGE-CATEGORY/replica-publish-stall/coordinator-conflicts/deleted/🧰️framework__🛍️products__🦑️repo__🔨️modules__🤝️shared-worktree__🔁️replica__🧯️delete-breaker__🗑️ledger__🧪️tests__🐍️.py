"""🐍️ Independent oracle of the delete ledger: the batches listed since a time (newest first, ties by id) and the blobs the trash keeps in the last 24 hours."""
import json,sys
day=86400000
out=[]
for case in json.load(sys.stdin)["cases"]:
    headers=[b["header"] for b in case["batches"]]
    listed=sorted((h for h in headers if h["wallMs"]>=case["listSinceMs"]),key=lambda h:(-h["wallMs"],h["id"]))
    kept={h["id"] for h in headers if h["wallMs"]>=case["nowMs"]-day}
    trash=sorted({r["base"] for b in case["batches"] if b["header"]["id"] in kept for r in b["rows"] if r["base"] is not None})
    out.append({"listed":[h["id"] for h in listed],"trash":trash})
print(json.dumps(out))
