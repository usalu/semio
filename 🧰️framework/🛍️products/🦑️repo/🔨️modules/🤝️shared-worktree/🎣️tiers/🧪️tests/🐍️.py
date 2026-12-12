#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared worktree change detection tiers. It shares no code with `../🟦️.ts`: it reads the same language-agnostic fixture and re-derives the worktree-relative hint paths with `os.path` and `unicodedata`, the hint file splitting and the hook payload paths with `re` and `json`, and the nearest-rank percentiles with the third-party `numpy` (method `inverted_cdf`); the fixture is validated against the schema with the third-party `jsonschema` when it is installed.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch; the third-party libraries are found in the user site, so run it with `python3 -E`, not `-I`
Python 3.9 compatible (no match statements)."""
import json,math,os,re,sys,tempfile,unicodedata
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))
failures=[]

def check(ok,message):
    if not ok: failures.append(message)

def normalise(root,raw):
    if raw=="" or "\0" in raw: return None
    target=os.path.normpath(raw if os.path.isabs(raw) else os.path.join(root,raw))
    rel=os.path.relpath(target,root)
    if rel=="." or rel==".." or rel.startswith(".."+os.sep) or os.path.isabs(rel): return None
    rel=unicodedata.normalize("NFC",rel.replace(os.sep,"/"))
    if rel==".cache/f" or rel.startswith(".cache/f/"): return None
    return rel

def split_hint(text):
    items=re.split(r"[\0\n]",text)
    return [item[:-1] if item.endswith("\r") else item for item in items if item not in ("","\r")]

def hook_paths(text):
    try: value=json.loads(text)
    except ValueError: return []
    if not isinstance(value,dict) or not isinstance(value.get("tool_input"),dict): return []
    found=[]
    for key in ("file_path","notebook_path"):
        item=value["tool_input"].get(key)
        if isinstance(item,str) and item!="" and item not in found: found.append(item)
    return found

try:
    import jsonschema
    validator=jsonschema.Draft7Validator({"$ref":"#/definitions/Fixture","definitions":SCHEMA["definitions"]})
    for error in validator.iter_errors(FIXTURE): failures.append("schema: "+error.message)
    print("third-party: jsonschema")
except ImportError:
    print("jsonschema is not installed: schema validation skipped")

with tempfile.TemporaryDirectory() as parent:
    root=os.path.join(parent,"worktree"); outside=os.path.join(parent,"outside")
    os.makedirs(root); os.makedirs(outside)
    for case in FIXTURE["paths"]:
        raw=case["raw"].replace("{root}",root).replace("{outside}",outside)
        check(normalise(root,raw)==case["expect"],"path: "+case["name"])
for case in FIXTURE["hints"]:
    check(split_hint(case["text"])==case["expect"],"hint: "+case["name"])
for case in FIXTURE["hooks"]:
    check(hook_paths(case["text"])==case["expect"],"hook: "+case["name"])
try:
    import numpy
    for case in FIXTURE["percentiles"]:
        values=case["values"]
        for key,q in (("p50",50),("p95",95)):
            got=None if not values else numpy.percentile(values,q,method="inverted_cdf").item()
            check(got==case[key],"percentile %s: %s"%(key,case["name"]))
    print("third-party: numpy",numpy.__version__)
except ImportError:
    print("numpy is not installed: percentile vectors skipped")

for case in FIXTURE["delays"]:
    check(max(case["floor"],math.ceil(case["cost"]*(100/case["duty"]-1)))==case["expect"],"delay: "+case["name"])

def quantile(values,q):
    if not values: return None
    ordered=sorted(values)
    return ordered[min(len(ordered),max(1,math.ceil(q/100*len(ordered))))-1]

def js_round(value): return math.floor(value+0.5)

def latency_report(case):
    clock=[1000000]; samples={"publish":[],"apply":[]}
    def take(kind,ms):
        if not math.isfinite(ms) or ms>600000 or ms<-600000: return
        samples[kind].append((clock[0],max(0,js_round(ms)))); del samples[kind][:-100]
    def current(kind):
        return [ms for at,ms in samples[kind] if at>=clock[0]-3600000]
    for step in case["steps"]:
        if step["do"]=="advance": clock[0]+=step["ms"]
        elif step["do"]=="expect":
            want=step["report"]
            for key,kind in (("publishMs","publish"),("applyMs","apply")):
                for name,q in (("p50",50),("p95",95)):
                    if key in want: check(quantile(current(kind),q)==want[key][name],"latency %s %s: %s"%(key,name,case["name"]))
            if "samples" in want:
                for kind in ("publish","apply"): check(len(current(kind))==want["samples"][kind],"latency samples %s: %s"%(kind,case["name"]))
        else:
            for index in range(step.get("count",1)): take(step["do"],step["ms"]+index)
for case in FIXTURE["latencies"]: latency_report(case)

for case in FIXTURE["hotSets"]:
    stamps={}
    def alive(at): return [path for path,stamp in stamps.items() if at-stamp<=case["ttl"]]
    for step in case["steps"]:
        if step["do"]=="note" or (step["do"]=="noteMany" and step["count"]<=500):
            for path in ([step["path"]] if step["do"]=="note" else step["paths"]):
                stamps.pop(path,None); stamps[path]=step["at"]
                if len(stamps)>case["limit"]: del stamps[next(iter(stamps))]
        elif step["do"]=="expect":
            for path in [p for p,stamp in stamps.items() if step["at"]-stamp>case["ttl"]]: del stamps[path]
            if "snapshot" in step: check(list(stamps)==step["snapshot"],"hot snapshot: "+case["name"])
            for path,present in step.get("has",{}).items(): check((path in stamps)==present,"hot has: "+case["name"])

for case in FIXTURE["tierClocks"]:
    clocks={}
    for record in case["records"]:
        delay=max(record["floor"],math.ceil(record["cost"]*(100/record["duty"]-1)))
        passes=clocks.get(record["tier"],(0,))[0]+1
        clocks[record["tier"]]=(passes,record["cost"],delay)
    for tier,want in case["expect"].items():
        row=clocks.get(tier)
        got={"passes":0,"lastMs":None,"dutyPercent":None} if row is None else {"passes":row[0],"lastMs":round(row[1]),"dutyPercent":round(row[1]/max(1,row[1]+row[2])*1000)/10}
        check(got==want,"tier clock %s: %s"%(tier,case["name"]))

def scan_resume(order,mtimes,cursor,now,max_age):
    if cursor is None or now-cursor["startedMs"]>max_age or now<cursor["startedMs"]: return 0
    return sum(1 for item in order if mtimes[item]>cursor["mtimeMs"] or (mtimes[item]==cursor["mtimeMs"] and item<=cursor["id"]))

def cursor_of(text):
    try: value=json.loads(text)
    except ValueError: return None
    if not isinstance(value,dict) or sorted(value)!=["id","mtimeMs","startedMs","version"] or value["version"]!=1: return None
    numbers=[value["startedMs"],value["mtimeMs"],value["id"]]
    if any(isinstance(item,bool) or not isinstance(item,(int,float)) for item in numbers): return None
    if value["id"]!=int(value["id"]) or value["id"]<0: return None
    return value

try:
    import numpy as np
    for case in FIXTURE["scanOrders"]:
        ids=np.array(case["ids"],dtype=np.int64); times=np.array([case["mtimes"][item] for item in case["ids"]],dtype=np.float64)
        order=ids[np.lexsort((ids,-times))].tolist() if len(case["ids"]) else []
        check(order==case["order"],"scan order: "+case["name"])
        for row in case["resumes"]: check(scan_resume(case["order"],case["mtimes"],row["cursor"],row["now"],row["maxAgeMs"])==row["expect"],"scan resume: "+case["name"])
        for row in case["cursorAt"]:
            done=row["done"]; want=None if done<=0 else {"version":1,"startedMs":row["startedMs"],"mtimeMs":case["mtimes"][case["order"][done-1]],"id":case["order"][done-1]}
            check(want==row["expect"],"scan cursor: "+case["name"])
    print("third-party (scan order): numpy",np.__version__)
except ImportError:
    print("numpy is not installed: scan order vectors skipped")
for case in FIXTURE["cursorTexts"]: check(cursor_of(case["text"])==case["expect"],"cursor text: "+case["name"])

def recent_dirs(rows,since,file_limit,dir_limit):
    fresh=sorted([row for row in rows if row["mtimeMs"]>=since],key=lambda row:(-row["mtimeMs"],row["path"]))[:file_limit]
    found=[]
    for row in fresh:
        parent=row["path"].rpartition("/")[0]
        if parent not in found: found.append(parent)
        if len(found)>=dir_limit: break
    return found
for case in FIXTURE["recentDirectories"]: check(recent_dirs(case["rows"],case["sinceMs"],case["fileLimit"],case["dirLimit"])==case["expect"],"recent directories: "+case["name"])

def probe_step(state,now,seen):
    st,since,misses,sent,nxt=state
    if sent is not None:
        if seen is not None and seen>=sent:
            if st!="live": since=now
            st,misses,sent="live",0,None
        elif now-sent>=10000:
            misses+=1; sent=None
            if misses>=2 and st!="dead": st,since="dead",now
    probe=False
    if sent is None and now>=nxt: probe,sent,nxt=True,now,now+(60000 if st=="live" else 15000)
    return (st,since,misses,sent,nxt),probe
for case in FIXTURE["eventSources"]:
    state=("unknown",case["steps"][0]["now"],0,None,case["steps"][0]["now"])
    for step in case["steps"]:
        state,probe=probe_step(state,step["now"],step["seenMs"])
        check((state[0],state[2],probe)==(step["state"],step["misses"],step["probe"]),"event source %s at %d"%(case["name"],step["now"]))

for message in failures: print("MISMATCH",message)
total=len(FIXTURE["paths"])+len(FIXTURE["hints"])+len(FIXTURE["hooks"])+len(FIXTURE["percentiles"])+len(FIXTURE["delays"])+len(FIXTURE["latencies"])+len(FIXTURE["hotSets"])+len(FIXTURE["tierClocks"])+len(FIXTURE["scanOrders"])+len(FIXTURE["cursorTexts"])+len(FIXTURE["recentDirectories"])+len(FIXTURE["eventSources"])
print("%d vectors, %d mismatches"%(total,len(failures)))
sys.exit(1 if failures else 0)
