"""Independent oracle: canonical manifest text, entry digests, state digest, unique contents, collection result."""
import hashlib,json,sys
here=sys.argv[1]
v=json.load(open(here+"/🧪️tests/vectors.json",encoding="utf8"))
sha=lambda b:hashlib.sha256(b if isinstance(b,bytes) else b.encode("utf8")).hexdigest()
con={k:sha(t) for k,t in v["contents"].items()}
def manifest(e):
    files=sorted(({"path":p,"sha256":con[k],"size":len(v["contents"][k].encode("utf8")),"imports":dict(sorted(i.items()))} for p,k,i in e["files"]),key=lambda f:f["path"])
    held=sorted(({"path":p,"live":con[l],"proven":con[pr]} for p,l,pr in e["held"]),key=lambda h:h["path"])
    return json.dumps({"version":1,"root":v["root"],"entry":e["entry"],"files":files,"held":held},separators=(",",":"),ensure_ascii=False)
digests={e["entry"]:sha(manifest(e)) for e in v["entries"]}
state=sha(json.dumps([[k,digests[k]] for k in sorted(digests)],separators=(",",":")))
used=set()
for e in v["entries"]:
    used|={con[k] for _,k,_ in e["files"]}|{con[pr] for _,_,pr in e["held"]}
print(json.dumps({"digests":digests,"state":state,"distinct":len(used),"contents":con},ensure_ascii=False))
