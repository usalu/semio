#!/usr/bin/env python3
"""↩️ Lays the way back of light front stage A anew: live's present text of every file A changes, with A's text as base. New files of A stay (nothing loads them). Run while A is not live. Prints what it leaves out because A equals live there."""
import hashlib,json,os,shutil
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");A=S+"the-light-front-is-the-only-way-stage/";R=S+"the-light-front-is-the-only-way-ROLLBACK-stage/"
h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest();a=json.load(open(A+"stage.json",encoding="utf8"));d=json.load(open(R+"stage.json",encoding="utf8"));d["bases"]={}
for p,base in a["bases"].items():
    if base is not None and h(L+p)!=base:raise SystemExit("live is not A's base any more: "+p)
shutil.rmtree(R+"tree")
for p,base in a["bases"].items():
    if base is None:continue
    if h(A+"tree/"+p)==base:print("equal to live, left out:",p[-50:]);continue
    os.makedirs(os.path.dirname(R+"tree/"+p),exist_ok=True);shutil.copyfile(L+p,R+"tree/"+p);d["bases"][p]=h(A+"tree/"+p)
json.dump(d,open(R+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print("laid",len(d["bases"]),"files")
