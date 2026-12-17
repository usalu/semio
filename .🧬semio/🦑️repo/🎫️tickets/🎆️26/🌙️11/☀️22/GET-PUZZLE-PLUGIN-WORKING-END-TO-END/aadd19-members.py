#!/usr/bin/env python3
"""🔎 aadd19 check that every Cargo workspace member exists. Usage: OUT.json"""
import tomllib,os,sys,json,glob,subprocess
WT="/home/deck/semio"
ws=["Cargo.toml"]
for r in ["✏️s","🧰️framework","🌎️hub"]:
    out=subprocess.run(["grep","-rl","--include=Cargo.toml","-E","^\\[workspace\\]",r,"--exclude-dir=node_modules","--exclude-dir=target","--exclude-dir=.cache","--exclude-dir=🗑️generated"],cwd=WT,capture_output=True,text=True).stdout.split("\n")
    ws+=[x for x in out if x]
res={};
for w in sorted(set(ws)):
    try:t=tomllib.load(open(os.path.join(WT,w),"rb"))
    except Exception as e:res[w]={"error":str(e)};continue
    base=os.path.dirname(os.path.join(WT,w));k=t.get("workspace")
    if k is None:continue
    miss=[]
    for m in k.get("members",[]):
        if any(c in m for c in "*?["):
            if not glob.glob(os.path.join(base,m)):miss.append(m)
        elif not os.path.isfile(os.path.join(base,m,"Cargo.toml")):miss.append(m)
    res[w]={"members":len(k.get("members",[])),"missing":miss}
json.dump(res,open(sys.argv[1],"w"),ensure_ascii=False,indent=1)
print(len(res),{w:v["missing"] for w,v in res.items() if v.get("missing") or "error" in v})
