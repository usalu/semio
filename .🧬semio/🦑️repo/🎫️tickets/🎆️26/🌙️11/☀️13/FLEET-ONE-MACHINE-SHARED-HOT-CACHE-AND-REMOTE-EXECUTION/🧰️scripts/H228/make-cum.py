"""H228: builds a cumulative stage (later stages win, bases = live hashes) so one fleet gate check proves the series. usage: make-cum.py <out-stage-dir> <stage-dir>..."""
import hashlib,json,os,shutil,sys
R="/Users/ueli/Documents/semio"
out=sys.argv[1];stages=sys.argv[2:]
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
shutil.rmtree(out,ignore_errors=True);os.makedirs(out+"/tree")
bases={}
for s in stages:
    d=json.load(open(s+"/stage.json",encoding="utf8"))
    for dp,_,fs in os.walk(s+"/tree"):
        for f in fs:
            src=os.path.join(dp,f);rel=os.path.relpath(src,s+"/tree");dst=out+"/tree/"+rel
            os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy(src,dst)
            live=R+"/"+rel
            bases[rel]=sha(live) if os.path.isfile(live) else None
    for p in d.get("deletes",[]) if isinstance(d.get("deletes"),list) else []:
        bases[p]=sha(R+"/"+p)
d["bases"]=bases;d["id"]="cum";d["lane"]="H228";d["title"]="H228 cumulative proof stage of "+"+".join(os.path.basename(s) for s in stages)+" (never landed as one)"
d.pop("after",None)
json.dump(d,open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
print(len(bases),"files")
