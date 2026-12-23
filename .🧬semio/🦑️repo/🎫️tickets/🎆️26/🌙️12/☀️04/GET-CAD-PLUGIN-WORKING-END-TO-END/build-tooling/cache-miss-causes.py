"""Counterfactual on the recorded lookups: which units of a later pass equal an earlier pass's unit once the source spelling (and, second, the manifest root) no longer names the closed folder."""
import json,collections,hashlib,sys
rows=[]
for f in ["u/y/lookups.1.jsonl","u/y/lookups.jsonl"]:
    for l in open(f):
        try: rows.append(json.loads(l))
        except ValueError: pass
att=collections.OrderedDict()
for r in rows:
    if r.get("attempt"): att.setdefault(r["attempt"],[]).append(r)
names=list(att)
host=lambda r:"host" if "args.target" not in r["components"] else "wasm"
def ident(a,drop):
    table=collections.defaultdict(list)
    for r in att[a]: table[(r["crate"],host(r))].append(r)
    memo={}
    def go(r,seen=()):
        k=id(r)
        if k in memo: return memo[k]
        if r["crate"] in seen: return "cycle"
        c=[]
        for n,v in sorted(r["components"].items()):
            if n in drop: continue
            if n.startswith("extern:"):
                d=n[7:]; cand=table.get((d,host(r))) or table.get((d,"host"))
                v=("|".join(sorted(go(x,seen+(r["crate"],)) for x in cand)) if cand else "raw:"+v)
            c.append((n,v))
        memo[k]=hashlib.sha256(json.dumps([r["crate"],c]).encode()).hexdigest(); return memo[k]
    return {id(r):go(r) for r in att[a]}
sys.setrecursionlimit(10000)
for label,drop in (("source",{"args.source"}),("source+manifest",{"args.source","roots"})):
    known=set(); print("##",label)
    for a in names:
        ids=ident(a,drop); hit=sum(1 for v in ids.values() if v in known)
        print(a[:8],"units",len(ids),"would hit",hit,"left",len(ids)-hit)
        if a in names[-3:]:
            left=[r for r in att[a] if ids[id(r)] not in known]; print("   left:",[r["crate"] for r in left][:14])
        known|=set(ids.values())
print("## root causes: differences other than source spelling and other than an extern that is itself explained")
for a in names[-3:]:
    i=names.index(a); prior=collections.defaultdict(list)
    for b in names[:i]:
        for r in att[b]: prior[(r["crate"],host(r))].append(r)
    mine={(r["crate"],host(r)) for r in att[a]}|{(r["crate"],"any") for r in att[a]}
    c=collections.Counter(); new=[]; clean=0
    for r in att[a]:
        p=prior.get((r["crate"],host(r)))
        if not p: new.append(r["crate"]+"/"+host(r)); continue
        def why(x):
            d={n for n in set(x["components"])|set(r["components"]) if x["components"].get(n)!=r["components"].get(n)}-{"args.source"}
            return {n for n in d if not(n.startswith("extern:") and (n[7:],"any") in mine)}
        w=min((why(x) for x in p),key=len)
        if not w: clean+=1
        else:
            for n in w: c[n]+=1
    print(a[:8],"units",len(att[a]),"no earlier record",len(new),"explained by source spelling alone",clean,"other",c.most_common(14)); print("   no record:",new[:12])
