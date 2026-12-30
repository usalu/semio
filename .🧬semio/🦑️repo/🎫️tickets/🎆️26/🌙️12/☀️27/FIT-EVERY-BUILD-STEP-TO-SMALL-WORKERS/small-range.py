#!/usr/bin/env python3
"""📏 Counts, for each given stage, the files its changed scripts load (static, type-only, re-export and literal dynamic imports), whole and per file, to see which checks fall into the small bookings. Reads only; run from the repository root: small-range.py <stage> ... The count leaves out the library files of the compiler and of the packages, so the compiler's own number is higher."""
import json,os,re,sys
pattern=re.compile(r'''(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s*)["'](\.{1,2}/[^"'\n]+)["']''');home=os.path.expanduser("~/.local/share/semio/")
def closure(starts,tree):
    where=lambda p:tree+"/"+p if os.path.isfile(tree+"/"+p) else p;seen=set();todo=list(starts)
    while todo:
        p=todo.pop()
        if p in seen: continue
        seen.add(p)
        if not p.endswith((".ts",".tsx",".mts")): continue
        for t in pattern.findall(open(where(p),errors="ignore").read()):
            q=os.path.normpath(os.path.join(os.path.dirname(p),t))
            for tail in("",".ts",".tsx","/index.ts"):
                if os.path.isfile(where(q+tail)): todo.append(q+tail);break
    return len(seen)
for s in sys.argv[1:]:
    d=json.load(open(home+s+"/stage.json"));tree=home+s+"/tree";staged={os.path.relpath(os.path.join(a,f),tree) for a,_,fs in os.walk(tree) for f in fs if not f.startswith("._")}|set(d["bases"]);ts=[p for p in sorted(staged) if p.endswith((".ts",".tsx")) and p not in d.get("deletes",[])]
    each=sorted(((closure([p],tree),p) for p in ts),reverse=True);print(s,"all changed:",closure(ts,tree),"| per file:",[(n,p[-45:]) if len(each)<7 else n for n,p in each])
