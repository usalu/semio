import json,sys
class Cancelled(Exception):pass
def run(v):
    io=v["io"];t=[0];c={"claims":0,"awaits":0,"restores":0,"sleeps":[],"waits":0,"granted":0,"slices":[]};checks=[0]
    def pick(rows,i):return rows[min(i,len(rows)-1)] if rows else None
    def check():
        checks[0]+=1
        if io.get("cancelAtCheck")==checks[0]:raise Cancelled()
    def local(r,s):return {"outcome":"local","reason":r,"stale":s}
    try:
        verdict=loop(io,v,t,c,check,pick,local)
        out={"verdict":verdict}
    except Cancelled:
        out={"cancelled":True}
    for k in ("claims","awaits","restores","sleeps","waits","granted"):out[k]=c[k]
    if "slices" in v["expect"]:out["slices"]=c["slices"]
    return out
def loop(io,v,t,c,check,pick,local):
    started=t[0];deadline=started+io["bound"];backoff=io["min"]
    if not io["writable"]:return local("writes-denied",False)
    while True:
        check()
        if t[0]>=deadline:return local("deadline",False)
        c["claims"]+=1;claim=pick(v["claims"],c["claims"]-1)
        if claim is None:return local("claim-unavailable",False)
        if claim["status"] in(401,403):return local("writes-denied",False)
        if claim["state"]=="full" or claim["status"] not in(200,409):return local("claim-unavailable",False)
        if claim["state"]=="granted":
            c["granted"]+=1;c["restores"]+=1;r=pick(v["restores"],c["restores"]-1)
            return {"outcome":"restored"} if r=="restored" else {"outcome":"granted","stale":r=="stale"}
        c["waits"]+=1
        slice_=max(0,min(io["await"],deadline-t[0]));c["slices"].append(slice_)
        c["awaits"]+=1;w=pick(v["awaits"],c["awaits"]-1)
        if w is not None:t[0]+=w["advance"]
        check()
        if w is None:return local("claim-unavailable",False)
        if w["state"]=="stored":
            c["restores"]+=1;r=pick(v["restores"],c["restores"]-1)
            return {"outcome":"restored"} if r=="restored" else local("stored-unrestorable",True)
        c["sleeps"].append(backoff);t[0]+=backoff;backoff=min(io["max"],backoff*2)
data=json.load(open(sys.argv[1],encoding="utf8"))
print(json.dumps([run(v) for v in data["vectors"]]))
