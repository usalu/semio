#!/usr/bin/env python3
"""🐍️ Independent oracle of the fleet status aggregation. It shares no code with `../🟦️.ts`: it reads only the closed schema (policy and EN+DE texts) and the lease ETA policy, takes facts as JSON and produces the report as JSON.
usage: 🐍️.py summarize <facts.json> <en|de>            print the report of one facts file
       🐍️.py generate <seed> <count>                    print `count` JSON lines {id, language, facts, report} of seeded random facts
Python 3.9 compatible (no match statements)."""
import json,os,random,statistics,sys
HERE=os.path.dirname(os.path.abspath(__file__))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))
STANDING=json.load(open(os.path.join(HERE,*([".."]*7),"🔨️modules","🏃️process","🔒️leases","📈️standing","🧬️schema","🔣️.json"),encoding="utf8"))
TARGETS=json.load(open(os.path.join(HERE,"..","..","🚧️limits","🕳️missing-targets","🔣️.json"),encoding="utf8"))["limits"]
POLICY=SCHEMA["definitions"]["Policy"]["const"];MESSAGES=SCHEMA["definitions"]["Messages"]["const"];ETA=STANDING["definitions"]["Policy"]["const"]["eta"]
INF=float("inf")

def fill(template,values):
    out=template
    for key,value in values.items(): out=out.replace("{"+key+"}",str(value))
    return out
