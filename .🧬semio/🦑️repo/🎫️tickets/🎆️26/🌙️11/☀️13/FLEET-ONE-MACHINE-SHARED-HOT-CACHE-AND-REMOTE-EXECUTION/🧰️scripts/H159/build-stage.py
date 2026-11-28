"""H159: writes stage.json for H159 stages: base = sha256 of the content the staged file derives from (the lane stage it supersedes when there is one, else the live file now), null for new files."""
import hashlib,json,os,sys
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/"
ROOT="/Users/ueli/Documents/semio"
def sha(p): return hashlib.sha256(open(p,"rb").read()).hexdigest()
def build(stage,title,parents):
    tree=SP+"H159/"+stage+"/tree";inherited={}
    for p in parents: inherited.update(json.load(open(SP+p+"/stage.json"))["bases"])
    bases={};
    for d,_,fs in os.walk(tree):
        for f in fs:
            rel=os.path.relpath(os.path.join(d,f),tree);live=os.path.join(ROOT,rel)
            bases[rel]=inherited[rel] if rel in inherited else (sha(live) if os.path.exists(live) else None)
    json.dump({"version":1,"id":stage,"lane":"H159","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(SP+"H159/"+stage+"/stage.json","w"),ensure_ascii=False,indent=1)
    print(stage,len(bases),sum(v is None for v in bases.values()),"new")
build("stage-1","Per-file tool needs for the test offload (supersedes H146 stage-offload)",["H146/stage-offload"])
build("stage-2","Image growth test split out with declared needs (on top of H144 stage-2)",["H144/stage-2"])
build("stage-3","node-native-typescript walks the checkout instead of the git index",[])
