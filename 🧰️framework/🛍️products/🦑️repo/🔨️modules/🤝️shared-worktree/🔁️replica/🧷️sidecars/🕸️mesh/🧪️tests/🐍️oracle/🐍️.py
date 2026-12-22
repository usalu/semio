"""🐍️ Independent oracle of the pure mesh rules: plays the language-agnostic fixture (gate verdict, rotation, authorized_keys, known_hosts, fingerprints, binary candidate order, the directory of the pinned OpenSSH, the places of the repo command, ACL arguments, the parsers of the verb `service`: launchd jobs, systemd units, code signatures, TCC lines and the TCC predicate) with the standard library only and prints every mismatch and a final count line `N checks, M mismatches`; exit 1 on any mismatch or when nothing was checked.
@see ../🧫️fixtures/🔣️.json
@see ../🧫️fixtures/🩺️service.json
"""
import base64,hashlib,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
IDENTITY=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🪪️identity.json"),encoding="utf-8"))
BINARIES=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🧰️binaries.json"),encoding="utf-8"))
PAUSED=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🛟️paused.json"),encoding="utf-8"))
SERVICE=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🩺️service.json"),encoding="utf-8"))
REPORT=POLICY["serviceReport"]
MANAGED=POLICY["managed"]
DAY=86400000

def verdict(command,policy=POLICY):
    words=command.split()
    if not words: return {"ok":False,"verb":None,"reason":"empty"}
    verb,args=words[0],words[1:]
    rule=policy["verbs"].get(verb) if verb in policy["verbs"] else None
    if rule is None: return {"ok":False,"verb":None,"reason":"verb-unknown"}
    if not rule["enabled"]: return {"ok":False,"verb":verb,"reason":"verb-refused"}
    kind=rule["arguments"]
    fits={"none":len(args)==0,"pids":1<=len(args)<=64 and all(re.fullmatch(r"[1-9][0-9]{0,9}",a) for a in args),"cancel-word":len(args)==0 or args==[policy["rebaseline"]["cancelWord"]],"digest":len(args)==1 and re.fullmatch(r"[0-9a-f]{64}",args[0]) is not None}.get(kind,False)
    return {"ok":True,"verb":verb,"args":args} if fits else {"ok":False,"verb":verb,"reason":"argument-invalid"}

def fingerprint(key): return "SHA256:"+base64.b64encode(hashlib.sha256(base64.b64decode(key.split(" ")[1])).digest()).decode().rstrip("=")

def usable(now):
    origins={r["value"] for r in FIXTURE["revocations"]["entries"] if r["kind"]=="origin"}
    keys={r["value"] for r in FIXTURE["revocations"]["entries"] if r["kind"]=="key"}
    live=lambda k:k["fingerprint"] not in keys and (k["retiresMs"] is None or k["retiresMs"]>now)
    out=[]
    for e in sorted(FIXTURE["roster"],key=lambda e:e["originId"]):
        if e["originId"] in origins or now-e["wallMs"]>POLICY["rosterStaleDays"]*DAY or "signature" not in e: continue
        out.append((e,[k for k in e["userKeys"] if live(k) and k["activeFromMs"]<=now],[k for k in e["hostKeys"] if live(k)]))
    return out

def authorized(now,command):
    lines=[]
    for e,users,_ in usable(now):
        quoted=command.replace("{peer}",e["originId"]).replace("\\","\\\\").replace('"','\\"')
        source=',from="%s"'%",".join(e["addresses"]) if e["addresses"] else ""
        lines+=['restrict%s,command="%s" %s semio-mesh:%s'%(source,quoted,k["key"],e["originId"]) for k in users]
    return "".join(l+"\n" for l in lines)

def known(now): return "".join("semio-mesh-%s %s\n"%(e["originId"],k["key"]) for e,_,hosts in usable(now) for k in hosts)

def mac_verdict(mac):
    if not re.fullmatch(r"[0-9a-f]{2}(:[0-9a-f]{2}){5}",mac): return "malformed"
    if mac=="00:00:00:00:00:00": return "zero"
    if mac in POLICY["mac"]["placeholders"]: return "placeholder"
    first=int(mac[:2],16)
    return "multicast" if first&POLICY["mac"]["multicastBit"] else "locally-administered" if first&POLICY["mac"]["locallyAdministeredBit"] else "usable"

