"""📦 WM1: writes stage.json and base/ of the stage from the tree: a path's base is the live bytes, the fold of its chain (fold/), or the tree of ST1 for the stage-run files; a created file has base null. usage: mkstage.py <id> <after>"""
import hashlib,json,os,sys
W="/Users/ueli/semio-wave-sp/1205/WM1";S=W+"/stage";R="/Users/ueli/Documents/semio/";ST1="/Users/ueli/semio-wave-sp/1204/ST1/stage/tree/"
sha=lambda b:hashlib.sha256(b).hexdigest()
bases={};
os.makedirs(S+"/base",exist_ok=True)
for f in os.listdir(S+"/base"):os.remove(S+"/base/"+f)
for r,_,fs in os.walk(S+"/tree"):
    for f in fs:
        rel=os.path.relpath(os.path.join(r,f),S+"/tree")
        src=None
        if os.path.exists(W+"/fold/"+rel):src=W+"/fold/"+rel
        elif "🎭️stage-run" in rel:src=ST1+rel
        elif os.path.exists(R+rel):src=R+rel
        if src is None:bases[rel]=None;continue
        b=open(src,"rb").read();bases[rel]=sha(b);open(S+"/base/"+sha(b),"wb").write(b)
title="The land's rebase merges disjoint-word edits of adjacent lines as a typed refined outcome (clean, refined, conflict) reported in the land JSON; precheck and stage chain use the same merge, no git"
assert len(title)<=200,len(title)
json.dump({"version":1,"id":sys.argv[1],"lane":"WM1","title":title,"after":[x for x in sys.argv[2].split(",") if x],"bases":dict(sorted(bases.items())),"deletes":[]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"files; created:",[k.split("/")[-2] for k,v in bases.items() if v is None])
