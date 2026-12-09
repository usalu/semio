import json,hashlib,sys,os
d=sys.argv[1];j=json.load(open(d+"/stage.json"))
for p,b in j["bases"].items():
    live=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.exists(p) else None
    t=d+"/tree/"+p
    tree=hashlib.sha256(open(t,"rb").read()).hexdigest() if os.path.exists(t) else None
    print("STALE" if live!=b else "ok   ", "edited" if tree!=b else "same  ", p.split("/",6)[-1][:70])
