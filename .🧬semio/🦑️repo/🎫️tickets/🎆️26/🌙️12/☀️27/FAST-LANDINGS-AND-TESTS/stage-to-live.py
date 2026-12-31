#!/usr/bin/env python3
"""⏱️ Minutes from "stage finished" to "live" for landed TypeScript stages, and where the time of their runs goes.
Usage: python3 -I stage-to-live.py [--since "2026-12-30 18:00"] [--runs-since "2026-12-30 20:30"] [--until "…"]   (local time; prints markdown, writes nothing)"""
import argparse,calendar,collections,glob,hashlib,json,os,re,statistics,time
P=argparse.ArgumentParser();P.add_argument("--since",default="2026-12-30 18:00");P.add_argument("--runs-since");P.add_argument("--until");A=P.parse_args()
stamp=lambda s:time.mktime(time.strptime(s,"%Y-%m-%d %H:%M"))
since=stamp(A.since);runs_since=stamp(A.runs_since or max(A.since,"2026-12-30 20:30"));until=stamp(A.until) if A.until else time.time()
T=os.path.dirname(os.path.abspath(__file__));M=os.path.dirname(os.path.dirname(T));S=os.path.expanduser("~/.local/share/semio")
when=lambda t:time.strftime("%d %H:%M",time.localtime(t)) if t else "not known"
logs=[];seen=set()
for f in glob.glob(glob.escape(M)+"/*/*/🗑️generated/*"):
    if not re.search(r"\.(log|out)(\.\d+)?$",f):continue
    s=os.stat(f)
    if s.st_mtime<min(since,runs_since)-3600 or s.st_mtime>until or s.st_size>3e6:continue
    text=open(f,encoding="utf8",errors="replace").read();key=hashlib.sha1(text.encode()).digest()
    if text and key not in seen:seen.add(key);logs.append((os.path.basename(f),s.st_birthtime,s.st_mtime,text))
papers=collections.defaultdict(list)
for name,birth,end,text in logs:
    for n in re.findall(r"^OFFICIAL \w+[^|]*\| (\S+) \|",text,re.M):papers[n].append(("T",end))
    for row in re.findall(r"^\[would-promote\] (.+?): (?:promotable|nothing of it)",text,re.M):
        for n in row.split(" + "):papers[n.strip()].append(("P",end))
    m=re.match(r"types7-(.+?)\.log",name)
    if m and re.search(r"^part (\d+) of \1:",text,re.M):papers[m[1]].append(("Y",end))
    m=re.match(r"types-joint-(\w+)\.log$",name)
    if m and "[hub-slot] started" in text and "[hub-slot] ended" in text:
        for d in glob.glob(glob.escape(M)+f"/*/*/🗑️generated/joint-types-{m[1]}-sums.json"):
            for n in json.load(open(d)):papers[n].append(("Y",end))
READ={"restart-keeps-its-proof":("2026-12-30 21:41","read: report 21:41 'complete'")}
rows=[];others=[]
for d in glob.glob(S+"/*-stage-rollback-20*"):
    name=re.sub(r"-rollback-[\d-]+$","",os.path.basename(d));landed=os.stat(d).st_birthtime
    if not since<=landed<=until or re.match(r"(m(0[1-9]|1\d|2[0-2])-|auto-rival)",name):continue
    files=[os.path.join(r,f) for r,_,fs in os.walk(f"{S}/{name}/tree") for f in fs]
    if sum(f.endswith((".ts",".tsx",".mts")) for f in files)<=sum(f.endswith(".rs") for f in files):others.append(name[:-6]);continue
    times=[os.stat(f).st_mtime for f in files]+([os.stat(f"{S}/{name}/stage.json").st_mtime] if os.path.exists(f"{S}/{name}/stage.json") else [])
    finished=max(times) if max(times)<=landed else None
    found=[(k,t) for key in (name,name[:-6]) for k,t in papers.get(key,[]) if t<=landed]
    last=max((t for _,t in found),default=None);source="inferred: log end of "+"".join(sorted({k for k,_ in found})) if found else "not known"
    if name[:-6] in READ and stamp(READ[name[:-6]][0])<=landed:last,source=stamp(READ[name[:-6]][0]),READ[name[:-6]][1]
    if finished and last and finished>last:source+="; stage changed after that paper"
    rows.append((landed,name[:-6],finished,last,source))
rows.sort()
print(f"## (a) Landed TypeScript stages, {when(since)} to {when(until)}\n")
print("Finished: newest time of `tree/` and `stage.json` (measured; 'not known' if changed after the landing). Landed: creation time of the rollback folder (measured). Last paper: T = OFFICIAL line, Y = type check, P = would-promote; only logs still on disk.\n")
print("| Stage | Finished | Last paper | Landed | Finished to live, min | Papers to live, min | Source of last paper |\n|---|---|---|---|---|---|---|")
mins=lambda a,b:"not known" if a is None else f"{(b-a)/60:.0f}"
for landed,name,finished,last,source in rows:print(f"| `{name}` | {when(finished)} | {when(last)} | {when(landed)} | {mins(finished,landed)} | {mins(last,landed)} | {source} |")
print(f"\nLeft out as not TypeScript (Rust, data or locks only): {', '.join(sorted(others)) or 'none'}.\n\n## (b) Median and spread\n")
for title,at in (("Finished to live",2),("Last paper to live",3)):
    v=sorted((r[0]-r[at])/60 for r in rows if r[at] is not None)
    if len(v)>1:
        q=statistics.quantiles(v,n=4,method="inclusive");print(f"- {title}: {len(v)} of {len(rows)} stages; median {q[1]:.0f} min, quartiles {q[0]:.0f} and {q[2]:.0f}, smallest {v[0]:.0f}, largest {v[-1]:.0f}.")
