import hashlib,json,os,sys
"""Completes stage.json of the H340 stage: new files get base null, the title and lane are set, and every base is compared with the live file (a drifted base is reported)."""
stage,root=sys.argv[1:3]
path=os.path.join(stage,"stage.json");data=json.load(open(path,encoding="utf8"))
tree=os.path.join(stage,"tree");files=sorted(os.path.relpath(os.path.join(d,f),tree) for d,_,fs in os.walk(tree) for f in fs)
bases=dict(data["bases"])
for f in files:
    bases.setdefault(f,None)
data["bases"]=dict(sorted(bases.items()))
data["id"]="stage-H340-crate-limits";data["lane"]="H340"
data["title"]="repo limits and the land limits gate warn at 80 percent of a touched crate's active line boundary and flag crates predicted above 2 GB with a split suggestion, in seconds"
json.dump(data,open(path,"w",encoding="utf8"),ensure_ascii=False,indent=1);open(path,"a").write("\n")
for f,b in data["bases"].items():
    live=os.path.join(root,f)
    if b is None:
        print("new" if not os.path.exists(live) else "NEW-BUT-LIVE-EXISTS",f[-60:])
    else:
        h=hashlib.sha256(open(live,"rb").read()).hexdigest()
        print("ok" if h==b else "DRIFT",f[-60:])
