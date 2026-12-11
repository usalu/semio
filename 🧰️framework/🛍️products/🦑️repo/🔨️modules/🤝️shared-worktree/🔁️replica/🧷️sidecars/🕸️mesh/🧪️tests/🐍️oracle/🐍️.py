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
if authorized(now,FIXTURE["gateCommand"])!=FIXTURE["authorized"]: failures.append("authorized_keys differs")
if known(now)!=FIXTURE["known"]: failures.append("known_hosts differs")
for line in failures: print(line)
sys.exit(1 if failures else 0)
