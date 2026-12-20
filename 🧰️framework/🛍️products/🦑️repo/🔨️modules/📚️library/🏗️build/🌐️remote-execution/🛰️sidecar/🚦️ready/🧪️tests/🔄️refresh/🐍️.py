import hashlib,json,sys
ZERO="0"*64
def digests(platform,stages,hashes):
    out=[]
    for name,paths in stages:
        text=f"{name}\n{platform}\n{ZERO}\n"+"".join(f"{p}\0{hashes.get(p,'absent')}\n" for p in paths)
        out.append((name,hashlib.sha256(text.encode()).hexdigest()))
    return out
def refresh(stages,done,done_ms,now,maximum,marker,repo,ready_ms,failure,standing=None,blocked=None):
    if not marker or not repo or ready_ms is None:return None
    if failure is not None and failure.get('code') not in ('stage-failed','stage-timeout','stage-stall-exhausted','store-full','source-transient','source-in-flux','promotion-deferred','interrupted','memory-cancelled','disk-guard','spawn-failed','loop-failed'):return None
    stale=[n for n,d in stages if done.get(n)!=d]
    if not stale:return None
    exempt=blocked.get(standing["stage"],[]) if standing and blocked and now-standing["atMs"]<=maximum else []
    for n in stale:
        if n in exempt:continue
        if now-done_ms.get(n,float('-inf'))>maximum:return None
    return stale
if sys.argv[1]=="digests":
    a=json.loads(sys.stdin.read())
    print(json.dumps(digests(a["platform"],a["stages"],a["hashes"])))
elif sys.argv[1]=="patch":
    a=json.loads(sys.stdin.read())
    def patch(row):
        if row["state"]!="backoff" or row["stage"] is None:return {"ready":row.get("ready"),"refreshing":row["state"] not in("ready","server") and row["stage"] is not None and row["state"]!="backoff" or None,"code":None}
        if row["attempts"]>=a["limit"]:return {"ready":False,"refreshing":False,"code":"refresh-exhausted"}
        return {"ready":True,"refreshing":True,"code":"refreshing"}
    print(json.dumps([patch(r) for r in a["rows"]]))
else:
    a=json.loads(sys.stdin.read())
    print(json.dumps([refresh([tuple(s) for s in r["stages"]],r["done"],r["doneMs"],r["now"],r["maximum"],r["marker"],r["repo"],r["readyMs"],r["failure"],r.get("standing"),r.get("blocked")) for r in a]))
