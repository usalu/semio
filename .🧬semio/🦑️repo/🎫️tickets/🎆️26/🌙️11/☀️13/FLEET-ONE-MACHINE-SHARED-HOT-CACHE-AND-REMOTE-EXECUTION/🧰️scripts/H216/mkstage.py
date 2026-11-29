"""H216: writes stage.json and base/ of SP/H216/stage from the tree: files that exist in an earlier stage tree (SP/H206/stage-image-refusal) are based on that tree file, other existing files on the live file, files that exist in neither are new."""
import os,json,hashlib
ROOT="/Users/ueli/Documents/semio"
SP="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad"
S=SP+"/H216/stage";PRIOR=SP+"/H206/stage-image-refusal/tree"
bases={};os.makedirs(S+"/base",exist_ok=True)
for dp,dn,fn in os.walk(S+"/tree"):
    for f in fn:
        a=os.path.join(dp,f);rel=os.path.relpath(a,S+"/tree")
        prior=os.path.join(PRIOR,rel);live=os.path.join(ROOT,rel)
        src=prior if os.path.exists(prior) else live if os.path.exists(live) else None
        if src is None: continue
        data=open(src,"rb").read();h=hashlib.sha256(data).hexdigest()
        open(os.path.join(S,"base",h),"wb").write(data);bases[rel]=h
bases=dict(sorted(bases.items()))
json.dump({"version":1,"id":"stage","lane":"H216","title":"A fixed directory image born below its declared need raises itself between stages when the host has room, keeps its content and recovers from a crash; without room the typed image-small refusal stays","bases":bases,"deletes":[],"after":["stage-image-need","stage-image-refusal"]},open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases),"based files")
