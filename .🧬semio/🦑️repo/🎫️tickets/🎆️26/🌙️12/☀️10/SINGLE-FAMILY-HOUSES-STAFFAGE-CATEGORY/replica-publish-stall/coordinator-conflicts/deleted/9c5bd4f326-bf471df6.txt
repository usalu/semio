#!/usr/bin/env python3
"""🐍️ Independent oracle of the mass-deletion guard. It shares no code with `../🟦️.ts`: it expands every count into explicit paths and decides with sets and string operations.
usage: 🐍️.py <fixtures.json>    prints `judge:<id>:<held>:<reasons>:<roots>`, `exempt:<path>:<bool>:<root>`, `below:<path>|<prefix>:<bool>` and `<valid|invalid>:<id>:<bool>`
Python 3.9 compatible."""
import json,sys
MAX_PATHS,MAX_BP,MIN_PATHS,ROOT_MIN,EXEMPT=2000,500,50,20,(".git/",)

def expand(counts):
    return [r+"/"+str(i) for r,n in sorted(counts.items()) for i in range(n)]

def judge(v):
    fresh=expand(v["fresh"])
    window=len(expand(v["window"]))
    total=len(fresh)+window
    if not fresh or total<min(MIN_PATHS,ROOT_MIN): return False,[],[]
    live=len(expand(v["live"]))
    tracked=live+len(expand(v["windowPublished"]))
    reasons=[]
    if total>MAX_PATHS: reasons.append("count")
    if total>=MIN_PATHS and total*10000>MAX_BP*tracked: reasons.append("share")
    roots=[]
    for root in sorted(set(p.split("/")[0] for p in fresh)):
        gone=len([p for p in fresh if p.startswith(root+"/")])
        remaining=v["live"].get(root,0)-gone-v["held"].get(root,0)
        if remaining<=0 and gone+v["window"].get(root,0)>=ROOT_MIN: roots.append(root)
    if roots: reasons.append("root")
    return bool(reasons),reasons,roots

def side_ok(s):
    if not isinstance(s,dict) or sorted(s)!=["paths","reasons","roots","sinceMs"]: return False
    if not (s["sinceMs"] is None or (type(s["sinceMs"]) is int and s["sinceMs"]>=0)): return False
    for key,accept in (("reasons",lambda x:x in ("count","share","root")),("roots",lambda x:isinstance(x,str) and len(x)>0),("paths",lambda x:isinstance(x,str) and 0<len(x)<=4096)):
        items=s[key]
        if not isinstance(items,list) or not all(accept(x) for x in items) or len(set(items))!=len(items): return False
    return True

def record_ok(r):
    return isinstance(r,dict) and sorted(r)==["incoming","outgoing","version"] and type(r["version"]) is int and r["version"]==1 and side_ok(r["outgoing"]) and side_ok(r["incoming"])

def below(path,prefix):
    if prefix=="": return True
    base=prefix if prefix.endswith("/") else prefix+"/"
    return path==prefix or path.startswith(base)

if __name__=="__main__":
    data=json.load(open(sys.argv[1],encoding="utf8"))
    for v in data["judge"]:
        held,reasons,roots=judge(v)
        print("judge:%s:%s:%s:%s"%(v["id"],"true" if held else "false",",".join(reasons),",".join(roots)))
    for v in data["exempt"]:
        print("exempt:%s:%s:%s"%(v["path"],"true" if v["path"].startswith(EXEMPT) else "false",v["path"].split("/")[0]))
    for v in data["below"]:
        print("below:%s|%s:%s"%(v["path"],v["prefix"],"true" if below(v["path"],v["prefix"]) else "false"))
    for kind in ("valid","invalid"):
        for v in data[kind]: print("%s:%s:%s"%(kind,v["id"],"true" if record_ok(v["value"]) else "false"))
