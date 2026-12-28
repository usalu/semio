import json,sys,os,hashlib,base64,collections
G=sys.argv[1]; P=os.path.join(G,"round4-peers")
req=json.load(open(os.path.join(G,"round4-request.json"),encoding="utf8"))["paths"]
by=collections.defaultdict(list); bad=[]
for f in sorted(os.listdir(P)):
    if not f.endswith(".json"): continue
    peer=f[:-5]; d=json.load(open(os.path.join(P,f),encoding="utf8"))
    if not d.get("ok"): continue
    for r in d["result"]["rows"]:
        if "sha256" not in r: continue
        data=base64.b64decode(r["base64"]); h=hashlib.sha256(data).hexdigest()
        if h!=r["sha256"] or len(data)!=r["bytes"]: bad.append((peer,r["path"]))
        by[r["path"]].append((peer,r["sha256"],len(data),data))
out=[]
for p in req:
    c=by.get(p,[]); hashes=sorted({x[1] for x in c})
    out.append({"path":p,"chars":len(p),"utf8":len(p.encode()),"peers":[x[0] for x in c],"hashes":hashes,"agree":len(hashes)<=1})
    if c:
        os.makedirs(os.path.join(G,"blobs"),exist_ok=True)
        open(os.path.join(G,"blobs",c[0][1]),"wb").write(c[0][3])
json.dump(out,open(os.path.join(G,"found4.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print("paths",len(req),"with source",sum(1 for o in out if o["peers"]),"disagree",sum(1 for o in out if o["peers"] and not o["agree"]),"hash-mismatch",len(bad))
for o in out:
    if not o["peers"]: print("NOT ON PEERS:",o["path"][-120:])
