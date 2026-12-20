import sys,json
t=sys.stdin.read()
d=json.loads(t[t.index("{"):])
w=d["server"].get("workers") or []
print("started",d["server"].get("startedAt"),"workers",len(w))
for x in sorted(w,key=lambda r:r.get("origin","")):
    print(x.get("origin"),"running",x.get("running"),"draining",x.get("draining"),"seen",x.get("lastSeenSeconds"))
