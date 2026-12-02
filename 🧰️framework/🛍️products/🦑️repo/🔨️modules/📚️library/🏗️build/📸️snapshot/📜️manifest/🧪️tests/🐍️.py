import json,sys
rows=json.load(open(sys.argv[1]))["applies"]
out=[]
for r in rows:
    live=r["live"];adopted=r["adopted"];changed=[]
    def same(p,h):
        now=live.get(p)
        return now==h or (p in adopted and adopted[p]==now and now is not None)
    for p,h in r["files"].items():
        if not same(p,h):changed.append(p)
    for p,h in r["lock"].items():
        if p not in r["files"] and not same(p,h):changed.append(p)
    changed.sort(key=lambda s:s.encode())
    out.append({"publish":"keep" if changed else "current","changed":changed})
print(json.dumps(out))
