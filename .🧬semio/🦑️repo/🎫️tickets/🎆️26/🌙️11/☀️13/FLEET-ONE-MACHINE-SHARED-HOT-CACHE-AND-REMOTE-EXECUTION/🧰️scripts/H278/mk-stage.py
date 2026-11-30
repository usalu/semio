"""H278 (copy of H273/mk-stage.py with lane and after): writes stage.json and base/<sha256> for a staged tree (live files that exist become bases, new files have none). usage: python3 mk-stage.py <stage-dir> <id> <title> [after-json]"""
import hashlib,json,os,shutil,sys
ROOT="/Users/ueli/Documents/semio";stage,sid,title=sys.argv[1:4]
assert len(title)<=200
tree=os.path.join(stage,"tree");bases={}
shutil.rmtree(os.path.join(stage,"base"),ignore_errors=True)
for dp,_,fs in os.walk(tree):
    for f in fs:
        rel=os.path.relpath(os.path.join(dp,f),tree);live=os.path.join(ROOT,rel)
        assert len(rel)<=256,rel
        if os.path.isfile(live):
            data=open(live,"rb").read();h=hashlib.sha256(data).hexdigest();bases[rel]=h
            os.makedirs(os.path.join(stage,"base"),exist_ok=True);open(os.path.join(stage,"base",h),"wb").write(data)
json.dump({"version":1,"id":sid,"lane":"H278","title":title,"bases":dict(sorted(bases.items())),"deletes":[],**({"after":json.loads(sys.argv[4])} if len(sys.argv)>4 else {})},open(os.path.join(stage,"stage.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print(sid,len(bases),"bases")