step=collections.defaultdict(list)
def waits(text,pattern,period):
    n=segments=0;inside=False
    for line in text.splitlines():
        hit=bool(re.match(pattern,line));n+=hit;segments+=hit and not inside;inside=hit
    return n*period-segments*period/2 if n else None
for name,birth,end,text in logs:
    if end<runs_since:continue
    light=waits(text,r"\[light\] (waiting for a turn|two runs are going|nothing starts)",60)
    if light:
        step["waiting for a light turn"].append(light)
        if not re.search(r"^(\[time\]|copy: |OFFICIAL|\[would-promote\]|\[hub-slot\] started)|^\d+ of \d+ files ran",text,re.M):step["of it: light waits of runs that never started"].append(light)
    lock=waits(text,r"\[gentle-copy\] (waits: another|gives way)",60)
    if lock:step["copy lock wait"].append(lock)
    hub=waits(text,r"\[hub-slot\] waiting",61)
    if hub:
        step["waiting for a hub slot (all kinds)"].append(hub)
        if "[hub-slot] started" not in text:step["of it: hub slot waits of runs that never started"].append(hub)
        if name.startswith("types"):step["of it: queued type checks"].append(hub)
    lap={k:int(v) for k,v in re.findall(r"^\[time\] (.+?) done after (\d+) s",text,re.M)}
    if "copy" in lap:step["copy (light run)"].append(max(0,lap["copy"]-lap.get("list of banned tests",0)-(lock or 0)))
    if "check for links" in lap:step["link check"].append(lap["check for links"]-lap["copy"])
    if "tests" in lap:step["tests"].append(lap["tests"]-lap["check for links"])
    run=re.search(r"\bRun (\d{8}T\d{6})\d*Z-",text)
    if run and name.startswith("types"):
        took=end-calendar.timegm(time.strptime(run[1],"%Y%m%dT%H%M%S"))
        if 0<took<3*3600:step["type check"].append(took)
    w=re.search(r"\(copy (\d+) s, together (\d+) s",text)
    if w:
        step["would-promote itself"].append(int(w[2]));step["of it: its copy, lock wait included"].append(int(w[1]))
        at=re.match(r"promote-together-(\d\d)(\d\d)(\d\d)\.log",name)
        if at:
            day=time.localtime(end);birth=time.mktime((day.tm_year,day.tm_mon,day.tm_mday,int(at[1]),int(at[2]),int(at[3]),0,0,-1));birth-=86400*(birth>end)
        behind=end-birth-int(w[2])
        if -5<behind<3*3600:step["would-promote wait at its lock"].append(max(0,behind))
print(f"\n## (c) Where the time goes, runs that ended since {when(runs_since)}\n")
print("Summed over runs that work beside each other, so it is run time and not clock time. Waits for a turn, a slot and the copy lock are counted from their once-a-minute lines (inferred, about half a minute per wait); copy, link check, tests and would-promote are printed by the runs (measured); type check is from the run's own start stamp to the end of its log (inferred, holds overlay and memory queue); the would-promote lock wait is log life minus its own time (inferred). Overwritten logs are lost.\n")
print("| Step | Runs | Median, s | Total, min |\n|---|---|---|---|")
for k,v in sorted(step.items(),key=lambda kv:(kv[0].startswith("of it"),-sum(kv[1]))):print(f"| {k} | {len(v)} | {statistics.median(v):.0f} | {sum(v)/60:.0f} |")
top,v=max(((k,v) for k,v in step.items() if not k.startswith("of it")),key=lambda kv:sum(kv[1]))
never={k:sum(step[f"of it: {n} of runs that never started"])/60 for k,n in (("waiting for a light turn","light waits"),("waiting for a hub slot (all kinds)","hub slot waits"))}
print("\nOf the runs that did start: "+", ".join(f"{k} {sum(step[k])/60-x:.0f} min" for k,x in never.items())+".")
print(f"\n## (d) Largest step: {top}\n\n{sum(v)/60:.0f} min over {len(v)} runs, median {statistics.median(v)/60:.1f} min, longest {max(v)/60:.0f} min; {sum(x>600 for x in v)} runs waited or worked more than 10 min. Next: "+", ".join(f"{k} {sum(x)/60:.0f} min" for k,x in sorted(step.items(),key=lambda kv:-sum(kv[1])) if k!=top and not k.startswith("of it"))+".")