def route_device(platform,text):
    if platform=="macos":
        m=re.search(r"^\s*interface:\s*(\S+)\s*$",text,re.M); return m.group(1) if m else None
    if platform=="linux":
        rows=[]
        for line in text.split("\n"):
            d=re.match(r"default\b.*?\bdev\s+(\S+)",line)
            if d:
                m=re.search(r"\bmetric\s+(\d+)",line); rows.append((int(m.group(1)) if m else 0,d.group(1)))
        return sorted(rows,key=lambda r:r[0])[0][1] if rows else None
    m=re.search(r"^\s*(\d+)\s*$",text,re.M); return m.group(1) if m else None

def hardware(platform,text,device):
    def clean(v):
        v=v.strip().lower().replace("-",":"); return v if re.fullmatch(r"[0-9a-f]{2}(:[0-9a-f]{2}){5}",v) else None
    if platform=="macos":
        for block in re.split(r"\n\s*\n",text):
            d=re.search(r"^Device:\s*(\S+)\s*$",block,re.M)
            if d and d.group(1)==device:
                e=re.search(r"^Ethernet Address:\s*(\S+)\s*$",block,re.M); return clean(e.group(1) if e else "")
        return None
    return clean(text.split("\n")[0])

def candidates(kind,platform,managed):
    out=list(POLICY["binaries"][kind][platform]);exe=MANAGED["executables"].get(kind,{}).get(platform)
    if managed is not None and exe is not None: out.append(managed.rstrip("\\/")+("\\" if platform=="windows" else "/")+exe)
    return out

def managed_directory(listing):
    rows=listing if isinstance(listing,list) else (listing or {}).get("data")
    if not isinstance(rows,list): return None
    command=next((r.get("command") for r in rows if isinstance(r,dict) and r.get("id")==MANAGED["tool"]),None)
    if not isinstance(command,str): return None
    cut=max(command.rfind("/"),command.rfind("\\"))
    return command[:cut] if cut>0 else None

def repo_candidates(platform,environment,entry):
    bases={"home":environment.get("HOME",environment.get("USERPROFILE")),"localAppData":environment.get("LOCALAPPDATA")}
    sep="\\" if platform=="windows" else "/"
    out=[sep.join([bases[r["base"]].rstrip("\\/")]+r["segments"]) for r in MANAGED["repoCandidates"][platform] if bases[r["base"]] is not None]
    return out+[sep.join([entry.rstrip("\\/"),"native","repo.exe" if platform=="windows" else "repo"]),"repo"]

def identity_path(worktree,environment):
    own=os.path.normpath(worktree+"/.cache/f/identity/origin.key")
    named=environment.get("SEMIO_MACHINE_STATE_DIRECTORY","")
    if not named.startswith("/") or len(named)>120: return own
    base=os.path.normpath(named); root=os.path.normpath(worktree)
    if root==base or base==root+"/.cache" or root.startswith(base+"/"): return own
    return base+"/f/identity/origin.key"

def reason_summary(reasons):
    counts={}
    for r in reasons: counts[r]=counts.get(r,0)+1
    return ", ".join("%s %d"%(r,c) for r,c in counts.items()) or "none"

def paused(case):
    rule=POLICY["paused"];now=case["nowMs"]
    calm=case["pressure"] in rule["resumeLevels"] and case["calmSinceMs"] is not None and now-case["calmSinceMs"]>=rule["calmSeconds"]*1000
    out={"calm":calm,"resume":[],"held":[],"waiting":[],"exhausted":[]}
    for row in case["stopped"]:
        if row.get("heldByWarden"): out["held"].append(row["pid"]);continue
        if row["stoppedForMs"]<rule["minimumStoppedSeconds"]*1000: continue
        tried=case["attempts"].get("%d:%s"%(row["pid"],row["comm"]))
        if tried is not None and tried["count"]>=rule["maximumAttempts"]: out["exhausted"].append(row["pid"])
        elif not calm or (tried is not None and now<tried["atMs"]+min(rule["backoffMaximumMilliseconds"],rule["backoffBaseMilliseconds"]*(2**(tried["count"]-1)))): out["waiting"].append(row["pid"])
        else: out["resume"].append(row["pid"])
    return out

