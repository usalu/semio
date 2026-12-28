import json,sys,os,hashlib,base64,collections
G=sys.argv[1]
req=json.load(open(os.path.join(G,"read-request.json"),encoding="utf8"))["paths"]
by=collections.defaultdict(list); bad=[]
for f in sorted(os.listdir(os.path.join(G,"peers"))):
    if not f.endswith(".json"): continue
    peer=f[:-5]; d=json.load(open(os.path.join(G,"peers",f),encoding="utf8"))
    if not d.get("ok"): continue
    for r in d["result"]["rows"]:
        if "sha256" not in r: continue
        data=base64.b64decode(r["base64"]); h=hashlib.sha256(data).hexdigest()
        if h!=r["sha256"] or len(data)!=r["bytes"]: bad.append((peer,r["path"]))
        by[r["path"]].append((peer,r["sha256"],len(data),data))
out=[]
for p in req:
    c=by.get(p,[])
    hashes=sorted({x[1] for x in c})
    out.append({"path":p,"chars":len(p),"utf8":len(p.encode()),"peers":[x[0] for x in c],"hashes":hashes,"agree":len(hashes)<=1,"bytes":[x[2] for x in c][:1]})
    if c:
        os.makedirs(os.path.join(G,"blobs"),exist_ok=True)
        open(os.path.join(G,"blobs",c[0][1]),"wb").write(c[0][3])
json.dump(out,open(os.path.join(G,"found.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print("paths",len(req),"with source",sum(1 for o in out if o["peers"]),"disagree",sum(1 for o in out if o["peers"] and not o["agree"]),"hash-mismatch",len(bad))
print("over 256 chars",sum(1 for o in out if o["chars"]>256),"over 256 utf8 bytes",sum(1 for o in out if o["utf8"]>256))
