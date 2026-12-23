#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared worktree change detection tiers. It shares no code with `../🟦️.ts`: it reads the same language-agnostic fixture and re-derives the worktree-relative hint paths with `os.path` and `unicodedata`, the hint file splitting and the hook payload paths with `re` and `json`, and the nearest-rank percentiles with the third-party `numpy` (method `inverted_cdf`), the git blob ids with the third-party `git hash-object` (and `hashlib.sha1` where git is absent); the fixture is validated against the schema with the third-party `jsonschema` when it is installed.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch; the third-party libraries are found in the user site, so run it with `python3 -E`, not `-I`
Python 3.9 compatible (no match statements)."""
import hashlib,json,math,os,re,shutil,subprocess,sys,tempfile,unicodedata
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))
failures=[]

def set_gate_verdict(text, required):
    if text is None: return "veto" if required else "none"
    try: row = json.loads(text)
    except ValueError: return "veto"
    if not isinstance(row, dict) or len(row) != 5 or row.get("version") != 1 or not isinstance(row.get("id"), str) or not isinstance(row.get("reason"), str) or not isinstance(row.get("atMs"), int): return "veto"
    return "pass" if row.get("verdict") == "pass" else "veto"


def incoming_fate(differs, same, base, older):
    if not differs or same or base: return "apply"
    return "lost-apply" if older else "merge-or-hold"


def unproven_revert_is_stale(head, sha, known, row, mtime, resumed):
    if head is None or head == sha or not known: return False
    if resumed: return True
    return row is None or row["seenMs"] is None or mtime <= row["seenMs"]


def unpublished_edit_verdict(local, winner, winner_ms, mtime, first, now, bound):
    if local == winner or (winner_ms is not None and mtime <= winner_ms): return "none"
    return "report" if first is not None and now - first >= bound else "watch"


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

def publish_split(paths,cap):
    hot=[p for p in paths if not p.startswith(".git/objects/")]
    bulk=[p for p in paths if p.startswith(".git/objects/")]
    return hot+bulk[:cap],bulk[cap:]
for case in FIXTURE["publishSplits"]:
    take,rest=publish_split(case["paths"],case["cap"])
    check(take==case["take"] and rest==case["rest"],"publish split: "+case["name"])

def echo_verdict(record,sha,write,now,window,held):
    if record is None or sha!=record["replacedSha256"] or sha==record["appliedSha256"] or write>record["stampMs"]: return "publish"
    if now-record["atMs"]<window*1000: return "hold"
    return "restore" if held else "publish"
for case in FIXTURE["echoReverts"]:
    check(echo_verdict(case["record"],case["sha256"],case["writeMs"],case["nowMs"],case["windowSeconds"],case["held"])==case["verdict"],"echo revert: "+case["name"])

for case in FIXTURE["staleBases"]:
    stale=case["baseHlcMs"] is not None and case["mtimeMs"]+case["slackSeconds"]*1000<case["baseHlcMs"] and case["mtimeMs"]>=case["floorMilliseconds"]
    check(("stale" if stale else "publish")==case["verdict"],"stale base: "+case["name"])

for case in FIXTURE["staleContents"]:
    rank=lambda c:-1 if case["headSha256"]==c else (case["earlier"].index(c) if c in case["earlier"] else None)
    put=rank(case["sha256"])
    pred=case["earlier"].index(case["predecessor"]) if case["predecessor"] in case["earlier"] else None
    stale=case["sha256"]!=case["predecessor"] and put is not None and put<(len(case["earlier"]) if pred is None else pred) and (case["base"] is None or case["base"]==case["predecessor"] or (case["base"] is not None and rank(case["base"]) is not None and rank(case["base"])<(len(case["earlier"]) if pred is None else pred)))
    check(("stale" if stale else "keep")==case["verdict"],"stale content: "+case["name"])

for case in FIXTURE["ringVerdicts"]:
    lim=case["ring"].index(case["head"]) if case["head"] in case["ring"] else len(case["ring"])
    old=lambda c:c in case["ring"] and case["ring"].index(c)<lim
    held=case["sha256"]!=case["head"] and old(case["sha256"]) and (case["base"] is None or (case["base"]!=case["head"] and old(case["base"])))
    check(("hold" if held else "apply")==case["verdict"],"ring: "+case["name"])

for case in FIXTURE["keptClashes"]:
    if case["applied"]=="same": verdict="unchanged"
    elif case["applied"]=="differs" and case["known"]=="ahead": verdict="replay"
    elif case["applied"]=="differs" and case["known"]=="behind": verdict="burst" if case["burst"] else "on-top"
    elif case["merge"]=="clean": verdict="merge"
    else: verdict="head-stays" if case["applied"]=="none" and case["older"] and case["olderPolicy"]=="head-stays" else "on-top"
    check(verdict==case["verdict"],"kept clash: "+case["name"])

POLICY=SCHEMA["definitions"]["KeptClashPolicy"]["const"]
for case in FIXTURE["keptBursts"]:
    stamps=case["stampsMs"];window=POLICY["burstWindowSeconds"]*1000
    eligible=[any(anchor<=stamp<=anchor+window and sum(1 for other in stamps if anchor<=other<=anchor+window)>=POLICY["burstFiles"] for anchor in stamps) for stamp in stamps]
    held=[False]*len(stamps)
    seen=set()
    for start in range(len(stamps)):
        if not eligible[start] or start in seen: continue
        chain={start};grow=True
        while grow:
            grow=False
            for other in range(len(stamps)):
                if eligible[other] and other not in chain and any(abs(stamps[other]-stamps[member])<=window for member in chain): chain.add(other);grow=True
        seen|=chain
        if not all(case["reapplied"][member] for member in chain):
            for member in chain: held[member]=True
    own=case.get("own",[False]*len(stamps))
    held=[flag and not own[index] for index,flag in enumerate(held)]
    check(held==case["members"],"kept burst: "+case["name"])

for case in FIXTURE["putBases"]:
    if case["head"]=="none" or case["baseGiven"] or case["sameContent"]: verdict="keep"
    elif case["head"]=="put": verdict="head" if (case["keptRow"] or case["headOwn"]) else "hold"
    else: verdict="deleted" if case["sawDelete"] else "hold"
    check(verdict==case["verdict"],"put base: "+case["name"])

for case in FIXTURE["runContinuities"]:
    seen=case["seenMs"]
    check((seen is not None and seen>=case["watchingSinceMs"] and (case["jumpMs"] is None or seen>=case["jumpMs"]))==case["continuous"],"run continuity: "+case["name"])

for case in FIXTURE["keptReapplies"]:
    puts=sorted((row["hlc"],row["sha256"]) for row in case["journal"] if row["sha256"] is not None)
    answer=False
    if puts:
        own=[sha for hlc,sha in puts if hlc.split("-",2)[2]==case["origin"]]
        head=puts[-1][1]
        older=[sha for hlc,sha in puts if sha!=head]
        answer=(bool(own) and own[-1]==case["sha256"]) or (case["mode"]=="own-or-previous" and bool(older) and older[-1]==case["sha256"])
    check(answer==case["reapplied"],"kept reapply: "+case["name"])
check(POLICY["reapplyMode"]=="own-only","reapply policy is own-only")

for case in FIXTURE["replays"]:
    if case["base"] is not None: verdict="publish"
    elif case["git"]=="unchecked": verdict="retry"
    elif case["head"]=="other": verdict="publish"
    elif case["head"]=="unreadable": verdict="publish" if case["git"] in("unknown","no-git") else "retry"
    else: verdict={"known":"replay","error":"retry"}.get(case["git"],"publish")
    check(verdict==case["verdict"],"replay: "+case["name"])

for case in FIXTURE["keptEdits"]:
    run=case["firstSeenMs"]
    if case["sameContent"]: verdict="adopt"
    elif case["headOrigin"]==case["origin"]: verdict="publish"
    else: verdict="hold" if case["mtimeMs"]>=1775575189000 and case["mtimeMs"]+120*1000<min(case["headMs"],run if run is not None else float("inf")) else "publish"
    check(verdict==case["verdict"],"kept edit: "+case["name"])

for case in FIXTURE["fileBeforeApplies"]:
    row=case["rowMtimeMs"]
    before=(row is not None and row>0 and case["mtimeMs"]<row) or (case["headOrigin"]!=case["origin"] and case["mtimeMs"]<case["headMs"])
    check(before==case["verdict"],"file before apply: "+case["name"])

for case in FIXTURE["contentFirstSeen"]:
    hits=[event["hlc"] for event in case["journal"] if event["sha256"]==case["sha256"]]
    start=min(hits) if hits else None
    check(start==case["start"],"content run start: "+case["name"])
    ms=lambda h:int(h.split("-")[0])
    moment=min(ms(start) if start else float("inf"),ms(case["baseHlc"]))
    stale=case["mtimeMs"]+120*1000<moment and case["mtimeMs"]>=1775575189000
    check(("stale" if stale else "publish")==case["verdict"],"content run verdict: "+case["name"])

for case in FIXTURE["publishBases"]:
    head,base,sha=case["head"],case["base"],case["sha256"]
    if head is None or sha==head: verdict="publish"
    elif sha in case["earlier"] and (base!=head or not case["headApplied"] or case["fileBeforeHead"]): verdict="old-file"
    elif base==head and case["headApplied"]: verdict="publish"
    else: verdict="merge" if base is not None and case["merge"]=="clean" else "hold"
    check(verdict==case["verdict"],"publish base: "+case["name"])

for case in FIXTURE["blindPuts"]:
    newest=max(case["journal"],key=lambda event:event["hlc"],default=None)
    if newest is None or newest["sha256"] is None: verdict="publish"
    elif newest["sha256"]==case["sha256"]: verdict="adopt" if case["executable"] is None or "executable" not in newest or newest["executable"]==case["executable"] else "publish"
    else: verdict="stale" if case["base"] is None and any(event["hlc"]<newest["hlc"] and event["sha256"]==case["sha256"] for event in case["journal"]) else "publish"
    check(verdict==case["verdict"],"blind put: "+case["name"])

for case in FIXTURE["staleWriters"]:
    ring,head,base=case["ring"],case["head"],case["base"]
    cut=ring.index(head) if head in ring else len(ring)
    superseded=base is not None and base!=head and base in ring[:cut]
    check(("hold" if case["sha256"]!=head and superseded and case["headAgeSeconds"]>=case["graceSeconds"] else "apply")==case["verdict"],"stale writer: "+case["name"])
GIT=shutil.which("git")
for case in FIXTURE["gitBlobs"]:
    data=case["text"].encode("utf8")
    check(hashlib.sha1(b"blob %d\0"%len(data)+data).hexdigest()==case["blob"],"git blob sha1: "+case["name"])
    if GIT is not None:
        named=subprocess.run([GIT,"-c","core.fsmonitor=false","hash-object","--no-filters","--stdin"],input=data,capture_output=True,check=True).stdout.decode().strip()
        check(named==case["blob"],"git blob hash-object: "+case["name"])
for case in FIXTURE["ancestorPuts"]:
    committed=case["blob"] in set(case["ancestors"])
    held=committed and case["sha256"]!=case["head"] and case["base"]!=case["head"] and not case["reassert"]
    check(("hold" if held else "apply")==case["verdict"],"ancestry: "+case["name"])
policy=SCHEMA["definitions"]["AncestryPolicy"]["const"]
check(policy["enabled"] is True and policy["maxCommits"]>0 and policy["paths"]>0 and len(policy["refs"])>0,"ancestry policy")
for case in FIXTURE["rejudgeVerdicts"]:
    later=sorted(item["hlc"] for item in case["candidates"] if item["present"] and item["hlc"]>case["headHlc"])
    got=("keep",None) if case["headPresent"] else ("wait",None) if case["waitedMs"]<SCHEMA["definitions"]["RejudgePolicy"]["const"]["waitMilliseconds"] else (("adopt",later[-1]) if later else ("lost",None))
    check(got==(case["verdict"],case["adopt"]),"rejudge: "+case["name"])
for case in FIXTURE["absentHeads"]:
    got="ignore" if case["operation"]!="put" else "held" if not case["admitted"] else "materialise" if case["blobPresent"] else "finding"
    check(got==case["verdict"],"absent head: "+case["name"])
for case in FIXTURE["releaseVerdicts"]:
    ring=case["ring"];head=case["head"]
    limit=len(ring) if head is None or head not in ring else ring.index(head)
    older=lambda c:c in ring and ring.index(c)<limit
    hold=head is not None and not ((case["base"]==head or (case["chain"] and case["base"] is not None)) and case["sha256"]!=head and not older(case["sha256"]))
    check(("hold" if hold else "release")==case["verdict"],"release: "+case["name"])
for case in FIXTURE["heldBatches"]:
    head=dict(case["heads"]);got=[]
    for event in case["events"]:
        path=event["path"]
        if event["operation"]!="put" or event["sha256"] is None or path.startswith(".git/") or path==".cache/f" or path.startswith(".cache/f/"):
            got.append(False);continue
        now=head.get(path)
        released=now is None or (event["base"]==now and event["sha256"]!=now)
        if released: head[path]=event["sha256"]
        got.append(released)
    check(got==case["released"],"held batch: "+case["name"])
for case in FIXTURE["driftAuditStarves"]:
    got="run" if case["lastMs"] is None or case["nowMs"]>=case["lastMs"]+case["starveSeconds"]*1000 else "wait"
    check(got==case["verdict"],"drift audit starve: "+case["name"])
check(SCHEMA["definitions"]["DriftAuditPolicy"]["const"]["starveSeconds"]==60,"drift audit starve bound")
for case in FIXTURE["rebaselineVerdicts"]:
    if not case["active"]:
        got="publish"
    elif not case["caughtUp"]:
        got="hold"
    else:
        got="publish" if case["same"] else "restore"
    check(got==case["verdict"],"rebaseline: "+case["name"])
POLICY=FIXTURE["setLimits"]
def guard(c):
    local,applied,base,inc=c["local"],c["applied"],c["base"],c["incoming"]
    if local==inc: return "same"
    if local is None and applied is None: return "apply"
    if local is None: return "set-back" if c["staleTree"] else "local-deleted"
    if local==applied: return "stale-base" if c["relation"]=="ahead" else "apply"
    if local==base or c["published"]: return "apply"
    return "set-back" if c["staleTree"] else "diverged"
def gate(c):
    check(c["missing"]+c["ready"]+c["conflicts"]+c["superseded"]+c["foreign"]==c["size"],"set sum: "+c["name"])
    if c["size"]-c["superseded"]-c["foreign"]<=0 or c["hlcAgeSeconds"]>POLICY["horizonSeconds"]: return "release"
    if c["conflicts"]: return "conflict"
    if c["missing"]: return "abandon" if c["ageSeconds"]>=POLICY["abandonSeconds"] else "escalate" if c["ageSeconds"]>=POLICY["waitSeconds"] else "wait"
    return "veto" if c["vetoed"] else "apply"
def plan(c):
    members,odd=[],[]
    for f in c["files"]: (odd if f["path"].startswith((".git/",".cache/")) or f["bytes"]>POLICY["maxBytes"] else members).append(f)
    if len(members)>POLICY["maxMembers"]: return [],sorted(f["path"] for f in c["files"])
    members.sort(key=lambda f:f["path"]);chunks=[[]];used=0
    for f in members:
        if chunks[-1] and (len(chunks[-1])==POLICY["maxMembers"] or used+f["bytes"]>POLICY["maxBytes"]): chunks.append([]);used=0
        chunks[-1].append(f);used+=f["bytes"]
    return [[f["path"] for f in k] for k in chunks if len(k)>=POLICY["minMembers"]],sorted([f["path"] for f in odd]+[f["path"] for k in chunks if len(k)<POLICY["minMembers"] for f in k])
def relation(c):
    chain,applied,base=c["chain"],c["applied"],c["base"]
    if applied==base: return "same"
    if applied is None: return "behind"
    if base is None: return "behind"
    if applied not in chain: return "behind"
    if base not in chain: return "behind"
    return "ahead" if chain.index(applied)>chain.index(base) else "behind"
for case in FIXTURE["setGateRecords"]: check(set_gate_verdict(case["text"], case["required"])==case["verdict"],"set gate: "+case["name"])
for case in FIXTURE["incomingFates"]: check(incoming_fate(case["differs"], case["same"], case["base"], case["older"])==case["fate"],"incoming fate: "+case["name"])
for case in FIXTURE["unprovenReverts"]: check(unproven_revert_is_stale(case["head"], case["sha256"], case["known"], case["row"], case["fileMtimeMs"], case["resumed"])==case["stale"],"unproven revert: "+case["name"])
for case in FIXTURE["unpublishedEdits"]: check(unpublished_edit_verdict(case["local"], case["winner"], case["winnerMs"], case["localMtimeMs"], case["firstSeenMs"], case["nowMs"], case["boundMs"])==case["verdict"],"unpublished edit: "+case["name"])
for case in FIXTURE["lineageRelations"]: check(relation(case)==case["relation"],"lineage relation: "+case["name"])
for case in FIXTURE["baseGuards"]: check(guard(case)==case["verdict"],"base guard: "+case["name"])
for case in FIXTURE["setVerdicts"]: check(gate(case)==case["verdict"],"set verdict: "+case["name"])
for case in FIXTURE["setPlans"]: check(list(plan(case))==[case["sets"],case["unmarked"]],"set plan: "+case["name"])
for case in FIXTURE["rebaselineEdits"]:
    marker,mtime,row,head=case["markerAtMs"],case["mtimeMs"],case["applied"],case["headHlc"]
    after_marker=marker is not None and mtime-marker>=0
    window=None if row is None or row["mtimeMs"]<=0 or row["hlc"]!=head else row["mtimeMs"]+1
    fast_forward=window is not None and mtime>window
    unpublished=not case["published"] and (head is None or int(mtime)>int(head.split("-")[0]))
    check(("kept" if after_marker or fast_forward or unpublished else "set-back")==case["verdict"],"rebaseline edit: "+case["name"])
for case in FIXTURE["registerLagVerdicts"]:
    live,files,queue=case["manifestLive"],case["files"],case["queue"]
    got="ok" if live<1000 or queue*10000>live*100 else ("lagging" if files*10000<live*9000 else "ok")
    check(got==case["verdict"],"register lag: "+case["name"])
for case in FIXTURE["driftAudits"]:
    if case["same"]: got="match"
    elif case["pending"]: got="pending"
    elif case["held"]: got="held"
    elif case["ageSeconds"]<case["quietSeconds"]: got="recent"
    else: got="drift"
    check(got==case["verdict"],"drift audit: "+case["name"])
for case in FIXTURE["driftAuditDues"]:
    started=case["startedMs"]
    got="run" if case["running"] or started is None or case["nowMs"]>=started+case["cycleSeconds"]*1000 else "wait"
    check(got==case["verdict"],"drift audit cadence: "+case["name"])
for case in FIXTURE["staleHoldReleases"]:
    got="release" if case["rebaselining"] or case["ageSeconds"]>=case["releaseSeconds"] else "keep"
    check(got==case["verdict"],"stale hold release: "+case["name"])
for case in FIXTURE["publishGrounds"]:
    policy=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]["PublishGroundPolicy"]["const"]
    expected=max(0,case["manifestRows"]+case["missing"]-case["extra"])
    if not case["sealed"]: got="unsealed"
    elif case["basis"]!="journal": got="basis"
    elif expected<policy["minimumTracked"]: got="ok"
    else: got="register" if case["files"]*10000<expected*policy["survivorBasisPoints"] else "ok"
    check(got==case["reason"],"publish ground: "+case["name"])
for case in FIXTURE["liftResyncVerdicts"]:
    record=case["record"]
    got="resync" if record is not None and not record["retired"] and (case["done"] is None or record["hlc"]>case["done"]) else "none"
    check(got==case["verdict"],"lift resync: "+case["name"])
for case in FIXTURE["jumpVerdicts"]:
    left=case["jumpMs"] is not None and case["mtimeMs"]<case["jumpMs"]
    check(("leftover" if left else "publish")==case["verdict"],"jump: "+case["name"])

def publish_gate(observation,floor,was_held=False,fallback=False):
    if observation["state"]=="unreadable": return (not was_held,"unreadable")
    if observation["state"]=="missing": return (not fallback,"missing")
    if (observation.get("level") or 0)>=floor: return (True,"ok")
    return (False,"below")
for case in FIXTURE["publishGates"]:
    check(publish_gate(case["observation"],case["floor"],case.get("wasHeld",False),case.get("fallback",False))==(case["admit"],case["reason"]),"publish gate: "+case["name"])

def retired_put(retirement,hlc,had_head):
    if retirement is None or not retirement["retired"] or hlc<=retirement["hlc"]: return (True,"ok")
    return (False,"retired") if had_head else (True,"new-path")
for case in FIXTURE["retiredPuts"]:
    check(retired_put(case["retirement"],case["hlc"],case["pathHadHead"])==(case["admit"],case["reason"]),"retired put: "+case["name"])

def held_put(held_hlc,held_sha,head):
    return "reassert" if head is not None and head["hlc"]<held_hlc and head["sha256"]!=held_sha else "settled"
def held_fast_forward(base,head_at_hold):
    return base is not None and base==head_at_hold
for case in FIXTURE["heldPuts"]:
    check(held_put(case["heldHlc"],case["heldSha256"],case["head"])==case["verdict"],"held put verdict: "+case["name"])
    check(held_fast_forward(case["base"],case["headAtHold"])==case["fastForward"],"held fast-forward: "+case["name"])
def probation_put(retirement,now,hlc,head,sha,base,base_held,guarded=False):
    until=None if retirement is None else retirement["probationUntilMs"]
    if retirement is None or retirement["retired"] or until is None or now>=until or hlc<=retirement["hlc"] or head is None or head==sha or head==base or base_held or guarded and base is not None: return (True,"ok")
    return (False,"probation")
for case in FIXTURE["probationPuts"]:
    check(probation_put(case["retirement"],case["nowMs"],case["hlc"],case["head"],case["sha256"],case["base"],case["baseHeld"],case.get("guarded",False))==(case["admit"],case["reason"]),"probation put: "+case["name"])

DEFINITIONS=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))["definitions"]
POLICY=DEFINITIONS["RetirementPolicy"]["const"]
FLOOR=DEFINITIONS["PublishFloorPolicy"]["const"]["minimumPublishCode"]
def retirement_watch(record,attestation,head,now):
    if not record["retired"]: return ("keep","not-retired")
    if not record["autoLift"] and not record.get("breach",False): return ("keep","no-auto-lift")
    if now-record["wallMs"]<POLICY["minimumRetiredMilliseconds" if record["autoLift"] else "struckMinimumRetiredMilliseconds"]: return ("keep","cooldown")
    if attestation is None: return ("keep","no-attestation")
    if now-attestation["wallMs"]>POLICY["attestationBeatMilliseconds"]*POLICY["attestationFreshBeats"]: return ("keep","attest-age")
    if attestation["publishCode"] is None or attestation["publishCode"]<FLOOR: return ("keep","publish-code")
    if attestation["incoming"] is None or attestation["incoming"]>POLICY["incomingAtMost"]: return ("keep","incoming")
    if attestation["sync"] is not True: return ("keep","sync")
    if attestation["expected"] is None or head["expected"] is None or abs(attestation["expected"]-head["expected"])*100>head["expected"]*POLICY["filesOffHeadPercent"]: return ("keep","files-off-head")
    if attestation["daemonDigest"] is None or attestation["daemonDigest"]!=head["daemonDigest"]: return ("keep","daemon")
    if attestation["stage"] is None or attestation["stage"] in POLICY["catchUpStages"]: return ("keep","catching-up")
    return ("lift","ok")
def breach_authority(retired,sync_complete):
    if retired: return (False,"retired")
    return (False,"unsynced") if not sync_complete else (True,"ok")
for case in FIXTURE["breachAuthority"]:
    check(breach_authority(case["retired"],case["syncComplete"])==(case["authority"],case["reason"]),"breach authority: "+case["name"])
for case in FIXTURE["retirementWatch"]:
    check(retirement_watch(case["record"],case["attestation"],case["head"],case["nowMs"])==(case["expect"],case["reason"]),"retirement watch: "+case["name"])

def new_path_put(held,head,tombstone):
    if not held: return (True,"ok")
    return (False,"held") if head or tombstone else (True,"new-path")
for case in FIXTURE["newPathPuts"]:
    check(new_path_put(case["held"],case["head"],case["tombstone"])==(case["publish"],case["reason"]),"new path put: "+case["name"])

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

PROGRAM=SCHEMA["definitions"]["EventDaemonPolicy"]["const"]["program"]
def daemon_generation(listing):
    import time
    best=None
    for line in listing.split("\n"):
        words=line.split()
        if len(words)<7 or not words[0].isdigit() or os.path.basename(" ".join(words[6:]))!=PROGRAM: continue
        try: started=time.strptime(" ".join(words[1:6]),"%a %b %d %H:%M:%S %Y")
        except ValueError: continue
        if best is None or int(words[0])<best[0]: best=(int(words[0]),started)
    return best
for case in FIXTURE["eventDaemons"]:
    known=None
    for index,step in enumerate(case["steps"]):
        seen=daemon_generation(step["listing"])
        restarted=seen is not None and known is not None and seen!=known
        if seen is not None: known=seen
        check(((known[0] if known else None),restarted)==(step["pid"],step["restarted"]),"event daemon %s step %d"%(case["name"],index))

for message in failures: print("MISMATCH",message)
total=len(FIXTURE["keptClashes"])+len(FIXTURE["keptBursts"])+len(FIXTURE["keptReapplies"])+len(FIXTURE["runContinuities"])+len(FIXTURE["putBases"])+len(FIXTURE["replays"])+len(FIXTURE["keptEdits"])+len(FIXTURE["fileBeforeApplies"])+len(FIXTURE["contentFirstSeen"])+len(FIXTURE["publishBases"])+len(FIXTURE["blindPuts"])+len(FIXTURE["staleWriters"])+len(FIXTURE["paths"])+len(FIXTURE["hints"])+len(FIXTURE["hooks"])+len(FIXTURE["percentiles"])+len(FIXTURE["delays"])+len(FIXTURE["latencies"])+len(FIXTURE["hotSets"])+len(FIXTURE["heldPuts"])+len(FIXTURE["publishGates"])+len(FIXTURE["tierClocks"])+len(FIXTURE["scanOrders"])+len(FIXTURE["cursorTexts"])+len(FIXTURE["recentDirectories"])+len(FIXTURE["eventSources"])+len(FIXTURE["eventDaemons"])+len(FIXTURE["echoReverts"])+len(FIXTURE["gitBlobs"])+len(FIXTURE["ancestorPuts"])+len(FIXTURE["baseGuards"])+len(FIXTURE["setVerdicts"])+len(FIXTURE["setPlans"])+len(FIXTURE["lineageRelations"])+len(FIXTURE["incomingFates"])+len(FIXTURE["unprovenReverts"])+len(FIXTURE["unpublishedEdits"])+len(FIXTURE["setGateRecords"])
print("%d vectors, %d mismatches"%(total,len(failures)))
sys.exit(1 if failures else 0)
