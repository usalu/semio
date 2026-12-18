import json,sys,re,collections
d=json.load(open(sys.argv[1]))
skip=sys.argv[2] if len(sys.argv)>2 else "target<44"
agg=collections.defaultdict(lambda:collections.defaultdict(set))
for k,v in d.items():
    vp,mode,*scr=k.split("-")
    scr="-".join(scr)
    for i in v:
        if i.startswith(skip) and skip: continue
        t=re.sub(r"\d+(\.\d+)?","N",i)[:110]
        agg[t][scr].add(vp)
for t,s in sorted(agg.items(), key=lambda x:-sum(len(v) for v in x[1].values())):
    print(t, "|", "; ".join(f"{k}:{','.join(sorted(v))}" for k,v in list(s.items())[:4]))
