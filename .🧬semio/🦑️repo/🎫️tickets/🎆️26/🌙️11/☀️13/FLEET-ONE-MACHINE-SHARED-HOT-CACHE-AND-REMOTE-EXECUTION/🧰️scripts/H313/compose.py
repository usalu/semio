"""H313: builds a proof stage that is the state after landing <first> then <second> (second's tree wins, bases from first or live). usage: compose.py <first> <second> <out>"""
import json,os,shutil,sys
a,b,out=sys.argv[1:4]
shutil.rmtree(out,ignore_errors=True);shutil.copytree(a,out)
ma=json.load(open(a+"/stage.json",encoding="utf8"));mb=json.load(open(b+"/stage.json",encoding="utf8"))
for root,_,files in os.walk(b+"/tree"):
    for f in files:
        src=os.path.join(root,f);rel=os.path.relpath(src,b+"/tree");dst=os.path.join(out,"tree",rel)
        os.makedirs(os.path.dirname(dst),exist_ok=True);shutil.copy(src,dst)
for p,h in mb["bases"].items():
    if p not in ma["bases"]:
        ma["bases"][p]=h
        blob=b+"/base/"+str(h)
        if os.path.exists(blob):
            os.makedirs(out+"/base",exist_ok=True);shutil.copy(blob,out+"/base/"+h)
ma.pop("after",None);ma["id"]=os.path.basename(out)
for d in mb.get("deletes",[]):
    if d not in ma["deletes"]:ma["deletes"].append(d)
json.dump(ma,open(out+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1)
