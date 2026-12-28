"""Classifies every declined fleet-run job of no-idle-parse.py by the full scheduler answer. Arguments: jobs.json."""
import collections,json,re,sys,time
J=[j for j in json.load(open(sys.argv[1])) if j["acc"] or j["dec"]]
def answer(j):
    if j["faults"]: return j["faults"][-1]["en"]
    for l in reversed(j["lines"]):
        if "no worker could take the operation:" in l: return l.split("operation:",1)[1]
    return ""
def reason(body,text):
    m=re.search(r"no-idle-machine, \S+ (excluded|refused after accepting, )\s*by ([a-z-]+)",body)
    if m: return ("before: " if m.group(1)=="excluded" else "after: ")+m.group(2)
    if "no-idle-machine" not in body: return "other: "+body.split("execution: ")[-1].split(",")[0]
    m=re.search(r"g1-m\d\d refused by ([a-z-]+)",text)
    if m: return "after (name cut off the log): "+m.group(1)
    if "No worker offers the platform" in text: return "no registered worker matches platform+pin" if "semio-pin" in text else "no registered worker matches platform (unpinned)"
    m=re.search(r"g1-m\d\d excluded by ([a-z-]+)",text)
    if m: return "before: "+m.group(1)
    return "unexplained"
rows=[]
for j in J:
    pinned=bool(re.match(r"(g1-)?m\d+$",j["on"]))
    last=j["acc"][-1] if j["acc"] else None
    ran=bool(last) and not any(w==last for w,_ in j["dec"])
    rows.append(dict(j,pinned=pinned,ran=ran,reasons=[(w,reason(b,answer(j)),b) for w,b in j["dec"]],answer=answer(j)))
for p in (True,False):
    s=[r for r in rows if r["pinned"]==p]
    print("PINNED" if p else "FREE","asked",len(s),"ran",sum(r["ran"] for r in s),"refusals",sum(len(r["reasons"]) for r in s),"jobs refused",sum(bool(r["reasons"]) and not r["ran"] for r in s),"other",sum(not r["ran"] and not r["reasons"] for r in s))
    for k,n in collections.Counter(x[1] for r in s for x in r["reasons"]).most_common(): print("   ",n,k)
w=collections.defaultdict(collections.Counter)
for r in rows:
    for x in r["reasons"]: w[x[0]][x[1]]+=1
for m in sorted(w): print(m,sum(w[m].values()),dict(w[m]))
json.dump(rows,open(sys.argv[1].replace("jobs","rows"),"w"))
