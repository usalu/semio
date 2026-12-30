# -*- coding: utf-8 -*-
"""🔑️ For every unit this machine compiled because the unit cache had nothing, the part of its key (toolchain, args, source, externs, environment, determinism) that differs from the previous lookup of the same crate; counted per hour. Read only. Usage from the checkout root: python3 -I what-changed-in-the-key.py [hours]"""
import collections,glob,json,re,sys,time
C=collections.Counter;since=time.time()*1000-float(sys.argv[1] if len(sys.argv)>1 else 8)*3600e3;rows=[];kinds=collections.defaultdict(C)
for f in glob.glob(".cache/b/r/m/u/x/*.jsonl"):
    for l in open(f,errors="replace"):
        try:x=json.loads(l)
        except ValueError:continue
        if x.get("atMs",0)<since-20*3600e3 or "crate" not in x:continue
        if x["atMs"]>=since:kinds[time.strftime("%d %H",time.localtime(x["atMs"]/1000))][x["kind"]]+=1
        p=dict(re.findall(r"(toolchain|args|source|externs|environment|determinism):(\S+)",str(x.get("reason"))))
        if len(p)>=5:rows.append((x["atMs"],x["crate"],x["kind"],p))
rows.sort(key=lambda r:r[0]);seen=collections.defaultdict(list);out=collections.defaultdict(C);det=collections.defaultdict(C)
for at,crate,kind,p in rows:
    h=time.strftime("%d %H",time.localtime(at/1000))
    if at>=since and kind=="miss":
        det[h][p.get("determinism")+"/"+p["toolchain"]]+=1
        if seen[crate]:
            b=min(([k for k in p if q.get(k)!=p[k]] for q in seen[crate][-40:]),key=len);out[h]["+".join(b) or "same key as before"]+=1
        else:out[h]["first lookup of the crate"]+=1
    seen[crate].append(p)
for h in sorted(kinds):print(h,dict(kinds[h].most_common(9)),"\n     differs in:",dict(out[h].most_common(7)),"\n     determinism/toolchain:",dict(det[h].most_common(4)))
