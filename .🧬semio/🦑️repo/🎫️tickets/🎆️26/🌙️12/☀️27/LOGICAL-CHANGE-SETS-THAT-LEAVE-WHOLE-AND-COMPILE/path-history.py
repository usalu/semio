#!/usr/bin/env python3
"""🧾 path-history.py "<suffix of path>": prints every journal line of the paths ending in the suffix (hlc time, origin, sha8, base8, set size). Reads the journals only."""
import glob,json,sys,time
suf=sys.argv[1];rows=[]
for g in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in g:continue
    for l in open(g,encoding="utf8",errors="replace"):
        if suf not in l:continue
        try:x=json.loads(l)
        except ValueError:continue
        if not x["path"].endswith(suf):continue
        t,n,o=x["hlc"].split("-",2);rows.append((int(t),int(n),o,x["path"],(x.get("sha256") or "-")[:8],(str(x.get("base")) or "-")[:8],(x.get("set") or {}).get("size"),x.get("operation",x.get("op",""))))
for r in sorted(rows):print(time.strftime("%d.%m %T",time.localtime(r[0]/1000)),r[2],"sha",r[4],"base",r[5],"set",r[6],r[7] if isinstance(r[7],str) else "",r[3][-40:])
