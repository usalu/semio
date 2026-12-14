"""🐍️ Independent oracle of the pure mesh rules: plays the language-agnostic fixture (gate verdict, rotation, authorized_keys, known_hosts, fingerprints) with the standard library only and prints every mismatch; exit 1 on any.
@see ../🧫️fixtures/🔣️.json
"""
import base64,hashlib,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"..","🧫️fixtures","🔣️.json"),encoding="utf-8"))
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
DAY=86400000

def verdict(command):
    words=command.split()
    if not words: return {"ok":False,"verb":None,"reason":"empty"}
    verb,args=words[0],words[1:]
    rule=POLICY["verbs"].get(verb) if verb in POLICY["verbs"] else None
    if rule is None: return {"ok":False,"verb":None,"reason":"verb-unknown"}
    if not rule["enabled"]: return {"ok":False,"verb":verb,"reason":"verb-refused"}
    kind=rule["arguments"]
    fits={"none":len(args)==0,"pids":1<=len(args)<=64 and all(re.fullmatch(r"[1-9][0-9]{0,9}",a) for a in args),"digest":len(args)==1 and re.fullmatch(r"[0-9a-f]{64}",args[0]) is not None,"any":True}[kind]
    return {"ok":True,"verb":verb,"args":args} if fits else {"ok":False,"verb":verb,"reason":"argument-invalid"}

def fingerprint(key): return "SHA256:"+base64.b64encode(hashlib.sha256(base64.b64decode(key.split(" ")[1])).digest()).decode().rstrip("=")

def usable(now):
    origins={r["value"] for r in FIXTURE["revocations"]["entries"] if r["kind"]=="origin"}
    keys={r["value"] for r in FIXTURE["revocations"]["entries"] if r["kind"]=="key"}
    live=lambda k:k["fingerprint"] not in keys and (k["retiresMs"] is None or k["retiresMs"]>now)
    out=[]
    for e in sorted(FIXTURE["roster"],key=lambda e:e["originId"]):
        if e["originId"] in origins or now-e["wallMs"]>POLICY["rosterStaleDays"]*DAY: continue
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

failures=[]
now=FIXTURE["nowMs"]
for case in FIXTURE["gate"]:
    if verdict(case["command"])!=case["expected"]: failures.append("gate %r: %r != %r"%(case["command"],verdict(case["command"]),case["expected"]))
for case in FIXTURE["rotation"]:
    got="rotate" if now-case["createdMs"]>=POLICY["rotateDays"]*DAY else "keep"
    if got!=case["expected"]: failures.append("rotation %d"%case["createdMs"])
for entry in FIXTURE["roster"]:
    for key in entry["userKeys"]+entry["hostKeys"]:
        if fingerprint(key["key"])!=key["fingerprint"]: failures.append("fingerprint of "+entry["originId"])
for case in FIXTURE["mac"]:
    if mac_verdict(case["mac"])!=case["expected"]: failures.append("mac %r"%case["mac"])
for case in FIXTURE["route"]:
    device=route_device(case["platform"],case["routeText"])
    got=None if device is None else hardware(case["platform"],case["hardwareText"],device)
    if device!=case["device"] or got!=case["expected"]: failures.append("route "+case["platform"]+" "+repr(device))
if authorized(now,FIXTURE["gateCommand"])!=FIXTURE["authorized"]: failures.append("authorized_keys differs")
if known(now)!=FIXTURE["known"]: failures.append("known_hosts differs")
for line in failures: print(line)
sys.exit(1 if failures else 0)
