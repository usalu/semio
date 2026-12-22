#!/usr/bin/env python3
"""🚪 Independent model of the install-door custody: its own regular expressions for the door line and the `ps` listing, its own walk of the process tree, the door's progress rule, the verdict and the stall stop of a round. Arguments: the process-tree schema, the reinstall policy, the vectors. Prints one JSON document."""
import json,re,sys
tree=json.load(open(sys.argv[1],encoding="utf8"))["definitions"];door=json.load(open(sys.argv[2],encoding="utf8"));fixture=json.load(open(sys.argv[3],encoding="utf8"))
P=tree["Policy"]["const"];TOL=P["toleranceMilliseconds"];STOP=P["stallStopMilliseconds"];LOOK=tree["InstallDoor"]["const"]["lookbackLines"]
STUCK=door["stuckSeconds"]*1000;FRESH=door["progressSampleSeconds"]*3000;BOUND=door["maximumWaitSeconds"];STEP=door["progressCpuMilliseconds"]
EN=re.compile(r"^Waiting for the repo install, (\d+) s elapsed");DE=re.compile(r"(?:^| / )Warte auf die repo-Installation, (\d+) s vergangen")
def wait_of(lines):
    for line in reversed(lines[-LOOK:] if lines else []):
        line=line.rstrip("\r")
        for rx in (EN,DE):
            m=rx.search(line)
            if m:return int(m.group(1))
    return None
def cpu_ms(text):
    m=re.fullmatch(r"\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:[.,]\d+)?)\s*",text)
    if not m:return None
    d,h,mi,s=m.groups();return round((((int(d or 0)*24+int(h or 0))*60+int(mi))*60+float(s.replace(",",".")))*1000)
def subtree(case):
    pid=case["pid"]
    if "rows" in case:
        rows={}
        for line in case["rows"].splitlines():
            parts=line.split()
            if len(parts)==4 and parts[0].isdigit() and parts[1].isdigit():
                c=cpu_ms(parts[3])
                if c is not None:rows[int(parts[0])]=(int(parts[1]),c)
        if pid not in rows:return None
        members={pid};grew=True
        while grew:
            grew=False
            for p,(pp,_) in rows.items():
                if p not in members and pp in members:members.add(p);grew=True
        return sum(rows[p][1] for p in members)
    table={r["pid"]:r for r in case["table"]};root=table.get(pid)
    if root is None or "cpu" not in root.get("windows",{}):return None
    members={pid};grew=True
    while grew:
        grew=False
        for r in case["table"]:
            par=table.get(r["ppid"])
            if r["pid"] not in members and r["ppid"] in members and par is not None and r["startMs"]>=par["startMs"]-TOL:members.add(r["pid"]);grew=True
    return round(sum(table[p]["windows"]["cpu"]["kernel"]+table[p]["windows"]["cpu"]["user"] for p in members if "cpu" in table[p].get("windows",{}))/10000)
def step(prior,sample):
    if prior is None or prior["pid"]!=sample["pid"] or sample["cpuMs"]>=prior["cpuMs"]+STEP:return {"pid":sample["pid"],"cpuMs":sample["cpuMs"],"sinceMs":sample["nowMs"]}
    return prior
def custody(c):
    f=c["files"];h=f["holder"];pid=None if h is None else h["pid"];now=c["nowMs"]
    out=lambda kind,silent=0,cap=False:{"kind":kind,"pid":pid,"silentMs":silent,"capacity":cap}
    if c["waitedSeconds"]>=BOUND:return out("bound")
    if not c["table"] or h is None:return out("unknown")
    row=next((r for r in c["table"] if r["pid"]==pid),None);written=f["holderWrittenMs"]
    if row is None or (written is not None and row["startMs"]-written>TOL):return out("gone")
    p=f["progress"];fresh=p is not None and p["pid"]==pid and now-p["atMs"]<=FRESH
    if fresh and p["waitingForCapacity"]:return out("progressing",0,True)
    marks=[x for x in (p["sinceMs"] if fresh else None,c["cpu"]["sinceMs"] if c["cpu"] and c["cpu"]["pid"]==pid else None,written) if x is not None]
    if not marks:return out("unknown")
    silent=max(0,now-max(marks));return out("silent" if silent>=STUCK else "progressing",silent)
NORM=[re.compile(x) for x in P["normalisePatterns"]]
def norm(line):
    t=line.replace("\r","").strip()
    for rx in NORM:t=rx.sub("#",t)
    return t
def rounds(case):
    seen=set();last=None;cpu=None;out=[];start=case["steps"][0]["atS"]
    for s in case["steps"]:
        now=1_800_000_000_000+s["atS"]*1000
        fresh=False
        for line in s["lines"]:
            k=norm(line)
            if k and k not in seen:seen.add(k);fresh=True
        if fresh or last is None:last=now
        waited=wait_of(s["lines"]);kind=None
        if waited is not None:
            h=s["files"]["holder"]
            if h is not None and s["cpuMs"] is not None:cpu=step(cpu,{"pid":h["pid"],"cpuMs":s["cpuMs"],"nowMs":now})
            kind=custody({"waitedSeconds":waited,"files":s["files"],"table":s["table"],"cpu":cpu,"nowMs":now})["kind"]
        out.append({"kind":kind,"stop":now-last>=STOP and kind!="progressing"})
    return out
print(json.dumps({"waits":[wait_of(c["lines"]) for c in fixture["waits"]],"cpu":[step(c["prior"],c["sample"]) for c in fixture["cpu"]],"subtree":[subtree(c) for c in fixture["subtree"]],"custody":[custody(c) for c in fixture["custody"]],"rounds":[rounds(c) for c in fixture["rounds"]]},ensure_ascii=False))
