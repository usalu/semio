import json,sys
R="/Users/ueli/Documents/semio/.cache/b/n/m/";P="/Users/ueli/Documents/semio/.cache/b/"
src,dst=sys.argv[1:3];n=0
def rel(d):
    if d.startswith(R):return d[len(R):]
    if d.startswith(P+"n-"):return "../../"+d[len(P):]
    raise SystemExit("unhandled "+d)
with open(src) as f,open(dst,"w") as o:
    for l in f:
        e=json.loads(l);c=(e.get("allocation") or {}).get("child")
        if c:c["directory"]=rel(c["directory"]);n+=1
        for a in (e.get("state") or {}).get("allocations",[]):
            if a.get("child"):a["child"]["directory"]=rel(a["child"]["directory"]);n+=1
        o.write(json.dumps(e,separators=(",",":"),ensure_ascii=False)+"\n")
print("converted",n)
