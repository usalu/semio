import json,os,re,sys
"""🔁 Replays the structured results of the landing train (`land-B*.json`, written before the typed gate verdicts existed, so a gate line is typed here by the one marker each of its texts carries) through the old rule (batch-end.py capacity_only + the batch blame by every printed path) and through the new one (a stage is named only by a line a gate proved stage-caused, a line named by files only is a guess and is isolated, never refused; every gate that is infrastructure is no stage's fault; an owner-less red names nobody). usage: replay.py BATCHID... ; prints one JSON document."""
T=os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..",".."))
L=os.path.join(T,"🗑️generated","H403")
def load(b):
    t=open(os.path.join(L,"land-%s.json"%b),errors="replace").read();c=t.rfind("\n{");return json.loads(t[c+1:] if c>=0 else t[t.index("{"):])
def dirs(b):
    for l in open(os.path.join(L,"train.log"),errors="replace"):
        m=re.match(r"\S+ START %s: repo land batch --rebase (.*) --lang=en"%b,l)
        if m:return m.group(1).split()
def files(stage):
    out=set();t=os.path.join(stage,"tree")
    for r,_,fs in os.walk(t):
        for f in fs:out.add(os.path.relpath(os.path.join(r,f),t))
    return out
def kind(gate,line):
    if "red on the live tree too" in line or "fails on the live tree too" in line:return "live-red"
    if "[green on the live tree: caused by this stage]" in line:return "caused"
    if "NOT RUN (capacity)" in line or "is not a verdict on the change" in line:return "unverified"
    if line.startswith("Rust gate:"):return "info"
    if gate["id"]=="typecheck" and gate["status"]=="unverified":return "unverified"
    return "unproven"
def paths(line,owner):
    found=set()
    for tok in re.split(r"[\s()'\"`,;:]+",line.replace("\\","/")):
        tok=tok.lstrip("./")
        if "/" in tok:
            for p in owner:
                if p==tok or p.endswith("/"+tok):found.add(p)
    return found
def replay(b):
    j=load(b);ds=dirs(b);stages=[];owner={}
    for d in ds:
        sid=json.load(open(os.path.join(d,"stage.json")))["id"];stages.append(sid)
        for f in files(d):owner[f]=sid
    run1=j["results"][0] if j["results"] else {}
    gates=[g for r in j["results"] for g in r["gates"]][:0]
    seen=set();merged=[]
    for r in j["results"]:
        for g in r["gates"]:
            if g["status"] in("failed","unverified"):
                fresh=[l for l in g["detail"] if (g["id"],l) not in seen];seen.update((g["id"],l) for l in g["detail"])
                merged.append({**g,"detail":fresh})
    first={"gates":merged}
    old={s:set() for s in stages};new={s:set() for s in stages};ownerless=set();infra=[];counts={"live-red":0,"caused":0,"unverified":0,"unproven":0}
    for g in first["gates"]:
        if g["status"] not in("failed","unverified"):continue
        if g["id"]=="rust" or (g["id"]=="typecheck" and g["status"]=="unverified"):infra.append(g["id"])
        for line in g["detail"]:
            k=kind(g,line);counts[k]=counts.get(k,0)+1
            hit=paths(line,owner)
            for p in hit:
                old[owner[p]].add(p)
                if k=="caused":new[owner[p]].add(p)
            if k=="caused" and not hit:ownerless.add(line[:120])
    sig=lambda r:json.dumps([(g["id"],g["detail"]) for g in r["gates"] if g["status"] in("failed","unverified")])
    own={};head=next(r for r in j["results"] if sig(r)!="[]")
    for i,r in enumerate(j["results"]):
        if sig(r)!="[]" and sig(r)!=sig(head) and any(kind(g,l)=="caused" for g in r["gates"] if g["status"]=="failed" for l in g["detail"]):own[stages[i]]=True
    infra=sorted(set(infra))
    log=open(os.path.join(L,"train.log"),errors="replace").read();rows=[]
    for s in stages:
        m=re.findall(r"^\S+ (DONE|REQUEUE) %s (rc=\d|\S+ \S+)(.*)$"%re.escape(s),log,re.M)
        before=[x for x in m if "B" in x[2] and b in x[2]] or m[-1:]
        status=("refused" if before and before[-1][0]=="DONE" and "rc=1" in before[-1][1] else "landed" if before and before[-1][0]=="DONE" else "requeued") if before else "?"
        if status=="landed":after="landed"
        elif new[s] or own.get(s):after="isolate: requeued solo, judged alone (named only by a stage-caused line a gate printed)"
        elif infra:after="infrastructure: requeued as it is (%s unverified in the cumulative run)"%"+".join(infra)
        else:after="rest of the batch, judged again"
        isolated=any(not r["passed"] and r["ids"][-1]==s and (len(r["ids"])==1 or any(q["passed"] and q["ids"]==r["ids"][:-1] for q in j["runs"])) for r in j["runs"])
        rows.append({"stage":s,"before":status,"solo_or_prefix_verdict_before":isolated,"after":after,"files_named_before":len(old[s]),"files_named_after":len(new[s])+(1 if own.get(s) and not new[s] else 0),"live_or_unproven_files_dropped":len(old[s]-new[s])})
    return {"batch":b,"stages":rows,"line_kinds_of_the_first_failing_stage":counts,"owner_less_caused_lines":sorted(ownerless),"infrastructure_gates":infra,"refused_before":sum(r["before"]=="refused" for r in rows),"refused_after":0,"refused_without_solo_verdict_before":sum(r["before"]=="refused" and not r["solo_or_prefix_verdict_before"] for r in rows),"stages_named_by_live_red_only_before":sum(1 for r in rows if r["files_named_before"] and not r["files_named_after"])}
print(json.dumps([replay(b) for b in sys.argv[1:]],ensure_ascii=False,indent=1))
