"""N3: rewrites stage.json of the stage: the sha256 of every live file the stage replaces (bases) and no deletes. usage: python3 mk-stage.py <stage>"""
import hashlib,json,os,sys
ROOT="/Users/ueli/Documents/semio";STAGE=sys.argv[1];TREE=STAGE+"/tree"
bases={}
for d,_,fs in os.walk(TREE):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),TREE)
        if os.path.exists(os.path.join(ROOT,rel)):bases[rel]=hashlib.sha256(open(os.path.join(ROOT,rel),"rb").read()).hexdigest()
meta=json.load(open(STAGE+"/stage.json",encoding="utf8"));meta["bases"]=dict(sorted(bases.items()));meta["deletes"]=[];meta["after"]=meta.get("after",[])
assert len(meta["title"])<=200,len(meta["title"])
json.dump(meta,open(STAGE+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);open(STAGE+"/stage.json","a").write("\n")
print("bases",len(bases))
