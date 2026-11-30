"""H328: builds a stage from edited copies: mkstage.py <stage-dir> <work-dir> <id> <title>; every file under <work-dir> (live-relative path) becomes tree/<path> with the base hash of the live file (copied to base/<hash>)."""
import hashlib,json,os,shutil,sys
stage,work,sid,title=sys.argv[1:5];R="/Users/ueli/Documents/semio";bases={}
shutil.rmtree(stage,ignore_errors=True);os.makedirs(stage+"/base")
for dp,_,fs in os.walk(work):
    for f in fs:
        rel=os.path.relpath(os.path.join(dp,f),work);t=os.path.join(stage,"tree",rel);os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copyfile(os.path.join(dp,f),t)
        live=os.path.join(R,rel)
        if os.path.isfile(live):
            b=open(live,"rb").read();h=hashlib.sha256(b).hexdigest();bases[rel]=h;open(stage+"/base/"+h,"wb").write(b)
        else:bases[rel]=None
json.dump({"version":1,"id":sid,"lane":"H328","title":title,"bases":dict(sorted(bases.items())),"deletes":[]},open(stage+"/stage.json","w"),indent=1,ensure_ascii=False)
print(len(bases),"files")
