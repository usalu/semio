#!/usr/bin/env python3
"""🟢️ live-of.py <stage> [<minutes>]: waits until every file of the stage stands on live with the stage's own text and prints the time; exit 1 when it does not within the minutes (10)."""
import hashlib,json,os,sys,time
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
n=sys.argv[1];d=json.load(open(S+n+"/stage.json",encoding="utf8"));end=time.time()+60*float((sys.argv+["10"])[2])
while True:
    c=sum(h(L+p)==h(S+n+"/tree/"+p) for p in d["bases"]);ok=c==len(d["bases"]) and not any(os.path.exists(L+p) for p in d.get("deletes",[]))
    if ok or time.time()>end:print("LIVE" if ok else "NOT LIVE",n,c,"of",len(d["bases"]),time.strftime("%T"));sys.exit(not ok)
    time.sleep(3)