def small(text):
    return int(text) if isinstance(text,str) and re.fullmatch(r"-?[0-9]{1,10}",text) else None

def launchd(text,limit):
    depth=0;fields={}
    for raw in text.split("\n"):
        row=raw.strip()
        if row.endswith("{"): depth+=1; continue
        if row=="}": depth=max(0,depth-1); continue
        if depth!=1 or " = " not in row: continue
        key,value=row.split(" = ",1)
        if re.fullmatch(r"[a-z][a-z ]*",key) and key not in fields: fields[key]=value
    pid,runs=small(fields.get("pid")),small(fields.get("runs"))
    code=re.match(r"(-?[0-9]{1,10})(:|$)",fields.get("last exit code",""))
    clip=lambda key:fields[key][:limit] if key in fields else None
    return {"loaded":bool(fields),"state":clip("state"),"pid":pid if pid and pid>0 else None,"lastExitCode":int(code.group(1)) if code else None,"runs":runs if runs is not None and runs>=0 else None,"program":clip("program")}

def systemd(text,limit):
    fields={}
    for line in text.split("\n"):
        key,sep,value=line.partition("=")
        if sep and key and key not in fields: fields[key]=value.strip()
    active,sub,pid=fields.get("ActiveState"),fields.get("SubState"),small(fields.get("MainPID"))
    path=re.search(r"(?:^|[{ ;])path=([^ ;]+)",fields.get("ExecStart",""))
    load=fields.get("LoadState")
    return {"loaded":None if load is None else load=="loaded","state":None if not active else (active if not sub else "%s (%s)"%(active,sub))[:limit],"pid":pid if pid and pid>0 else None,"lastExitCode":small(fields.get("ExecMainStatus")),"runs":None,"program":path.group(1)[:limit] if path else None}

def signature(text,limit):
    if re.search(r"code object is not signed|not signed at all",text,re.I): return {"identifier":None,"team":None,"adhoc":False,"cdhash":None,"class":"unsigned"}
    lines=[l.rstrip("\r") for l in text.split("\n")]
    def field(key):
        for l in lines:
            if l.startswith(key+"="): return l[len(key)+1:].strip()
        return None
    req=next((r for r in (re.sub(r"^#\s*","",l).strip() for l in lines) if r.startswith("designated => ")),None)
    ids="|".join(re.escape(i) for i in REPORT["identifiers"])
    if req is None: kind="unknown"
    elif re.fullmatch(r'designated => identifier "(?:%s)" and certificate leaf = H"[0-9a-f]{40}"'%ids,req): kind="stable"
    elif re.search(r"\b(anchor|certificate)\b",req,re.A): kind="certificate"
    elif re.fullmatch(r'designated => (cdhash H"[0-9a-f]+"(?: or )?)+',req): kind="cdhash"
    else: kind="unknown"
    identifier,team,cdhash=field("Identifier"),field("TeamIdentifier"),field("CDHash")
    return {"identifier":identifier[:limit] if identifier else None,"team":team[:limit] if team and team!="not set" else None,"adhoc":"Signature=adhoc" in lines,"cdhash":cdhash if cdhash and re.fullmatch(r"[0-9a-f]{40,64}",cdhash) else None,"class":kind}

def tcc(text,maximum,limit):
    rows=[]
    for line in text.split("\n"):
        m=re.fullmatch(r"([0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{3})\s+(\S{1,4})\s+([^\[]{1,200})\[([0-9]{1,10}):[0-9a-fx]{1,20}\](?: (.*))?",line.rstrip("\r"))
        if m: rows.append({"at":m.group(1),"type":m.group(2),"process":m.group(3).strip()[:80],"pid":int(m.group(4)),"text":(m.group(5) or "")[:limit]})
    return {"lines":rows[-maximum:] if rows else [],"truncated":len(rows)>maximum}

