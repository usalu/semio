import json,sys,os,hashlib
G,R=sys.argv[1],sys.argv[2]
out=json.load(open(os.path.join(G,"found.json"),encoding="utf8"))
log=[]
for o in out:
    if not o["peers"]: continue
    p=os.path.join(R,o["path"]); h=o["hashes"][0]
    if os.path.lexists(p): log.append(("skip-exists",o["path"],h)); continue
    os.makedirs(os.path.dirname(p),exist_ok=True)
    try:
        with open(p,"xb") as f: f.write(open(os.path.join(G,"blobs",h),"rb").read())
    except FileExistsError: log.append(("skip-exists",o["path"],h)); continue
    ok=hashlib.sha256(open(p,"rb").read()).hexdigest()==h
    log.append(("placed" if ok else "VERIFY-FAILED",o["path"],h))
json.dump(log,open(os.path.join(G,"placed.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
import collections; print(collections.Counter(x[0] for x in log))
