"""usage: mkstage.py <stage-dir> <id> <title> <after,comma> <predecessor-stage-dir>... : base of each staged file = sha256 of the newest predecessor stage's file when one holds it (it is what is live after that stage lands), else of the live file; only files that exist somewhere get a base"""
import hashlib,json,os,sys
stage,sid,title,after=sys.argv[1:5];preds=sys.argv[5:];ROOT="/Users/ueli/Documents/semio";base=os.path.join(stage,"tree");bases={}
sha=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
for dp,_,fs in os.walk(base):
    for f in fs:
        rel=os.path.relpath(os.path.join(dp,f),base);src=None
        for p in preds:
            c=os.path.join(p,"tree",rel)
            if os.path.exists(c):src=c
        if src is None and os.path.exists(os.path.join(ROOT,rel)):src=os.path.join(ROOT,rel)
        if src:bases[rel]=sha(src)
json.dump({"version":1,"id":sid,"lane":"H300","title":title,"bases":dict(sorted(bases.items())),"deletes":[],"after":after.split(",")},open(os.path.join(stage,"stage.json"),"w"),indent=1,ensure_ascii=False)
print(len(bases),"bases")
