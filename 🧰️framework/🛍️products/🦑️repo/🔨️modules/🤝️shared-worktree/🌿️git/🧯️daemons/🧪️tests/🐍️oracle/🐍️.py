#!/usr/bin/env python3
"""🐍️ Independent oracle of the helper daemons (`../../🟦️.ts`): client count of a socket listing, state and processor time of a `ps` row, the idle verdict, the attribution of daemons by socket, the typed table of the Windows collector and the retirement decision over its listings, the age of a process and the reaping plan of a group, the memory text, the record rows and the retirement decision of a scenario. It shares no code with the TypeScript and reads the same language-agnostic fixture.
usage: 🐍️.py <🧫️fixtures/🔣️.json>    prints one JSON document {clients, activity, verdicts, attribution, scenarios, windows, windowsScenarios, memory, retirements}, each keyed by the id of the vector
Python 3.9 compatible."""
import json,re,sys
from fractions import Fraction

SUFFIX="/.git/fsmonitor--daemon.ipc"

def clients(text):
    paths=[line for line in text.split("\n") if line.startswith("n/") and line.endswith(SUFFIX)]
    return len(paths)-1 if paths else None

def activity(text):
    match=re.match(r"^\s*(\S+)\s+(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+(?:\.\d+)?)\s*$",text.strip())
    if not match: return None
    state,days,hours,minutes,seconds=match.groups()
    total=float(seconds)+60*int(minutes)+3600*int(hours or 0)+86400*int(days or 0)
    return {"sleeping":state[0] in "SI","cpuMilliseconds":int(total*1000+0.5)}

def verdict(vector):
    readings=[vector["before"],vector["after"]]
    if any((r["clients"] or 0)>0 for r in readings): return "client"
    if any(r["clients"] is None or r["activity"] is None for r in readings): return "unverified"
    a,b=readings[0]["activity"],readings[1]["activity"]
    return "idle" if a["sleeping"] and b["sleeping"] and a["cpuMilliseconds"]==b["cpuMilliseconds"] else "busy"

def attribution(vector):
    pids=[int(m.group(1)) for line in vector["ps"].split("\n") for m in [re.match(r"^\s*(\d+)\s+(?:.*[\s/])?git\s+fsmonitor--daemon\s+run(?:\s|$)",line)] if m]
    out=[]
    for pid in pids:
        repo=None
        for line in vector["lsof"].get(str(pid),"").split("\n"):
            if line.startswith("n/") and line.endswith(SUFFIX): repo=line[1:-len(SUFFIX)];break
        out.append({"pid":pid,"repo":repo})
    return out

def scenario(vector):
    retired,kept=[],{}
    for d in vector["daemons"]:
        if d["bytes"] is None or d["bytes"]<=vector["maximumBytes"]: continue
        pid=str(d["pid"])
        if d["repo"] is None: kept[pid]="unattributed";continue
        if not d["runs"]: kept[pid]="not-running";continue
        counts=[clients(text) for text in d["sockets"]]
        states=[activity(text) for text in d["activity"]]
        if any((c or 0)>0 for c in counts): kept[pid]="client";continue
        if any(c is None for c in counts) or any(s is None for s in states): kept[pid]="unverified";continue
        if not all(s["sleeping"] for s in states) or len({s["cpuMilliseconds"] for s in states})!=1: kept[pid]="busy";continue
        if d["stop"]: retired.append(d["pid"])
        else: kept[pid]="not-running"
    return {"retired":sorted(retired),"kept":kept}

DAEMON=re.compile(r'(?:^|[\s/\\])git(?:\.exe)?"?\s+fsmonitor--daemon\s+run(?:\s|$)')

def norm(path):
    path=path.replace("/","\\")
    return path if re.fullmatch(r"[A-Za-z]:\\?|\\",path) else path.rstrip("\\")

def inside(path,repo):
    a,b=norm(path).lower(),norm(repo).lower()
    return a==b or a.startswith(b if b.endswith("\\") else b+"\\")

def names(command,repo):
    text,b=command.replace("/","\\").lower(),norm(repo).lower()
    start=0
    while True:
        at=text.find(b,start)
        if at<0: return False
        nxt=text[at+len(b):at+len(b)+1]
        if nxt=="" or not re.match(r"[a-z0-9_.-]",nxt): return True
        start=at+1

def number(value):
    return value if isinstance(value,(int,float)) and not isinstance(value,bool) and value>=0 else None

def windows_table(text):
    try: parsed=json.loads(text)
    except ValueError: return {"daemons":[],"samples":{}}
    git=parsed.get("git") if isinstance(parsed,dict) else None
    items=git if isinstance(git,list) else ([] if git is None else [git])
    rows=[]
    for item in items:
        if not isinstance(item,dict): continue
        pid=item.get("pid")
        if isinstance(pid,bool) or not isinstance(pid,int) or pid<2 or not isinstance(item.get("command"),str): continue
        cwd=item.get("cwd")
        owner=item.get("owner")
        sleeping=item.get("sleeping")
        rows.append({"pid":pid,"command":item["command"],"cwd":cwd if isinstance(cwd,str) and cwd!="" else None,"owner":owner if isinstance(owner,int) and not isinstance(owner,bool) else None,"cpu":number(item.get("cpuMilliseconds")),"private":number(item.get("privateBytes")),"set":number(item.get("workingSetBytes")),"sleeping":sleeping if isinstance(sleeping,bool) else None})
    daemons,samples=[],{}
    pids={r["pid"] for r in rows if DAEMON.search(r["command"])}
    clients=[r for r in rows if r["pid"] not in pids]
    for r in rows:
        if r["pid"] not in pids: continue
        repo=norm(r["cwd"]) if r["cwd"] is not None and r["owner"]==r["pid"] else None
        size=r["private"] if r["private"] is not None else r["set"]
        daemons.append({"pid":r["pid"],"repo":repo,"bytes":size})
        if repo is None: continue
        known=sum(1 for c in clients if (c["cwd"] is not None and inside(c["cwd"],repo)) or names(c["command"],repo))
        unknown=any(c["cwd"] is None and not names(c["command"],repo) for c in clients)
        count=known if known>0 else (None if unknown else 0)
        activity=None if r["sleeping"] is None or r["cpu"] is None else {"sleeping":r["sleeping"],"cpuMilliseconds":r["cpu"]}
        samples[str(r["pid"])]={"clients":count,"activity":activity}
    return {"daemons":daemons,"samples":samples}

