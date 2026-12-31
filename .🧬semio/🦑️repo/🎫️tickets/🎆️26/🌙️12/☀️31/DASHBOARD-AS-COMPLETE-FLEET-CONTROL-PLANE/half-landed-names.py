#!/usr/bin/env python3
"""🪜️ Says for every changed program file of a stage which names it imports from another CHANGED file that live's text of that file does not export yet, and which policy keys of changed schemas are new: such pairs must not be in one landing step. Reads only. Usage: half-landed-names.py <stage name>"""
import json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";L=os.path.expanduser("~/Documents/semio/");b=json.load(open(S+"stage.json",encoding="utf8"))["bases"];read=lambda p:open(p,encoding="utf8").read()
names=lambda t:set(re.findall(r"export\s+(?:declare\s+)?(?:async\s+)?(?:function\*?|const|let|class|type|interface|enum)\s+([A-Za-z_$][\w$]*)",t))|{x.split(" as ")[-1].replace("type ","").strip() for g in re.findall(r"export\s+(?:type\s+)?\{([^}]*)\}",t) for x in g.split(",") if x.strip()}
bad=0
for p in sorted(b):
    if not p.endswith(".ts") or "🧪️tests" in p:continue
    for g,m in re.findall(r"""(?:import|export)\s+(?:type\s+)?\{([^}]*)\}\s*from\s*["'](\.[^"']+)["']""",read(S+"tree/"+p)):
        q=os.path.normpath(os.path.join(os.path.dirname(p),m))
        if q not in b or not q.endswith(".ts"):continue
        want={x.split(" as ")[0].replace("type ","").strip() for x in g.split(",") if x.strip()};have=names(read(L+q)) if b[q] else set();miss=sorted(want-have)
        if miss:bad+=1;print("changed" if b[p] else "new    ",p[-60:],"needs from",("changed " if b[q] else "NEW ")+q[-55:],miss)
for p in b:
    if b[p] and p.endswith(".json") and "🧪️tests" not in p:
        a,c=(json.loads(read(x+p))["definitions"] for x in(L,S+"tree/"))
        for d in c:
            x,y=a.get(d,{}).get("const"),c[d].get("const")
            if isinstance(y,dict):print("schema",p[-40:],d,"new keys",sorted(set(y)-set(x or {})),"gone",sorted(set(x or {})-set(y)))
print("pairs",bad)
