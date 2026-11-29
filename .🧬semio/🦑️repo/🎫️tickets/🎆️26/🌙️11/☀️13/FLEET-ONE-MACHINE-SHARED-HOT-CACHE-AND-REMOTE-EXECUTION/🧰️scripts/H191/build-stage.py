"""H191: writes stage.json of a stage: the base of a file is the sha256 of the version it was edited from (live for stage-1, whose base H172/s1 landed; the staged H131/stage-H92 for stage-2); a new file has none."""
import hashlib,json,os,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
LIVE="/Users/ueli/Documents/semio"
stage,title=sys.argv[1],sys.argv[2]
parents={"stage-1":[],"stage-2":["H131/stage-H92"]}[stage]
tree=os.path.join(SP,"H191",stage,"tree")
bases={}
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
for d,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),tree)
        src=next((os.path.join(SP,p,"tree",rel) for p in parents if os.path.exists(os.path.join(SP,p,"tree",rel))),None) or (os.path.join(LIVE,rel) if os.path.exists(os.path.join(LIVE,rel)) else None)
        bases[rel]=sha(src) if src else None
json.dump({"version":1,"id":stage,"lane":"H191","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(os.path.join(SP,"H191",stage,"stage.json"),"w"),ensure_ascii=False,indent=1)
print(stage,len(bases),sum(1 for v in bases.values() if v is None),"new")