def windows(vector):
    return windows_table(vector["text"] if "text" in vector else json.dumps(vector["listing"]))

def windows_scenario(vector):
    texts=[json.dumps(l) for l in vector["listings"]]
    at=lambda i: windows_table(texts[min(i,len(texts)-1)])
    retired,kept=[],{}
    for d in at(0)["daemons"]:
        if d["bytes"] is None or d["bytes"]<=vector["maximumBytes"]: continue
        pid=str(d["pid"])
        if d["repo"] is None: kept[pid]="unattributed";continue
        if not vector["runs"]: kept[pid]="not-running";continue
        s=[at(i)["samples"].get(pid,{"clients":None,"activity":None}) for i in (1,2,3)]
        if (s[0]["clients"] or 0)>0: kept[pid]="client";continue
        pair=s[:2]
        if any((x["clients"] or 0)>0 for x in pair): kept[pid]="client";continue
        if any(x["clients"] is None or x["activity"] is None for x in pair): kept[pid]="unverified";continue
        a,b=pair[0]["activity"],pair[1]["activity"]
        if not (a["sleeping"] and b["sleeping"] and a["cpuMilliseconds"]==b["cpuMilliseconds"]): kept[pid]="busy";continue
        if s[2]["clients"] is None: kept[pid]="unverified";continue
        if s[2]["clients"]>0: kept[pid]="client";continue
        if vector["stop"]: retired.append(d["pid"])
        else: kept[pid]="not-running"
    return {"retired":sorted(retired),"kept":kept}

def memory(size):
    if size>=2**30:
        tenths=int(Fraction(size,2**30)*10+Fraction(1,2))
        return "%d.%d GB"%(tenths//10,tenths%10)
    return "%d MB"%int(Fraction(size,2**20)+Fraction(1,2))

REASONS=("idle-above-bound","stop-refused")

def retirements(text):
    out=[]
    for line in text.split("\n"):
        if line=="": continue
        try: row=json.loads(line)
        except ValueError: continue
        if not isinstance(row,dict) or row.get("kind")!="git-fsmonitor" or row.get("reason") not in REASONS: continue
        repo=row.get("repo")
        if not isinstance(repo,str) or repo=="": continue
        ok=True
        for key,low in (("atMs",0),("pid",2),("bytes",0),("boundBytes",0),("idleMs",0)):
            v=row.get(key)
            if isinstance(v,bool) or not isinstance(v,int) or v<low: ok=False
        if ok: out.append({k:row[k] for k in ("atMs","kind","repo","pid","bytes","boundBytes","idleMs","reason")})
    return out

def age(text):
    m=re.match(r"^\s*(?:(\d+)-)?(?:(\d+):)?(\d+):(\d+)\s*$",text)
    if not m: return None
    d,h,mi,s=[int(x) if x else 0 for x in m.groups()]
    return ((d*24+h)*60+mi)*60000+s*1000

def plan(vector):
    group,settle=vector["group"],vector["settle"]
    base={"repo":group["repo"],"keep":None,"reap":[]}
    ds=group["daemons"]
    if group["runs"] is None or any(x["ageMs"] is None for x in ds): return dict(base,defer="unverified")
    if not ds: return dict(base,defer="single")
    youngest=min(x["ageMs"] for x in ds)
    if youngest<settle: return dict(base,defer="settling")
    if group["runs"] is False: return dict(base,reap=[{"pid":x["pid"],"reason":"orphan"} for x in sorted(ds,key=lambda x:x["pid"])])
    newest=sorted(ds,key=lambda x:(x["ageMs"],-x["pid"]))[0]["pid"]
    if len(ds)==1: return dict(base,keep=newest,defer="single")
    return dict(base,keep=newest,reap=[{"pid":x["pid"],"reason":"superseded"} for x in sorted(ds,key=lambda x:x["pid"]) if x["pid"]!=newest])

if __name__=="__main__":
    data=json.load(open(sys.argv[1],encoding="utf8"))
    result={
        "clients":{v["id"]:clients(v["text"]) for v in data["clients"]},
        "activity":{v["id"]:activity(v["text"]) for v in data["activity"]},
        "verdicts":{v["id"]:verdict(v) for v in data["verdicts"]},
        "attribution":{v["id"]:attribution(v) for v in data["attribution"]},
        "scenarios":{v["id"]:scenario(v) for v in data["scenarios"]},
        "windows":{v["id"]:windows(v) for v in data["windows"]},
        "windowsScenarios":{v["id"]:windows_scenario(v) for v in data["windowsScenarios"]},
        "memory":{str(v["bytes"]):memory(v["bytes"]) for v in data["memory"]},
        "retirements":{v["id"]:retirements(v["text"]) for v in data["retirements"]},
        "ages":{v["id"]:age(v["text"]) for v in data["ages"]},
        "plans":{v["id"]:plan({"group":v["group"],"settle":data["reaping"]["settleMilliseconds"]}) for v in data["reaping"]["plans"]},
    }
    sys.stdout.buffer.write(json.dumps(result,sort_keys=True,ensure_ascii=False).encode("utf8"))