def predicate(): return 'subsystem == "%s" AND (%s)'%(REPORT["tcc"]["subsystem"]," OR ".join('eventMessage CONTAINS "%s"'%i for i in REPORT["identifiers"]))

failures=[];checks=[0]
def same(got,want,label):
    checks[0]+=1
    if got!=want: failures.append("%s: %r != %r"%(label,got,want))
now=FIXTURE["nowMs"]
for case in FIXTURE["rebaseline"]: same(json.dumps({"version":1,"sequence":0,"atMs":case["atMs"],"by":POLICY["rebaseline"]["by"],"reason":POLICY["rebaseline"]["reason"]},separators=(",",":")),case["marker"],"rebaseline marker %d"%case["atMs"])
def disabled(verb):
    played=json.loads(json.dumps(POLICY))
    if verb is not None: played["verbs"][verb]["enabled"]=False
    return played
for case in FIXTURE["gate"]: same(verdict(case["command"],disabled(case.get("disabled"))),case["expected"],"gate %r"%case["command"])
for case in FIXTURE["rotation"]: same("rotate" if now-case["createdMs"]>=POLICY["rotateDays"]*DAY else "keep",case["expected"],"rotation %d"%case["createdMs"])
for entry in FIXTURE["roster"]:
    for key in entry["userKeys"]+entry["hostKeys"]: same(fingerprint(key["key"]),key["fingerprint"],"fingerprint of "+entry["originId"])
for case in FIXTURE["mac"]: same(mac_verdict(case["mac"]),case["expected"],"mac %r"%case["mac"])
for case in FIXTURE["route"]:
    device=route_device(case["platform"],case["routeText"])
    same(device,case["device"],"route device "+case["platform"])
    same(None if device is None else hardware(case["platform"],case["hardwareText"],device),case["expected"],"route hardware "+case["platform"])
same(authorized(now,FIXTURE["gateCommand"]),FIXTURE["authorized"],"authorized_keys")
same(known(now),FIXTURE["known"],"known_hosts")
for case in BINARIES["candidates"]: same(candidates(case["kind"],case["platform"],case["managedDirectory"]),case["expected"],"candidates %s %s"%(case["kind"],case["platform"]))
for case in BINARIES["managedDirectory"]: same(managed_directory(case["listing"]),case["expected"],"managed directory %r"%(case["listing"],))
for case in BINARIES["repoCandidates"]: same(repo_candidates(case["platform"],case["environment"],case["entryDirectory"]),case["expected"],"repo candidates "+case["platform"])
for case in BINARIES["acl"]: same([case["file"],"/inheritance:r","/grant:r",case["user"]+":(F)","/grant:r","*S-1-5-18:(F)"],case["expected"],"acl "+case["file"])
for case in IDENTITY["identityPaths"]: same(identity_path(case["worktree"],case["environment"]),case["expected"],"identity "+case["name"])
for case in IDENTITY["reasonSummaries"]: same(reason_summary(case["reasons"]),case["expected"],"reason summary %r"%(case["reasons"],))
for case in PAUSED["cases"]: same(paused(case),case["expected"],"paused "+case["name"])
limit=REPORT["textCharacters"]
for case in SERVICE["launchd"]: same(launchd(case["text"],limit),case["expected"],"launchd "+case["name"])
for case in SERVICE["systemd"]: same(systemd(case["text"],limit),case["expected"],"systemd "+case["name"])
for case in SERVICE["codesign"]: same(signature(case["text"],limit),case["expected"],"codesign "+case["name"])
for case in SERVICE["tcc"]: same(tcc(case["text"],case.get("maximumLines",REPORT["tcc"]["maximumLines"]),case.get("textCharacters",limit)),case["expected"],"tcc "+case["name"])
same(predicate(),SERVICE["predicate"],"tcc predicate")
same(verdict("service"),{"ok":True,"verb":"service","args":[]},"gate service")
same(verdict("service tech.semio.fleet.replica"),{"ok":False,"verb":"service","reason":"argument-invalid"},"gate service with a label")
for line in failures: print(line)
print("%d checks, %d mismatches"%(checks[0],len(failures)))
sys.exit(1 if failures or checks[0]==0 else 0)