def text(language,key,values=None): return fill(MESSAGES[key][language],values or {})
def duration(language,seconds):
    if seconds<120: return text(language,"unit.s",{"n":seconds})
    if seconds<7200: return text(language,"unit.min",{"n":int(seconds/60+0.5)})
    tenths=int(seconds/360+0.5);return text(language,"unit.h",{"n":"%d.%d"%(tenths//10,tenths%10)})
def gib(value):
    tenths=(value*10+2**29)//2**30;return "%d.%d"%(tenths//10,tenths%10)
def disk_bytes(n):
    value, unit = n, 0
    while value >= 1024 and unit < 4: value, unit = value / 1024, unit + 1
    shown = n if unit == 0 else int(value * 100 + 0.5) / 100
    return "%s %s" % ("%d" % shown if shown == int(shown) else repr(shown), ("B", "KiB", "MiB", "GiB", "TiB")[unit])
def disk_level(d):
    if not d: return "unknown"
    if d["ageSeconds"] > POLICY["findings"]["workerDiskStaleSeconds"]: return "stale"
    if d["freeBytes"] < POLICY["findings"]["workerDiskCriticalBytes"]: return "critical"
    return "low" if d["freeBytes"] < POLICY["findings"]["workerDiskLowBytes"] else "ok"
def short(resource):
    limit=POLICY["runs"]["resourceCharacters"]
    return resource if len(resource)<=limit else "…"+resource[-(limit-1):]
def median_seconds(durations):
    rows=[x for x in (durations or [])][-ETA["maximumSamples"]:]
    if len(rows)<ETA["minimumSamples"]: return None
    return int(statistics.median(sorted(rows))/1000+0.5)
def offline_cause(w,m): return "consent" if w.get("access") else "memory" if m and not m["absent"] and (m["level"]=="danger" or m["hold"] is True) else "down"
def starts(text_,prefixes): return any(text_.startswith(p) for p in prefixes)

def lease_estimates(facts):
    out={};leases=facts.get("leases")
    if not leases: return out
    by={}
    for w in leases["waiters"]: by.setdefault(w["resource"],[]).append(w)
    for resource,ws in by.items():
        times=[(h.get("standing") or {}).get("etaMinutes") for h in leases["holders"] if h["resource"]==resource]
        if not times: remaining=0
        elif any(t is None for t in times): remaining=None
        else: remaining=max(t*60 for t in times)
        ordered=sorted(ws,key=lambda w:(w["position"] if "position" in w else INF,-w["waitedSeconds"],w["pid"]))
        ahead=0
        for w in ordered:
            if not w["blockers"]: out[(w["pid"],resource)]=0
            elif remaining is None or ahead is None: out[(w["pid"],resource)]=None
            else: out[(w["pid"],resource)]=remaining+ahead
            service=median_seconds(facts.get("history",{}).get(w["historyKey"])) if "historyKey" in w else None
            ahead=None if ahead is None or service is None else ahead+service
    return out

def capacity_estimates(facts):
    out={};cap=facts.get("capacity")
    if not cap: return out
    events=[]
    for g in cap["grants"]:
        typical=median_seconds(facts.get("activeMilliseconds",{}).get(g["operation"]))
        if typical is not None: events.append((max(0,typical-g["heldSeconds"]),g["reservedMegabytes"]))
    events.sort()
    free=cap["headroomMegabytes"];now=0;unknown=False
    for w in sorted(cap["waiters"],key=lambda w:(w["position"],w["id"])):
        if unknown: out[w["id"]]=None;continue
        need=min(w["needMegabytes"],cap["capacityMegabytes"]) if cap["capacityMegabytes"]>0 else w["needMegabytes"]
        while events and events[0][0]<=now: free+=events.pop(0)[1]
        while free<need and events:
            t,mb=events.pop(0);now=max(now,t);free+=mb
            while events and events[0][0]<=now: free+=events.pop(0)[1]
        if free<need: unknown=True;out[w["id"]]=None;continue
        out[w["id"]]=now;free-=need
        typical=median_seconds(facts.get("activeMilliseconds",{}).get(w["operation"]))
        if typical is not None: events.append((now+typical,need));events.sort()
    return out

def runs_of(facts,lw,cw):
    leases=facts.get("leases") or {"holders":[],"waiters":[],"cycles":[]};cap=facts.get("capacity") or {"grants":[],"waiters":[]}
    H,W,G,M=leases["holders"],leases["waiters"],cap["grants"],cap["waiters"]
    known=set(r["pid"] for r in H+W+G+M);parent={}
    for h in H:
        s=h.get("standing")
        if s is None or h["pid"] in parent: continue
        up=s.get("parentPid")
        if up is None and s.get("chain"): up=s["chain"][-1]
        if up is not None: parent[h["pid"]]=up
    def root(pid):
        at=pid
        for _ in range(POLICY["runs"]["parentWalk"]):
            up=parent.get(at)
            if up is None or up==at or up not in known: break
            at=up
        return at
    groups={}
    def group(pid):
        r=root(pid);return groups.setdefault(r,{"pids":set(),"H":[],"W":[],"G":[],"M":[]})
    for kind,rows in (("H",H),("W",W),("G",G),("M",M)):
        for r in rows:
            g=group(r["pid"]);g["pids"].add(r["pid"]);g[kind].append(r)
    sd=sorted([h["standing"] for h in H if h.get("standing") and "implementationDigest" in h["standing"] and "implementationAgeSeconds" in h["standing"]],key=lambda s:(s["implementationAgeSeconds"],s["implementationDigest"]))
    newest=sd[0]["implementationDigest"] if sd else None
    runs=[]
    for r,g in groups.items():
        def mine(rows): return sorted(rows,key=lambda x:(0 if x["pid"]==r else 1,x["pid"]))
        rows=mine(g["H"])+mine(g["W"])+mine(g["G"])+mine(g["M"])
        command=next((x["command"] for x in rows if x.get("command")),None);session=next((x["session"] for x in rows if x.get("session")),None);agent=next((x["agent"] for x in rows if x.get("agent")),None)
        grant=sorted(g["G"],key=lambda x:(-x["heldSeconds"],x["pid"]))[0] if g["G"] else None
        def horder(x): return (0 if x["mode"]=="exclusive" else 1,-x["heldSeconds"],x["pid"])
        standing_row=sorted([x for x in g["H"] if x.get("standing") is not None],key=horder)
        standing_row=standing_row[0] if standing_row else None
        detail_row=sorted([x for x in g["H"] if (x.get("standing") or {}).get("phase") is not None],key=horder)
        detail=detail_row[0]["standing"] if detail_row else None
        waits=[("lease",x["pid"],x["waitedSeconds"],short(x["resource"]),lw.get((x["pid"],x["resource"])),x.get("priority")) for x in g["W"]]+[("capacity",x["pid"],x["waitedSeconds"],x["operation"],cw.get(x["id"]),None) for x in g["M"]]
        waits.sort(key=lambda w:(-w[2],w[1],w[0]))
        ages=[x["heldSeconds"] for x in g["H"]]+[x["waitedSeconds"] for x in g["W"]]+[x["heldSeconds"] for x in g["G"]]+[x["waitedSeconds"] for x in g["M"]]
        obs=[x for x in g["G"] if x["observedMegabytes"] is not None]
        admitted=None if not g["G"] else sum(x["reservedMegabytes"] for x in g["G"]);observed=None if not obs else sum(x["observedMegabytes"] for x in obs)
        run={"pid":r,"pids":sorted(g["pids"]),"state":"running" if not waits else ("waiting" if len(g["H"])+len(g["G"])==0 else "blocked"),"ageSeconds":max(ages) if ages else 0}
        if agent is not None: run["agent"]=agent
        if session is not None: run["session"]=session
        if command is not None: run["command"]=command[:POLICY["runs"]["commandCharacters"]]
        if grant: run["operation"]=grant["operation"]
        phase=detail.get("phase") if detail else (grant.get("phase") if grant else None)
        if phase is not None: run["phase"]=phase
        if detail and "done" in detail: run["done"]=detail["done"]
        if detail and "total" in detail: run["total"]=detail["total"]
        chosen=(standing_row["standing"] if standing_row else None) or detail
        if chosen and "etaMinutes" in chosen: run["etaSeconds"]=chosen["etaMinutes"]*60
        if chosen and chosen.get("etaOverdue"): run["etaOverdue"]=True
        priority=(chosen or {}).get("priority")
        if priority is None: priority=next((w[5] for w in waits if w[5] is not None),None)
        if priority is not None: run["priority"]=priority
        if standing_row:
            s=standing_row["standing"];digest=s.get("implementationDigest")
            impl={"state":s["state"],"freshness":"unknown" if digest is None else ("current" if digest==newest else "older")}
            if digest is not None: impl["digest"]=digest[:POLICY["digestCharacters"]]
            if "implementationAgeSeconds" in s: impl["ageSeconds"]=s["implementationAgeSeconds"]
            run["implementation"]=impl
        run["memory"]={"admittedMegabytes":admitted,"observedMegabytes":observed,"deltaMegabytes":None if admitted is None or observed is None else observed-admitted,"jobs":sum(x["jobs"] for x in g["G"])}
        if waits: run["waitingFor"]={"kind":waits[0][0],"subject":waits[0][3],"waitedSeconds":waits[0][2],"estimatedWaitSeconds":waits[0][4]}
        ex={}
        for x in sorted([x for x in g["H"] if x["mode"]=="exclusive"],key=lambda x:(-x["heldSeconds"],x["resource"])):
            if x["resource"] not in ex: ex[x["resource"]]=short(x["resource"])
        run["exclusive"]=list(ex.values())[:POLICY["runs"]["exclusiveShown"]]
        if any(x.get("lent") is True for x in g["G"]): run["lent"]=True
        runs.append(run)
    order={"running":0,"blocked":1,"waiting":2}
    runs.sort(key=lambda x:(order[x["state"]],-x["ageSeconds"],x["pid"]))
    return runs

def natural_key(slot):
    import re
    m=re.match(r"^([a-z]*)(\d+)$",slot)
    return (0,m.group(1),int(m.group(2)),slot) if m else (1,"",0,slot)

def summarize(facts,language):
    lw=lease_estimates(facts);cw=capacity_estimates(facts);runs=runs_of(facts,lw,cw)
    leases=facts.get("leases");cap=facts.get("capacity");at=facts["atMs"]
    grants=cap["grants"] if cap else [];obs=[g for g in grants if g["observedMegabytes"] is not None]
    host=facts.get("host")
    memory={"totalMegabytes":host["totalMegabytes"] if host else 0,"availableMegabytes":host["availableMegabytes"] if host else 0,"floorMegabytes":cap["floorMegabytes"] if cap else 0,"spareMegabytes":cap["headroomMegabytes"] if cap else 0,"pressure":host["pressure"] if host else "normal","swapUsedMegabytes":host["swapUsedMegabytes"] if host else None,"load":host["load"] if host else None,"sampleAgeSeconds":host["ageSeconds"] if host else None,"cores":host["cores"] if host else None,"admittedMegabytes":sum(g["reservedMegabytes"] for g in grants),"observedMegabytes":sum(g["observedMegabytes"] for g in obs),"unobservedGrants":len(grants)-len(obs),"overReservedMegabytes":sum(max(0,g["reservedMegabytes"]-g["observedMegabytes"]) for g in obs),"underReservedMegabytes":sum(max(0,g["observedMegabytes"]-g["reservedMegabytes"]) for g in obs),"grants":len(grants),"waiters":len(cap["waiters"]) if cap else 0}
    if facts.get("memory") is not None: memory["warden"]=facts["memory"]["local"]
    by={}
    for w in (leases["waiters"] if leases else []): by.setdefault(w["resource"],[]).append(w)
    queues=[]
    for resource,ws in by.items():
        queues.append((-max(w["waitedSeconds"] for w in ws),resource,sorted(ws,key=lambda w:(w["position"] if "position" in w else INF,-w["waitedSeconds"],w["pid"]))))
    queues.sort(key=lambda q:(q[0],q[1]))
    listed=queues[:POLICY["queues"]["maximumLeaseQueues"]];lq=[]
    for _,resource,ws in listed:
        holders=sorted([h for h in leases["holders"] if h["resource"]==resource],key=lambda h:(-h["heldSeconds"],h["pid"]))
        hs=[]
        for h in holders:
            row={"pid":h["pid"],"mode":h["mode"],"heldSeconds":h["heldSeconds"],"etaSeconds":None if (h.get("standing") or {}).get("etaMinutes") is None else h["standing"]["etaMinutes"]*60}
            if h.get("standing") is not None: row["state"]=h["standing"]["state"]
            hs.append(row)
        wl=[]
        for w in ws:
            row={"pid":w["pid"],"mode":w["mode"],"position":w.get("position"),"waitedSeconds":w["waitedSeconds"],"estimatedWaitSeconds":lw.get((w["pid"],resource))}
            if "priority" in w: row["priority"]=w["priority"]
            wl.append(row)
        lq.append({"resource":short(resource),"class":ws[0]["class"],"holders":hs,"waiters":wl})
    H=leases["holders"] if leases else [];W=leases["waiters"] if leases else []
    g=POLICY["graph"]
    builders=sorted([h for h in H if h["mode"]=="exclusive" and starts(h["resource"],g["builderResources"])],key=lambda h:(-h["heldSeconds"],h["pid"]))
    waiting=sorted([w for w in W if starts(w["resource"],g["builderResources"]+g["claimResources"]+g["slotResources"])],key=lambda w:(-w["waitedSeconds"],w["pid"]))
    builder=None
    if builders:
        b=builders[0];s=b.get("standing") or {}
        builder={"pid":b["pid"],"heldSeconds":b["heldSeconds"],"state":s.get("state","unknown"),"etaSeconds":None if s.get("etaMinutes") is None else s["etaMinutes"]*60}
        for key in ("phase","done","total"):
            if key in s: builder[key]=s[key]
    graph={"builder":builder,"computers":len(set(h["pid"] for h in H if starts(h["resource"],g["claimResources"]))),"slots":len(set((h["pid"],h["resource"]) for h in H if starts(h["resource"],g["slotResources"]))),"waiting":len(set(w["pid"] for w in waiting)),"longestWaitSeconds":waiting[0]["waitedSeconds"] if waiting else 0,"estimatedWaitSeconds":lw.get((waiting[0]["pid"],waiting[0]["resource"])) if waiting else None}
    bz=facts.get("bazel") or {"slotPrefix":"","slots":[]};prefix=bz["slotPrefix"];holders={}
    for h in H:
        if prefix and h["resource"].startswith(prefix) and h["mode"]=="exclusive": holders[h["resource"][len(prefix):]]=h["pid"]
    servers=[]
    for s in sorted(bz["slots"],key=lambda s:natural_key(s["slot"])):
        row={"slot":s["slot"],"live":s["pid"] is not None,"held":s["slot"] in holders,"pid":s["pid"],"holderPid":holders.get(s["slot"]),"treeMegabytes":s["treeMegabytes"]}
        for key in ("key","usedAt","agent"):
            if key in s: row[key]=s[key]
        servers.append(row)
    st=facts.get("storage")
    images=[]
    for im in sorted(st["images"] if st else [],key=lambda im:im["id"]):
        row=dict(im);row["usedBasisPoints"]=None if im["usedBytes"] is None or im["capacityBytes"] is None or im["capacityBytes"]==0 else im["usedBytes"]*10000//im["capacityBytes"];images.append(row)
    sealed=[]
    for e in (facts.get("sealed") or {"entries":[]})["entries"]:
        row={"entry":e["entry"],"digest":e["digest"][:POLICY["digestCharacters"]],"files":e["files"],"bytes":e["bytes"],"promotedAtMs":e["promotedAtMs"],"ageSeconds":max(0,(at-e["promotedAtMs"])//1000),"fresh":e["fresh"],"changed":e["changed"]}
        if "blocked" in e: row["blocked"]=e["blocked"]
        if "last" in e: row["last"]=e["last"]
        sealed.append(row)
    sealed.sort(key=lambda r:r["entry"])
    gen=facts.get("generation");generation=None
    if gen:
        v=gen["verified"]
        generation={"number":gen["number"],"built":gen["built"],"owners":gen["owners"],"implementation":gen["implementation"][:POLICY["digestCharacters"]],"publishedAtMs":gen["publishedAtMs"],"ageSeconds":None if gen["publishedAtMs"] is None else max(0,(at-gen["publishedAtMs"])//1000),"verified":None if v is None else {"atMs":v["atMs"],"ageSeconds":max(0,(at-v["atMs"])//1000),"covered":v["covered"],"count":v["count"],"basisPoints":0 if v["count"]==0 else v["covered"]*10000//v["count"]}}
    findings=[]
    def say(id_,sev,subject,values): findings.append({"id":id_,"severity":sev,"subject":subject,"values":values,"text":text(language,"finding."+id_,values)})
    for c in (leases["cycles"] if leases else []): say("cycle","alert",c,{"subject":c})
    seen=set()
    for h in sorted(H,key=lambda h:(h["pid"],h["resource"])):
        s=h.get("standing");state=s["state"] if s else None;key=(h["pid"],state)
        if state in ("stuck","stale") and key not in seen:
            seen.add(key)
            if state=="stuck": say("holder-stuck","alert","pid %d"%h["pid"],{"pid":h["pid"],"resource":short(h["resource"]),"minutes":(s.get("silentSeconds",0)+30)//60})
            else: say("holder-stale","warn","pid %d"%h["pid"],{"pid":h["pid"],"resource":short(h["resource"]),"ids":", ".join(s.get("staleIds",[]))})
    if host and host["pressure"]!="normal": say("memory-pressure","alert" if host["pressure"]=="critical" else "warn","host",{"pressure":host["pressure"]})
    if host and host["ageSeconds"]>POLICY["findings"]["sampleStaleSeconds"]: say("sample-stale","warn","host",{"age":duration(language,host["ageSeconds"])})
    for g_ in sorted(grants,key=lambda g_:(g_["pid"],g_["id"])):
        if g_["observedMegabytes"] is not None and g_["reservedMegabytes"]>0 and g_["observedMegabytes"]*10000>g_["reservedMegabytes"]*POLICY["findings"]["underReservedBasisPoints"]: say("under-reserved","warn","pid %d"%g_["pid"],{"pid":g_["pid"],"observed":g_["observedMegabytes"],"reserved":g_["reservedMegabytes"]})
    for w in sorted(cap["waiters"] if cap else [],key=lambda w:w["position"]):
        if w["waitedSeconds"]>=POLICY["findings"]["capacityWaitSeconds"]: say("capacity-wait","warn","pid %d"%w["pid"],{"pid":w["pid"],"waited":duration(language,w["waitedSeconds"]),"operation":w["operation"],"need":w["needMegabytes"]})
    waited={}
    for w in W:
        k=(w["pid"],w["resource"])
        if w["waitedSeconds"]>=POLICY["findings"]["leaseWaitSeconds"] and (k not in waited or waited[k]["waitedSeconds"]<w["waitedSeconds"]): waited[k]=w
    for w in sorted(waited.values(),key=lambda w:(-w["waitedSeconds"],w["pid"])): say("lease-wait","warn","pid %d"%w["pid"],{"pid":w["pid"],"waited":duration(language,w["waitedSeconds"]),"resource":short(w["resource"])})
    if st:
        if st["hostFreeBytes"] is not None and st["hostFreeBytes"]<st["hostFreeFloorBytes"]: say("disk-low","alert","host",{"free":gib(st["hostFreeBytes"]),"floor":gib(st["hostFreeFloorBytes"])})
        if st["machine"]["overBytes"]>0: say("disk-over-budget","warn","machine",{"over":gib(st["machine"]["overBytes"])})
        for im in images:
            if im["usedBasisPoints"] is not None and im["usedBasisPoints"]>=POLICY["findings"]["imageFullBasisPoints"]: say("image-full","warn",im["id"],{"id":im["id"],"percent":im["usedBasisPoints"]//100})
    cf=facts.get("cas")
    if cf and "reserve" in cf and cf["lastCollection"]:
        cu,cc,cf_free,cf_res=cf["lastCollection"]["bytes"],cf["effectiveCapBytes"],cf["reserve"]["freeBytes"],cf["reserve"]["reserveBytes"];cm=cc*500//10000
        cs="over" if cu>cc or cf_free<cf_res else "near" if cu>=cc-cm or cf_free<cf_res+cm else "ok"
        ch=cf.get("holder")
        if cs!="ok": say("cas-over-cap" if cs=="over" else "cas-near-cap","alert" if cs=="over" else "warn","host-store",{"used":gib(cu),"cap":gib(cc),"free":gib(cf_free),"reserve":gib(cf_res),"holder":"?" if ch is None else ch["kind"]+" "+ch["label"],"holderSize":"?" if ch is None else gib(ch["bytes"])})
    for e in sealed:
        if "blocked" in e: say("sealed-blocked","alert",e["entry"],{"entry":e["entry"],"first":e["blocked"].get("first",str(e["blocked"]["rows"]))})
        elif e["fresh"] is False: say("sealed-drifted","info",e["entry"],{"entry":e["entry"],"changed":e["changed"]})
    for m in (facts.get("fleet") or {}).get("machines",[]):
        rt=facts.get("rates")
        recent=lambda i: ((rt or {}).get("origins",{}).get(m["origin"],{}).get(i) or [0])[0]
        window=duration(language,rt["windowsSeconds"][0]) if rt else duration(language,0)
        if recent("cache.skip.upload-expired-denied")>0: say("unit-cache-denied","alert",m["origin"],{"origin":m["origin"],"count":recent("cache.skip.upload-expired-denied"),"window":window})
        if recent("cache.skip.read-only")>0: say("unit-cache-read-only","warn",m["origin"],{"origin":m["origin"],"count":recent("cache.skip.read-only"),"window":window})
    for d in ((facts.get("fleet") or {}).get("keys") or {}).get("diffs",[]):
        if d["sameSource"]: say("unit-key-machine-dependent","warn",d["crate"],{"crate":d["crate"],"origins":",".join(d["origins"]),"components":",".join(d["differs"])})
    crash_groups={};heal_groups={};heal_failures=[];heal_window=duration(language,POLICY["readers"]["healWindowSeconds"])
    for w in (facts.get("workers") or {}).get("rows",[]):
        ages=[a for a in (w["recordAgeSeconds"],w["heartbeatAgeSeconds"]) if a is not None]
        values={"origin":w["origin"],"age":duration(language,min(ages) if ages else 0),"recorded":w["recorded"] if w["recorded"] is not None else "-","stage":w["stage"] if w["stage"] is not None else "-"}
        if w["liveness"]=="offline": say("worker-offline-"+offline_cause(w,((facts.get("memory") or {}).get("origins") or {}).get(w["origin"])),"alert" if (min(ages) if ages else INF)>=POLICY["findings"]["workerOfflineAlertSeconds"] else "warn",w["origin"],values)
        elif w["liveness"]=="silent" and not w.get("crashLoops"): say("worker-silent","warn",w["origin"],dict(values,age=duration(language,w["recordAgeSeconds"] or 0)))
        elif w["liveness"]=="absent" and (w["heartbeatAgeSeconds"] is None or w["heartbeatAgeSeconds"]>=facts["workers"]["offlineSeconds"]): say("worker-absent","info",w["origin"],{"origin":w["origin"]})
        d=w.get("disk");dl=disk_level(d)
        if dl in ("low","critical"): say("worker-disk-low","alert" if dl=="critical" else "warn",w["origin"],{"origin":w["origin"],"free":disk_bytes(d["freeBytes"]),"total":disk_bytes(d["totalBytes"]),"threshold":disk_bytes(POLICY["findings"]["workerDiskCriticalBytes"] if dl=="critical" else POLICY["findings"]["workerDiskLowBytes"]),"images":disk_bytes(d["imagesBytes"]),"tickets":disk_bytes(d["ticketOutputBytes"]),"largest":"-" if d["largest"] is None else "%s %s"%(d["largest"]["name"],disk_bytes(d["largest"]["bytes"]))})
        rf=sum(((facts.get("rates") or {}).get("origins",{}).get(w["origin"],{}).get(i) or [0])[0] for i in ("cache.refused.unauthorized","cache.refused.forbidden"))
        if rf>=POLICY["findings"]["workerCacheRefusedMinimum"]: say("worker-cache-refused-retired" if (w.get("tree") or {}).get("verdict")=="retired" else "worker-cache-refused","warn",w["origin"],{"origin":w["origin"],"refused":rf,"window":duration(language,facts["rates"]["windowsSeconds"][0])})
        for lp in (w.get("crashLoops") or []): crash_groups.setdefault((lp["role"],lp["refusal"]),[]).append(w["origin"])
        held=0;reasserted=0
        for hl in (w.get("heals") or []):
            if hl["action"] in POLICY["findings"]["heldActions"] or hl["action"] in POLICY["findings"]["reassertActions"]:
                if hl["outcome"]=="done":
                    if hl["action"] in POLICY["findings"]["heldActions"]: held+=hl["count"]
                    else: reasserted+=hl["count"]
                elif not any(o["action"]==hl["action"] and o["outcome"]=="done" and o["atMs"]>hl["atMs"] for o in w["heals"]): heal_failures.append((w["origin"],hl["action"],hl["count"],hl["reason"] if hl["reason"]!="" else "-"))
            elif hl["outcome"]=="done":
                g=heal_groups.setdefault(hl["action"],[0,False,[]]);g[0]+=hl["count"];g[1]=g[1] or hl["count"]>=POLICY["findings"]["healRepeatedMinimum"];g[2].append(w["origin"]+" x"+str(hl["count"]) if hl["count"]>1 else w["origin"])
            elif not any(o["action"]==hl["action"] and o["outcome"]=="done" and o["atMs"]>hl["atMs"] for o in w["heals"]):
                heal_failures.append((w["origin"],hl["action"],hl["count"],hl["reason"] if hl["reason"]!="" else "-"))
        if held>0: say("worker-publish-held","warn",w["origin"],{"origin":w["origin"],"count":held,"window":heal_window})
        rb=sum(hl["count"] for hl in (w.get("heals") or []) if hl["action"]=="rebaseline" and hl["outcome"]=="done")
        if reasserted>0: say("worker-stale-reassert-rebaselined" if rb>0 else "worker-stale-reassert","warn",w["origin"],dict({"origin":w["origin"],"count":reasserted,"window":heal_window},**({"rebaselines":rb} if rb>0 else {})))
        wh=[hl for hl in (w.get("heals") or []) if hl["action"] in POLICY["findings"]["wedgedActions"]]
        if wh:
            acts=sorted({hl["action"] for hl in wh},key=lambda x:[ord(c) for c in x])
            say("worker-replica-wedged","alert" if len(acts)>1 else "warn",w["origin"],{"origin":w["origin"],"actions":", ".join(acts),"attempts":sum(hl["count"] for hl in wh),"window":heal_window})
        h=w.get("hostName")
        if h and h["state"] in ("duplicate","named-as"): say("worker-host-name-"+h["state"],"warn",w["origin"],{"origin":w["origin"],"label":h["label"] if h["label"] is not None else "-","others":", ".join(h["others"])})
    for (role,refusal),origins in sorted(crash_groups.items(),key=lambda kv:([ord(c) for c in kv[0][0]],[ord(c) for c in kv[0][1]])):
        origins=sorted(origins,key=lambda x:[ord(c) for c in x]);shown=refusal if refusal!="" else "-"
        say("worker-sidecar-crashloop","alert",role+": "+shown,{"role":role,"refusal":shown,"count":len(origins),"origins":", ".join(origins),"fix":text(language,"workers.crashloop.fix.policy" if "policy" in refusal.lower() else "workers.crashloop.fix.other")})
    for action in sorted(heal_groups,key=lambda x:[ord(c) for c in x]):
        g=heal_groups[action]
        say("worker-auto-healed","warn" if g[1] else "info",action,{"action":action,"count":g[0],"origins":", ".join(sorted(g[2],key=lambda x:[ord(c) for c in x])),"window":heal_window})
    for o,a,c,rs in sorted(heal_failures,key=lambda t:([ord(c) for c in t[0]],[ord(c) for c in t[1]])):
        say("worker-heal-failed","alert",o+": "+a,{"origin":o,"action":a,"attempts":c,"reason":rs,"window":heal_window})
    rows=(facts.get("workers") or {}).get("rows",[]);gone=[w for w in rows if w["liveness"] in ("offline","silent")];here=len([w for w in rows if w["liveness"] in ("ready","working","idle")])
    if gone: say("workers-missing","alert" if any(w["liveness"]=="offline" and min([a for a in (w["recordAgeSeconds"],w["heartbeatAgeSeconds"]) if a is not None] or [INF])>=POLICY["findings"]["workerOfflineAlertSeconds"] for w in gone) else "warn","fleet",{"expected":len(gone)+here,"present":here,"missing":", ".join(sorted(w["origin"] for w in gone))})
    wardens={};stale=POLICY["findings"]["workerMemoryStaleSeconds"];mem=facts.get("memory");local=mem["local"] if mem else None
    for o,r in ((mem or {}).get("origins") or {}).items():
        if r is not None: wardens[o]=r
    if local is not None and local["origin"] not in wardens: wardens[local["origin"]]=local
    for o in sorted(wardens,key=lambda x:[ord(c) for c in x]):
        r=wardens[o]
        if r["absent"] or r["ageSeconds"]>stale: continue
        level=text(language,"workers.level."+r["level"])
        if r["level"] in ("guard","danger"): say("worker-memory-tight","alert" if r["level"]=="danger" else "warn",o,{"origin":o,"level":level,"available":r["availableMegabytes"],"guard":r["guardMegabytes"],"danger":r["dangerMegabytes"],"swap":"?" if r["swapUsedMegabytes"] is None else r["swapUsedMegabytes"],"pressure":r["pressure"]})
        c=r["counters"]
        recent=((facts.get("rates") or {}).get("origins",{}).get(o,{}).get("warden.cancelled") or [0])[0]
        if recent>0: say("worker-warden-intervened","alert",o,{"origin":o,"recent":recent,"window":duration(language,facts["rates"]["windowsSeconds"][0]),"suspended":c["suspended"],"resumed":c["resumed"],"cancelled":c["cancelled"],"alarm":"-" if r["lastAlarm"] is None else r["lastAlarm"]["text"][language]})
        if r["mode"]=="observe": say("worker-warden-observing","info",o,{"origin":o,"level":level})
        if r["swapUsedMegabytes"] is not None and r["totalMegabytes"] is not None and r["swapUsedMegabytes"]*10000>r["totalMegabytes"]*POLICY["findings"]["workerSwapWarnBasisPoints"]: say("worker-swap-high","warn",o,{"origin":o,"swap":r["swapUsedMegabytes"],"percent":r["swapUsedMegabytes"]*100//r["totalMegabytes"],"total":r["totalMegabytes"]})
        h=r["overhead"]
        if h is not None and h["cpuBasisPoints"]>POLICY["findings"]["wardenOverheadBasisPoints"]: say("worker-warden-overhead","warn",o,{"origin":o,"percent":int(h["cpuBasisPoints"]//100),"tick":int(h["tickMillisecondsP95"]+0.5),"resident":int(h["residentMegabytes"]+0.5)})
    if mem is not None:
        for w in (facts.get("workers") or {}).get("rows",[]):
            if w["liveness"] not in ("working","ready","idle"): continue
            r=wardens.get(w["origin"])
            if r is None: reason=text(language,"workers.warden.missing")
            elif r["absent"]: reason=text(language,"workers.warden.absent")
            elif r["ageSeconds"]>stale: reason=text(language,"workers.warden.stale",{"age":duration(language,r["ageSeconds"])})
            else: continue
            say("worker-warden-absent","warn",w["origin"],{"origin":w["origin"],"reason":reason})
    for r in (facts.get("backlog") or {}).get("over",[]): say("replica-backlog","warn",r["origin"],{"origin":r["origin"],"events":r["events"],"bound":r["bound"],"source":r["source"],"share":r["share"]})
    for r in (facts.get("backlog") or {}).get("toolOutput",[]): say("ticket-tool-output","info",r["path"],{"path":r["path"],"megabytes":"%.1f"%(r["bytes"]/1048576),"rewrites":r["rewrites"],"hours":r["hours"],"folder":"🗑️generated"})
    missing=facts.get("missingTargets")
    if missing is not None:
        origin,age=missing["origin"],duration(language,missing["ageSeconds"])
        for row in missing["rows"]:
            kind={"put":"missing-target-sent","delete":"missing-target-deleted"}.get(row.get("operation"),"missing-target")
            say(kind,"warn","/".join(row["target"].split("/")[-3:]),{"importer":row["importer"],"target":row["target"],"others":row["others"],"origin":origin,"holder":row.get("holder",""),"age":age})
        if missing["total"]>len(missing["rows"]): say("missing-targets-more","info",origin,{"origin":origin,"total":missing["total"],"shown":len(missing["rows"])})
        if missing["ageSeconds"]>TARGETS["staleHours"]*3600: say("missing-targets-stale","warn",origin,{"origin":origin,"age":age})
    for s in facts["sources"]:
        if not s["ok"]: say("source-failed","warn",s["id"],{"section":s["id"],"reason":s.get("error","?")})
    sev={"alert":0,"warn":1,"info":2}
    findings.sort(key=lambda f:(sev[f["severity"]],f["id"],f["subject"]))
    count=lambda state:len([r for r in runs if r["state"]==state])
    return {"version":1,"atMs":at,"workspace":facts["workspace"],
     "summary":{"running":count("running"),"blocked":count("blocked"),"waiting":count("waiting"),"alerts":len([f for f in findings if f["severity"]=="alert"]),"warnings":len([f for f in findings if f["severity"]=="warn"])},
     "memory":memory,"runs":runs[:POLICY["runs"]["maximumRows"]],
     "queues":{"graph":graph,"capacity":{"floorMegabytes":cap["floorMegabytes"] if cap else 0,"spareMegabytes":cap["headroomMegabytes"] if cap else 0,"grants":len(grants),"waiters":[{"id":w["id"],"pid":w["pid"],"operation":w["operation"],"needMegabytes":w["needMegabytes"],"waitedSeconds":w["waitedSeconds"],"reason":w["reason"],"reasonText":w["reasonText"],"position":w["position"],"estimatedWaitSeconds":cw.get(w["id"])} for w in sorted(cap["waiters"] if cap else [],key=lambda w:w["position"])]},"leases":lq,"leasesOmitted":max(0,len(queues)-len(listed))},
     "bazel":{"slots":len(servers),"live":len([s for s in servers if s["live"]]),"held":len([s for s in servers if s["held"]]),"rssMegabytes":sum(s["treeMegabytes"] or 0 for s in servers),"servers":servers},
     "storage":{"hostFreeBytes":st["hostFreeBytes"] if st else None,"hostFreeFloorBytes":st["hostFreeFloorBytes"] if st else 0,"machine":st["machine"] if st else {"totalBytes":0,"effectiveTotalBytes":0,"usedBytes":0,"footprintBytes":0,"overBytes":0,"evictBytes":0,"blockedBytes":0,"source":"default"},"overAreas":sorted(st["overAreas"]) if st else [],"images":images},
     "sealed":{"mode":(facts.get("sealed") or {}).get("mode","live"),"drifted":len([e for e in sealed if e["fresh"] is False]),"blocked":len([e for e in sealed if "blocked" in e]),"entries":sealed},
     "generation":generation,"findings":findings[:POLICY["findings"]["maximum"]],"sources":facts["sources"],**fleet_section(facts),**workers_section(facts),**cas_section(facts),**retention_section(facts),**offload_section(facts),**rates_section(facts)}

def fleet_section(facts):
    f=facts.get("fleet")
    if not f: return {}
    ms=sorted(f["machines"],key=lambda m:m["origin"])
    out={"scheduler":f["scheduler"],"machines":ms,"queued":f["queued"],"executing":f["executing"],"offloadedIn":sum(m["offloadedIn"] for m in ms),"offloadedOut":sum(m["offloadedOut"] for m in ms),"refused":f["refused"],"declined":f["offloadRejected"],"retried":f["retried"],"cacheHit":sum(m["cacheHit"] for m in ms),"cacheMiss":sum(m["cacheMiss"] for m in ms)}
    if "cache" in f: out["cache"]=f["cache"]
    if "claims" in f: out["claims"]=f["claims"]
    if "keys" in f: out["keys"]=f["keys"]
    return {"fleet":out}

def workers_section(facts):
    f=facts.get("workers")
    if not f: return {}
    mo=(facts.get("memory") or {}).get("origins") or {}
    rows=[dict(r,memory=mo.get(r["origin"])) for r in sorted(f["rows"],key=lambda r:r["origin"])];count=lambda state:len([r for r in rows if r["liveness"]==state])
    return {"workers":{"offlineSeconds":f["offlineSeconds"],"counts":{k:count(k) for k in ("ready","working","idle","silent","offline","absent")},"rows":rows}}

def cas_section(facts):
    f=facts.get("cas")
    if not f: return {}
    used=f["lastCollection"]["bytes"] if f["lastCollection"] else None;last=f["lastCollection"]
    return {"cas":{"root":f["root"],**({"reserve":{"reserveBytes":f["reserve"]["reserveBytes"],"freeBytes":f["reserve"]["freeBytes"],"distanceBytes":f["reserve"]["freeBytes"]-f["reserve"]["reserveBytes"]}} if "reserve" in f else {}),"usedBytes":used,"usedBasisPoints":None if used is None or f["effectiveCapBytes"]==0 else used*10000//f["effectiveCapBytes"],"capBytes":f["capBytes"],"effectiveCapBytes":f["effectiveCapBytes"],"highWatermarkBytes":f["highWatermarkBytes"],"lowWatermarkBytes":f["lowWatermarkBytes"],"incrementBytes":f["incrementBytes"],"leases":f["leases"],"lastCollection":None if last is None else {"atMs":last["atMs"],"ageSeconds":max(0,(facts["atMs"]-last["atMs"])//1000),"bytes":last["bytes"]},**({"holder":f["holder"]} if "holder" in f else {})}}

def retention_section(facts):
    fl=facts.get("fleet")
    if not fl: return {}
    r=fl.get("retention")
    if not r: return {"retention":None}
    return {"retention":{"mode":r["mode"],"sweptAt":r["sweptAt"],"ageSeconds":None if r["sweptAt"]==0 else max(0,(facts["atMs"]-r["sweptAt"])//1000),"entries":r["entries"],"judged":r["declared"],"live":r["live"],"grace":r["grace"],"stale":sum(r["stale"].values()),"staleByReason":r["stale"],"unreached":r["unreached"],"undeclared":max(0,r["entries"]-r["declared"]),"retired":r["retired"],"refused":r["refused"]}}

def rates_section(facts):
    f=facts.get("rates")
    if not f: return {}
    fleet={}
    for o in sorted(f["origins"]):
        for k,v in f["origins"][o].items(): fleet[k]=[(fleet[k][i] if k in fleet else 0)+x for i,x in enumerate(v)]
    return {"rates":{"windowsSeconds":list(f["windowsSeconds"]),"origins":{o:f["origins"][o] for o in sorted(f["origins"])},"fleet":fleet}}

def offload_section(facts):
    f=facts.get("offload")
    if not f: return {}
    rs=f["reasons"]
    return {"offload":{"local":f["local"],"fleet":f["fleet"],"builds":sorted(f["builds"],key=lambda b:b["pid"]),"out":f["out"],"refused":f["refused"],"fellBack":f["fellBack"],"deadline":rs.get("deadline",0),"lost":rs.get("operation-lost",0),"silent":rs.get("silent",0),"reasons":rs}}

def generate(seed,count):
    rnd=random.Random(seed);out=[]
    ops=["run","cargo","show","graph","test"];resources=["build-graph-state:/w:selected:7","repository-graph-facts:/w:shard:7","bazel-slot-s0","bazel-slot-s1","nx:daemon-slot:1","graph-claim:/w:tok1","graph-claim-slot:/w:0","cargo-preparation:/w","rustup:home"]
    for index in range(count):
        language=rnd.choice(["en","de"]);pids=rnd.sample(range(100,400),rnd.randint(2,9));at=1_793_000_000_000+rnd.randint(0,10**9)
        def standing(pid):
            if rnd.random()<0.2: return None
            s={"state":rnd.choice(["progressing","progressing","silent","stuck","stale","unknown"])}
            if rnd.random()<0.8: s["priority"]=rnd.choice(["interactive","agent","background"])
            if rnd.random()<0.7: s["phase"]=rnd.choice(["inference","execution","loading","cargo:workspace"])
            if rnd.random()<0.5: s["total"]=rnd.randint(1,500);s["done"]=rnd.randint(0,s["total"])
            if rnd.random()<0.4: s["etaMinutes"]=rnd.randint(1,90)
            elif rnd.random()<0.2: s["etaOverdue"]=True
            if rnd.random()<0.9: s["implementationDigest"]=rnd.choice(["a"*16,"b"*16,"c"*16]);s["implementationAgeSeconds"]=rnd.randint(1,5000)
            if rnd.random()<0.4: s["parentPid"]=rnd.choice(pids)
            elif rnd.random()<0.2: s["chain"]=[rnd.choice(pids),rnd.choice(pids)]
            if s["state"]=="stuck": s["silentSeconds"]=rnd.randint(1200,7200)
            if s["state"]=="stale": s["staleIds"]=rnd.sample(["a","b","c"],rnd.randint(1,2))
            return s
        holders=[];waiters=[];identity={}
        states={pid:standing(pid) for pid in pids}
        for pid in pids:
            identity[pid]={}
            if rnd.random()<0.8: identity[pid]["command"]=rnd.choice(["bun repo run x","/Users/u/w/cache","hash123"])*rnd.randint(1,4)
            if rnd.random()<0.7: identity[pid]["session"]="aa.d"
            if rnd.random()<0.6: identity[pid]["agent"]=rnd.choice(["default","codex","ueli"])
        for pid in pids:
            for _ in range(rnd.randint(0,3)):
                h={"pid":pid,"resource":rnd.choice(resources),"mode":rnd.choice(["shared","exclusive"]),"class":rnd.choice(["graph","image","tool-singleton"]),"heldSeconds":rnd.randint(0,9000)}
                h.update(identity[pid])
                s=states[pid]
                if s is not None: h["standing"]=dict(s)
                holders.append(h)
            if rnd.random()<0.35:
                w={"pid":pid,"resource":rnd.choice(resources),"mode":rnd.choice(["shared","exclusive"]),"class":"graph","waitedSeconds":rnd.randint(0,3000),"blockers":rnd.sample(["1/q","2/3"],rnd.randint(0,2))}
                w.update(identity[pid])
                if rnd.random()<0.8: w["position"]=rnd.randint(1,6)
                if rnd.random()<0.4: w["priority"]=rnd.choice(["interactive","agent","background"])
                if rnd.random()<0.8: w["historyKey"]=rnd.choice(["k1","k2","k3"])
                waiters.append(w)
        grants=[];cwait=[]
        for pid in rnd.sample(pids,rnd.randint(0,len(pids))):
            if rnd.random()<0.6:
                g={"id":"g%d"%pid,"operation":rnd.choice(ops),"pid":pid,"jobs":rnd.randint(1,4),"reservedMegabytes":rnd.randint(500,9000),"observedMegabytes":None if rnd.random()<0.3 else rnd.randint(100,14000),"heldSeconds":rnd.randint(0,3000)}
                if rnd.random()<0.3: g["phase"]=rnd.choice(["plan","execution"])
                if rnd.random()<0.2: g["lent"]=True
                if rnd.random()<0.5: g["agent"]=rnd.choice(["default","codex"])
                grants.append(g)
            else:
                cwait.append({"id":"w%d"%pid,"operation":rnd.choice(ops),"pid":pid,"needMegabytes":rnd.randint(500,12000),"waitedSeconds":rnd.randint(0,2500),"reason":rnd.choice(["memory","queue-order","load"]),"reasonText":"why","position":0})
        rnd.shuffle(cwait)
        for position,w in enumerate(cwait,1): w["position"]=position
        total=16384;floor=2048
        facts={"version":1,"atMs":at,"workspace":"/w",
         "host":{"ageSeconds":index%3*20,"platform":"darwin","cores":rnd.choice([None,8,10]),"totalMegabytes":total,"availableMegabytes":rnd.randint(500,9000),"pressure":rnd.choice(["normal","normal","warn","critical"]),"swapUsedMegabytes":rnd.choice([None,0,4000]),"load":rnd.choice([None,3.5,22.25])},
         "leases":{"holders":holders,"waiters":waiters,"cycles":rnd.sample(["1/q > 2/q","3/q > 4/q"],rnd.randint(0,1))},
         "capacity":{"floorMegabytes":floor,"headroomMegabytes":rnd.randint(-3000,6000),"capacityMegabytes":total-floor,"grants":grants,"waiters":cwait},
         "activeMilliseconds":{op:[rnd.randint(2000,900000) for _ in range(rnd.randint(0,40))] for op in ops if rnd.random()<0.8},
         "history":{k:[rnd.randint(1000,2_000_000) for _ in range(rnd.randint(0,5))] for k in ["k1","k2","k3"]},
         "bazel":{"slotPrefix":"bazel-slot-","slots":[dict({"slot":"s%d"%i,"pid":rnd.choice([None,rnd.randint(1000,2000)]),"treeMegabytes":rnd.choice([None,300,800])},**({"key":"k%d"%i} if rnd.random()<0.5 else {}),**({"usedAt":at-rnd.randint(0,10**6)} if rnd.random()<0.5 else {})) for i in rnd.sample(range(0,12),rnd.randint(0,6))]},
         "storage":{"hostFreeBytes":rnd.choice([None,rnd.randint(5,90)*2**30]),"hostFreeFloorBytes":15*2**30,"images":[{"id":name,"kind":"partition","state":"mounted","usedBytes":rnd.randint(0,8*2**30),"capacityBytes":rnd.choice([None,8*2**30,2**33]),"budgetBytes":rnd.choice([None,2**33]),"source":"statfs"} for name in rnd.sample(["tools","graph","products","rust","nx"],rnd.randint(0,4))],"overAreas":rnd.sample(["go","playwright","cargo"],rnd.randint(0,2)),"machine":{"totalBytes":40*2**30,"effectiveTotalBytes":40*2**30,"usedBytes":rnd.randint(1,90)*2**30,"footprintBytes":rnd.randint(1,120)*2**30,"overBytes":rnd.choice([0,0,3*2**30]),"evictBytes":rnd.choice([0,2**30]),"blockedBytes":0,"source":rnd.choice(["default","file","argument","environment"])}},
         "sealed":{"mode":rnd.choice(["sealed","live","promote"]),"entries":[dict({"entry":"e%d"%i,"digest":"d"*64,"files":rnd.randint(100,2000),"bytes":rnd.randint(10**6,2*10**7),"promotedAtMs":at-rnd.randint(0,10**8),"fresh":rnd.choice([True,False,None]),"changed":rnd.randint(0,5)},**({"blocked":{"atMs":at-5,"rows":rnd.randint(1,4)}} if rnd.random()<0.2 else {}),**({"last":{"atMs":at-9,"added":1,"removed":0,"changed":2}} if rnd.random()<0.5 else {})) for i in range(rnd.randint(0,3))]},
         "generation":rnd.choice([None,{"number":rnd.randint(1,900),"built":{"kind":rnd.choice(["cold","delta","refresh"]),"dirty":rnd.randint(0,50)},"owners":4019,"implementation":"f"*64,"publishedAtMs":rnd.choice([None,at-rnd.randint(0,10**7)]),"verified":rnd.choice([None,{"atMs":at-rnd.randint(0,10**6),"covered":rnd.randint(0,4019),"count":4019}])}]),
         "sources":[{"id":name,"ok":rnd.random()>0.1,"milliseconds":rnd.randint(0,300),**({"error":"boom"} if rnd.random()<0.2 else {})} for name in ["leases","capacity","bazel","storage","sealed","generation"]]}
        fr=random.Random(seed*7919+index)
        if fr.random()<0.5:
            names=fr.sample(["g1-m01","g1-m02","g1-m03","g1-m10","g1-server"],fr.randint(1,4))
            def machine(origin):
                m={"origin":origin,"platform":"macos-arm64-0123456789abcdef","pressure":fr.choice(["normal","warn","critical"]),"load":fr.choice([None,1.5,9.25]),"cores":fr.choice([8,10]),"running":fr.randint(0,5),"queued":fr.randint(0,3),"headroom":fr.random()<0.7,"ageSeconds":fr.randint(0,60),"worker":fr.choice(["absent","idle","busy","refusing"]),"offloadedIn":fr.randint(0,9),"offloadedOut":fr.randint(0,9),"refused":fr.randint(0,3),"cacheHit":fr.randint(0,500),"cacheMiss":fr.randint(0,500)}
                if fr.random()<0.7:
                    reasons={name:fr.randint(1,40) for name in fr.sample(["upload-expired-denied","upload-expired-down","read-only","path-dependent","upload-dropped","root-key-failed"],fr.randint(0,4))}
                    m["cacheSkipped"]=sum(reasons.values());
                    if reasons:
                        m["cacheSkipReasons"]=reasons
                return m
            facts["fleet"]={"scheduler":"http://cache.g1.semio.internal:8981","expireSeconds":15,"machines":[machine(n) for n in names],"queued":fr.randint(0,4),"executing":fr.randint(0,4),"offloadRejected":fr.randint(0,4),"refused":fr.randint(0,4),"retried":fr.randint(0,4)}
            if fr.random()<0.5: facts["fleet"]["cache"]={"hits":fr.randint(0,99),"misses":fr.randint(0,99),"puts":fr.randint(0,99)}
            if fr.random()<0.5:
                ds=[{"crate":"c%d"%i,"slot":"a"*64,"origins":["g1-m01","g1-m02"],"differs":fr.sample(["args.metadata","platform","source","extern:x"],fr.randint(1,3)),"sameSource":fr.random()<0.5} for i in range(fr.randint(0,4))]
                facts["fleet"]["keys"]={"origins":2,"units":len(ds),"diffs":ds,"byComponent":{"platform":1}}
            if fr.random()<0.6:
                total=fr.randint(0,5000);facts["fleet"]["retention"]={"version":1,"mode":fr.choice(["off","dry-run","enforce"]),"sweptAt":fr.choice([0,at-fr.randint(0,10**6)]),"entries":total,"declared":fr.randint(0,total),"live":fr.randint(0,total),"grace":fr.randint(0,50),"stale":{name:fr.randint(1,300) for name in fr.sample(["edited","deleted","toolchain","extern"],fr.randint(0,4))},"unreached":fr.randint(0,90),"retired":fr.randint(0,200),"refused":{name:fr.randint(1,9) for name in fr.sample(["stale-on-arrival","would-refuse-stale-on-arrival"],fr.randint(0,2))},"examples":[]}
            if fr.random()<0.5: facts["fleet"]["claims"]={"active":fr.randint(0,5),"waiting":fr.randint(0,5),"oldestSeconds":fr.randint(0,300)}
        wr=random.Random(seed*104729+index)
        if wr.random()<0.5:
            def worker(origin):
                live=wr.choice(["absent","offline","silent","working","ready","idle"])
                none=live=="absent"
                return {"origin":origin,"platform":None if none and wr.random()<0.5 else wr.choice(["linux","macos","windows"]),"liveness":live,"recorded":None if none else wr.choice(["running","waiting","backoff","ready","observing"]),"stage":None if none else wr.choice(["tools","workspace","dependencies",None]),"stageIndex":0 if none else wr.randint(0,5),"stageCount":0 if none else 5,"attempts":0 if none else wr.randint(0,60),"recordAgeSeconds":None if none else wr.choice([0,5,95,599,600,7200,86400]),"heartbeatAgeSeconds":wr.choice([None,0,3,700,86400]),"refusal":(refusal:=wr.choice([None,{"code":"stage-timeout","en":"timed out","de":"Zeit überschritten"}])),"fault":None if refusal is None else "error: Cannot find module './x.mjs'",**({"tree":{"reference":"g1-server","files":100,"onlyThere":0,"onlyHere":0,"stale":False,"verdict":wr.choice(["ok","retired","retired"])}} if wr.random()<0.3 else {})}
            facts["workers"]={"offlineSeconds":600,"rows":[worker(n) for n in wr.sample(["g1-m01","g1-m04","g1-m09","g1-m12","g1-server"],wr.randint(1,5))]}
            hr=random.Random(seed*15485863+index)
            for row in facts["workers"]["rows"]:
                kind=hr.choice(["none","ok","duplicate","named-as","unknown"])
                if kind=="none": continue
                row["hostName"]={"state":kind,"label":None if kind=="unknown" else hr.choice(["uelis-mac-mini","semio-g1-m08","ueli-mac"]),"others":[] if kind in ("ok","unknown") else sorted(hr.sample(["g1-m08","g1-m10","g1-m13"],hr.randint(1,2)))}
            cr=random.Random(seed*32452843+index)
            for row in facts["workers"]["rows"]:
                if cr.random()<0.3: row["crashLoops"]=[{"role":cr.choice(["cache","spool","agent","health"]),"crashes":cr.randint(3,9),"code":cr.choice([1,2,75]),"seconds":cr.choice([0,15,60,300,900]),"refusal":cr.choice(["","invalid native-build.storage.image-not-mounted","Closed remote execution policy required: /a is not allowed"])} for _ in range(cr.randint(1,2))]
            hlr=random.Random(seed*67867979+index)
            for row in facts["workers"]["rows"]:
                if hlr.random()<0.4:
                    row["heals"]=[{"action":a,"outcome":o,"count":hlr.randint(1,5),"atMs":at-hlr.randint(0,3600000),"reason":"" if o=="done" else hlr.choice(["","freed 0.0 GiB, free 1.0 -> 1.0 GiB of floor 24.0 GiB; blocked by: build-images 20.0 GiB (image-held)","exit 255 without an answer (timeout or connection lost)"])} for a in sorted(hlr.sample(["collect-disk","resume-agents","restart-replica","self-resume","escalate","restart-wedged","rebaseline"],hlr.randint(1,3))) for o in sorted(hlr.sample(["done","failed"],hlr.randint(1,2)))]
            pr=random.Random(seed*86028121+index)
            for row in facts["workers"]["rows"]:
                if pr.random()<0.15: row["heals"]=sorted((row.get("heals") or [])+[{"action":"release-held","outcome":pr.choice(["done","done","failed"]),"count":pr.randint(1,400),"atMs":at-pr.randint(0,3600000),"reason":""}],key=lambda h:(h["action"],h["outcome"]))
            rr=random.Random(seed*104729+index)
            for row in facts["workers"]["rows"]:
                if rr.random()<0.15: row["heals"]=sorted((row.get("heals") or [])+[{"action":"restore-reasserted","outcome":rr.choice(["done","done","failed"]),"count":rr.randint(1,100),"atMs":at-rr.randint(0,3600000),"reason":""}],key=lambda h:(h["action"],h["outcome"]))
            dr=random.Random(seed*49979687+index)
            for row in facts["workers"]["rows"]:
                kind=dr.choice(["none","none","ok","low","critical","stale"]);quarter=2**28
                if kind=="none": continue
                free={"ok":dr.randint(100,800),"low":dr.randint(33,95),"critical":dr.randint(1,31),"stale":dr.randint(1,95)}[kind]*quarter
                row["disk"]={"ageSeconds":POLICY["findings"]["workerDiskStaleSeconds"]+dr.randint(1,600) if kind=="stale" else dr.randint(0,60),"freeBytes":free,"totalBytes":dr.choice([228,465,784])*2**30,"imagesBytes":dr.randint(0,800)*quarter,"ticketOutputBytes":dr.randint(0,200)*quarter,"largest":None if dr.random()<0.2 else {"name":dr.choice(["r","d","p","root/.🧬semio"]),"bytes":dr.randint(1,400)*quarter}}
            ar=random.Random(seed*86028121+index)
            for row in facts["workers"]["rows"]:
                if ar.random()<0.3: row["access"]=ar.choice(["waiting-for-consent","denied",None])
        mr=random.Random(seed*32452843+index)
        if mr.random()<0.75:
            def memrec(origin):
                kind=mr.choice(["calm","calm","guard","danger","observe","absent","stale","swap","busy","calm"])
                base={"origin":origin,"ageSeconds":0,"absent":True,"mode":None,"level":None,"hold":None,"guardMegabytes":None,"dangerMegabytes":None,"availableMegabytes":None,"totalMegabytes":None,"swapUsedMegabytes":None,"swapOutMegabytesPerSecond":None,"compressedMegabytes":None,"pressure":None,"subjects":None,"subjectMegabytes":None,"suspended":None,"counters":None,"lastAlarm":None,"overhead":None}
                if kind=="absent": return dict(base,ageSeconds=mr.choice([0,5,300]))
                level="guard" if kind=="guard" else "danger" if kind=="danger" else "calm"
                cancelled=mr.randint(1,3) if kind=="danger" else 0
                suspended=mr.randint(1,4) if level!="calm" else mr.choice([0,0,2])
                resumed=mr.randint(0,suspended)
                alarm=None
                if mr.random()<0.7 or suspended+cancelled>0:
                    action=mr.choice(["suspend","resume","cancel","report"] if cancelled else ["suspend","resume","report"])
                    alarm={"atMs":at-mr.randint(0,10**6),"action":action,"kind":mr.choice(["cargo","rustc","bun"]),"pid":mr.randint(100,9999),"owner":mr.choice(["agent-1","","grant:build"]),"megabytes":mr.randint(100,4000),"text":{"en":"%s pid %d (agent) at %d MB"%(action,mr.randint(1,9),mr.randint(1,9)),"de":"%s PID %d (Agent) bei %d MB"%(action,mr.randint(1,9),mr.randint(1,9))}}
                return dict(base,absent=False,ageSeconds=mr.randint(70,4000) if kind=="stale" else mr.choice([0,3,59,60]),mode="observe" if kind=="observe" else "enforce",level=level,hold=mr.random()<0.3,guardMegabytes=2048,dangerMegabytes=1024,availableMegabytes={"guard":1500,"danger":600}.get(level,mr.randint(3000,9000)),totalMegabytes=16384,swapUsedMegabytes=6000 if kind=="swap" else mr.choice([None,0,1500,4096]),swapOutMegabytesPerSecond=mr.choice([None,0,12.5]),compressedMegabytes=mr.choice([None,0,2200]),pressure={"guard":"warn","danger":"critical"}.get(level,"normal"),subjects=mr.randint(0,9),subjectMegabytes=mr.randint(0,8000),suspended=suspended,counters={"suspended":suspended,"resumed":resumed,"cancelled":cancelled},lastAlarm=alarm,overhead={"tickMillisecondsP95":mr.choice([3.4,12.0,40.5]),"cpuBasisPoints":800.5 if kind=="busy" else mr.choice([10.0,120.25,500.0,501.0]),"residentMegabytes":mr.choice([38.0,60.6])})
            pool=["g1-m01","g1-m04","g1-m09","g1-m12","g1-server","g1-m20"]
            origins={o:mr.choice([None,memrec(o),memrec(o),memrec(o)]) for o in mr.sample(pool,mr.randint(0,6)) if mr.random()<0.8}
            facts["memory"]={"local":mr.choice([None,memrec("g1-coordinator")]),"origins":origins}
        xr=random.Random(seed*15485863+index)
        if xr.random()<0.6:
            gb=2**30;cap=xr.choice([8,30,33,50])*gb;cb=lambda:xr.choice([None,xr.randint(0,5*gb)])
            facts["cas"]={"root":"/h/.cache/semio/cas","capBytes":50*gb,"effectiveCapBytes":cap,"highWatermarkBytes":cap*9//10,"lowWatermarkBytes":cap*3//4,"incrementBytes":2*gb,"leases":{"leased":xr.randint(0,900),"expired":xr.randint(0,900),"leasedBytes":cb(),"expiredBytes":cb()},"lastCollection":xr.choice([None,{"atMs":at-xr.randint(0,10**7),"bytes":xr.randint(0,60*gb)}])}
            cr=random.Random(seed*104729+index)
            if cr.random()<0.7:
                res=cr.choice([20,40,74])*gb;facts["cas"]["reserve"]={"reserveBytes":res,"freeBytes":cr.choice([res-gb,res+gb,res+cap//20,res+cap//10,res*3])}
                if cr.random()<0.7: facts["cas"]["holder"]={"kind":cr.choice(["pin","unit-cache","unreferenced"]),"label":cr.choice(["nobody","remote-cache-live-1","/h/u"]),"bytes":cr.randint(0,60*gb)}
        if xr.random()<0.6:
            pids=xr.sample(range(1000,9000),xr.randint(0,4));builds=[{"pid":p,"local":xr.randint(0,9),"fleet":xr.randint(0,30)} for p in pids]
            facts["offload"]={"local":sum(b["local"] for b in builds),"fleet":sum(b["fleet"] for b in builds),"builds":builds,"out":xr.randint(0,9999),"refused":xr.randint(0,99),"fellBack":xr.randint(0,99),"reasons":{name:xr.randint(1,40) for name in xr.sample(["deadline","operation-lost","silent","infrastructure","no-idle-machine","worker-policy"],xr.randint(0,6))}}
        rr=random.Random(seed*32452843+index)
        if rr.random()<0.6:
            ids=["build.units.compiled","build.units.skipped","cache.local.hit","exec.offload.out","warden.cancelled","cache.skip.read-only","cache.skip.upload-expired-denied","exec.decline.cheap","cache.refused.unauthorized","cache.refused.forbidden"]
            facts["rates"]={"windowsSeconds":[900,3600,86400],"origins":{o:{k:sorted(rr.randint(0,50) for _ in range(3)) for k in rr.sample(ids,rr.randint(0,5))} for o in rr.sample(["g1-m01","g1-m04","g1-m09","g1-m12","g1-server","g1-m20"],rr.randint(0,5))}}
        br=random.Random(seed*67867979+index)
        if br.random()<0.5:
            kinds=["ticket-proof-overlay","vcs","source","ticket-input"]
            facts["backlog"]={"over":[{"origin":o,"events":br.randint(2001,90000),"bound":2000,"source":br.choice(kinds),"share":br.randint(1,100)} for o in br.sample(["g1-m01","g1-m04","g1-m09","g1-server"],br.randint(0,3))],"toolOutput":[{"path":".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/T%d/run%d.txt"%(br.randint(1,9),i),"bytes":br.randint(0,40_000_000),"rewrites":br.randint(1,400),"hours":24} for i in range(br.randint(0,3))]}
        tr=random.Random(seed*86028121+index)
        if tr.random()<0.3:
            def target(number):
                row={"kind":tr.choice(["import","module","include","manifest"]),"target":"app/part%d/src/gone.rs"%number,"importer":"app/part%d/src/lib.rs"%number,"others":tr.randint(0,3)}
                if tr.random()<0.6: row["holder"],row["operation"]=tr.choice(["g1-m03","g1-m05"]),tr.choice(["put","delete"])
                return row
            rows=[target(number) for number in range(tr.randint(0,3))]
            facts["missingTargets"]={"origin":"g1-server","ageSeconds":tr.choice([3,900,90000]),"total":len(rows)+tr.choice([0,7]),"rows":rows}
        for s in facts["sources"]:
            if s["ok"]: s.pop("error",None)
        if facts["generation"] is None: del facts["generation"]
        out.append({"id":"seed%d-%d"%(seed,index),"language":language,"facts":facts,"report":summarize(facts,language)})
    return out

if __name__=="__main__":
    if sys.argv[1]=="summarize":
        print(json.dumps(summarize(json.load(open(sys.argv[2],encoding="utf8")),sys.argv[3]),ensure_ascii=False))
    elif sys.argv[1]=="generate":
        for row in generate(int(sys.argv[2]),int(sys.argv[3])): print(json.dumps(row,ensure_ascii=False))
    else: raise SystemExit(__doc__)
