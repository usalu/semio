import os,re,sys,json
log=sys.argv[1]; cand=sys.argv[2]
def files(stage):
    out=set(); t=os.path.join(stage,"tree")
    for r,_,fs in os.walk(t):
        for f in fs: out.add(os.path.relpath(os.path.join(r,f),t))
    try: out|=set(json.load(open(os.path.join(stage,"stage.json"))).get("bases",{}))
    except Exception: pass
    return out
started={};ended=set()
for l in open(log,errors="replace"):
    m=re.match(r"\S+ START (\S+): repo land (?:--rebase )?(\S+) ",l)
    if m: started[m.group(1)]=m.group(2)
    m=re.match(r"\S+ END (\S+) ",l)
    if m: ended.add(m.group(1))
    m=re.match(r"\S+ START (\S+): repo land",l)
running=[s for i,s in started.items() if i not in ended]
c=files(cand)
for s in running:
    if os.path.realpath(s)!=os.path.realpath(cand) and c & files(s):
        print("OVERLAP",s); sys.exit(1)
