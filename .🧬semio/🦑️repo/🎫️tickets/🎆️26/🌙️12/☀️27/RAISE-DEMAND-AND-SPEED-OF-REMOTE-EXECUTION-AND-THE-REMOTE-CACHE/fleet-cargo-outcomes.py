"""📋️ Baseline of whole Cargo runs in a window: every `repo fleet run ... cargo check|build|carried` of this machine by outcome, worker and job. A verdict is a run in which Cargo ran to its end (exit 0, or a compile or test error); one job is the same command within 15 minutes without its worker, memory and time options.
Usage, from the checkout root: python3 fleet-cargo-outcomes.py [end as YYYYMMDDTHHMMSS UTC, default now] [hours, default 24]"""
import json,os,re,sys,time,calendar,collections
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
stamp=lambda s:calendar.timegm(time.strptime(s[:15].replace("T",""),"%Y%m%d%H%M%S"))
end=stamp(sys.argv[1]) if len(sys.argv)>1 else time.time();hours=float(sys.argv[2]) if len(sys.argv)>2 else 24
RULES=(("no cargo capability",r"no ready checkout candidate for \S+: cargo\b"),("stage-held",r"candidate for \S+: stage-held"),("working in a stage",r"candidate for \S+: working"),("replica catching up",r"candidate for \S+: replica-catching-up"),("promoting",r"promot"),("not registered",r"no registration"),("not serving",r"not-serving"),("replica behind",r"replica-behind"),("memory",r"by memory|by physical|memory-low|no headroom: memory"),("time limit",r"exceeded its timeout"),("disk full on the worker",r"GiB frei"),("operation catalogue differs",r"catalogue differs"),("upload timeout",r"upload[^\n]*(?:too long|timed out|timeout)"),("cache 503",r"\b503\b"),("cancelled",r"cancelled"),("source not accepted",r"the source (?:holds|exceeds)|argument is not allowed"),("replica cut",r"no-cut|consistent cut|cut "))
rows=[]
for e in os.scandir(".cache/f/runs"):
    if not re.match(r"\d{8}T\d{6}",e.name): continue
    t=stamp(e.name)
    if not end-hours*3600<=t<=end: continue
    try:d=json.load(open(e.path+"/run.json"))
    except Exception: continue
    s=str(d.get("command"))
    if not re.match(r"repo (?:--\S+ )*fleet run .*?\bcargo (check|build|carried)\b",s): continue
    try:text=open(e.path+"/output.log",errors="ignore").read()
    except Exception:text=""
    lines=[l for l in text.split("\n") if l.strip() and not l.startswith("[repo] ")];last="\n".join(lines[-2:])
    verdict=d.get("exitCode")==0 or bool(re.search(r"could not compile|test result: FAILED|error: \d+ target",text)) and d.get("exitCode") not in(130,143)
    kind="VERDICT exit "+str(d.get("exitCode")) if verdict else next((k for k,p in RULES if re.search(p,last,re.I)),"other")
    w=re.search(r"--on[= ](\S+)",s);job=re.sub(r"--(?:on|memory|seconds|language)[= ]\S+ ?","",s)
    rows.append((t,kind,w[1] if w else "?",job,e.name,(d.get("durationMs") or 0)/1000,last[-230:]))
print("requests",len(rows));c=collections.Counter(r[1] for r in rows)
for k,n in c.most_common(): print(f"{n:3d} {k:24s}",dict(collections.Counter(r[2] for r in rows if r[1]==k).most_common()))
jobs={}
for r in sorted(rows):
    k=next((k for k in jobs if k[0]==r[3] and r[0]-jobs[k][-1][0]<900),None)
    if k is None: k=(r[3],r[0]);jobs[k]=[]
    jobs[k].append(r)
print("jobs",len(jobs),"with a verdict",sum(any(r[1].startswith("VERDICT") for r in v) for v in jobs.values()))
for r in sorted(rows):
    if r[1].startswith("VERDICT") or r[1] in("other","replica cut","time limit"): print(r[4][:15],r[1],r[2],round(r[5]),"s",r[6].replace("\n"," / ")[-210:])
