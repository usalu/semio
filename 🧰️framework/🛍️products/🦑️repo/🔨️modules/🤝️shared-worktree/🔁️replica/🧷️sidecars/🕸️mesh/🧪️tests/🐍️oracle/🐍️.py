"""🐍️ Independent oracle of the pure mesh rules: plays the language-agnostic fixture (gate verdict, rotation, authorized_keys, known_hosts, fingerprints) with the standard library only and prints every mismatch and a final count line `N checks, M mismatches`; exit 1 on any mismatch or when nothing was checked.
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
    fits={"none":len(args)==0,"pids":1<=len(args)<=64 and all(re.fullmatch(r"[1-9][0-9]{0,9}",a) for a in args),"cancel-word":len(args)==0 or args==[POLICY["rebaseline"]["cancelWord"]],"digest":len(args)==1 and re.fullmatch(r"[0-9a-f]{64}",args[0]) is not None,"any":True}[kind]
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

failures=[];checks=[0]
def same(got,want,label):
    checks[0]+=1
    if got!=want: failures.append("%s: %r != %r"%(label,got,want))
now=FIXTURE["nowMs"]
for case in FIXTURE["rebaseline"]: same(json.dumps({"version":1,"sequence":0,"atMs":case["atMs"],"by":POLICY["rebaseline"]["by"],"reason":POLICY["rebaseline"]["reason"]},separators=(",",":")),case["marker"],"rebaseline marker %d"%case["atMs"])
for case in FIXTURE["gate"]: same(verdict(case["command"]),case["expected"],"gate %r"%case["command"])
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
for line in failures: print(line)
print("%d checks, %d mismatches"%(checks[0],len(failures)))
sys.exit(1 if failures or checks[0]==0 else 0)
