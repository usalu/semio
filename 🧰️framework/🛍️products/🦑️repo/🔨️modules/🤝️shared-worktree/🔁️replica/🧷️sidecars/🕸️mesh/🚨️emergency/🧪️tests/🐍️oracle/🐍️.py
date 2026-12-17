"""🐍️ Independent oracle of the emergency tier of the disk collector: plays the language-agnostic fixture (plan, holders, leases, resource scan, cache verdict, sibling name, lease file name) with the Python standard library only and prints one mismatch per line.
@see ../🧫️fixtures/🔣️.json
"""
import hashlib,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
bad=[]

def under(path,root): return path==root or path.startswith(root+"/")

def plan(case):
    free=case["free"]
    if free is None or free>=case["floorBytes"]: return {"active":False,"items":[],"projected":free}
    projected=free;out=[]
    for it in sorted(case["items"],key=lambda i:(-i["bytes"],i["id"])):
        def row(action,reason,imm=False): out.append({"id":it["id"],"action":action,"reason":reason,"immediate":imm})
        if not it["exists"]: row("skip","absent")
        elif it["holders"] is None: row("keep","holders-unknown")
        elif len(it["holders"])>0 and not (case.get("critical") and it.get("cancellable") is True): row("keep","foreign" if case.get("critical") and it.get("cancellable") is False else "held")
        elif it["leased"] is None: row("keep","leases-unknown")
        elif it["leased"]: row("keep","leased")
        elif projected>=case["targetBytes"]: row("skip","not-needed")
        else:
            imm=not it["mounted"]
            row("retain" if it["kind"]=="partition" else "release" if it["kind"]=="retained" and it["mounted"] else "empty","taken" if imm else "mounted",imm)
            if len(it["holders"])>0: out[-1]["cancel"]=True
            if imm: projected+=it["bytes"]
    return {"active":True,"items":out,"projected":projected}

for case in F["plans"]:
    got=plan(case)
    if got!=case["expect"]: bad.append("plan: "+case["name"])

def rows(case):
    pid=None;fd="";out=[]
    for line in case["text"].split("\n"):
        if re.fullmatch(r"p\d+",line): pid=int(line[1:]);fd="";cmd=""
        elif line.startswith("c"): cmd=line[1:]
        elif line.startswith("f"): fd=line[1:]
        elif line.startswith("n") and pid is not None and pid not in case["self"] and any(under(line[1:],r) for r in case["roots"]): out.append((pid,cmd,fd))
    return out

def holders(case): return sorted({p for p,c,fd in rows(case) if fd!="cwd"})

def cwd_only(case):
    block=set(holders(case))
    return sorted({f"{p} {c}" for p,c,fd in rows(case) if fd=="cwd" and p not in block})

for case in F["cwdOnly"]:
    if cwd_only(case)!=case["expect"]: bad.append("cwd-only: "+case["name"])

for case in F["holders"]:
    if holders(case)!=case["expect"]: bad.append("holders: "+case["name"])

PREFIX="native-fixed-image:"
for case in F["leases"]:
    live=any(h.startswith(PREFIX) and any(under(h[len(PREFIX):],d) for d in case["dirs"]) for h in case["held"]) or any(q==PREFIX+d for q in case["queued"] for d in case["dirs"])
    if live!=case["expect"]: bad.append("lease: "+case["name"])

for case in F["resources"]:
    found=[];text=case["text"];at=text.find(case["prefix"])
    while at>=0:
        end=at+len(case["prefix"])
        while end<len(text) and ord(text[end])>=32 and ord(text[end])!=127: end+=1
        found.append(text[at:end]);at=text.find(case["prefix"],end)
    if found!=case["expect"]: bad.append("resource: "+case["name"])

P=F["cachePolicy"]
for case in F["caches"]:
    if case["ageMs"]>=case["normalAgeMs"]: got="aged"
    elif case["active"] and case["ageMs"]>=P["worktreeCacheAgeMilliseconds"] and case["bytes"]>=P["worktreeCacheMinimumBytes"]: got="emergency"
    else: got="kept"
    if got!=case["expect"]: bad.append("cache: "+case["name"])

for case in F["siblings"]:
    got=case["prefix"]+hashlib.sha256((case["directory"]+"\0"+case["stamp"]).encode()).hexdigest()[:case["characters"]]
    if got!=case["expect"]: bad.append("sibling: "+case["directory"])

for case in F["leaseNames"]:
    if hashlib.sha256(case["resource"].encode()).hexdigest()+".sqlite"!=case["expect"]: bad.append("lease name: "+case["resource"])

def classify(case,pid,self):
    crit=case["critical"];ws=re.escape(case["workspace"]);table={r["pid"]:r for r in case["table"]}
    build=lambda lst:[re.compile(s.replace("<workspace>",ws)) for s in lst]
    roots=build(crit["roots"]);ids=build(crit["identities"]);never=build(crit["never"]+crit["foreign"])
    chain=[];at=table.get(pid)
    while at is not None and at["pid"]>1 and len(chain)<256 and at["pid"] not in [c["pid"] for c in chain]:
        chain.append(at);at=table.get(at["parent"])
    if not chain: return "unknown"
    if any(c["pid"] in self for c in chain): return "protected"
    if any(p.search(c["command"]) for c in chain for p in never): return "foreign"
    return "repo" if any(p.search(c["command"]) for c in chain for p in roots) or any(p.search(chain[0]["command"]) for p in ids) else "foreign"

for c in F["classify"]["cases"]:
    if classify(F["classify"],c["pid"],c["self"])!=c["expect"]: bad.append("classify: "+c["name"])

for c in F["criticalFloors"]:
    v=c["volumeBytes"];got=c["maximumBytes"] if v is None else min(c["maximumBytes"],v*c["volumeBasisPoints"]//10000)
    if got!=c["expect"]: bad.append("critical floor: "+c["name"])

for line in bad: print(line)
sys.exit(1 if bad else 0)
