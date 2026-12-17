import json
fp="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/⚖️clash/🧪️tests/🧫️fixtures/🔣️.json"
f=json.load(open(fp,encoding="utf8"))
A=f["admission"]
if any(v["name"].startswith("replay ") for v in A):raise SystemExit("already applied")
def h(n):return "17000000%05d-000000-a"%n
def put(n,sha,base,reassert=False):
    e={"hlc":h(n),"operation":"put","sha256":sha,"base":base}
    if reassert:e["reassert"]=True
    return e
def vec(name,rows,verdicts,head,chain):
    return {"name":name,"events":rows,"verdicts":[{"hlc":r["hlc"],"verdict":v} for r,v in zip(rows,verdicts)],"head":head,"chain":chain}
for v in A:
    if v["name"] in("a reassert without the head as base over live content","a reassert on the head restores old bytes"):
        v["verdicts"]=[{"hlc":x["hlc"],"verdict":"echo" if x.get("reassert") else x["verdict"]} for x in v["verdicts"][:-1]]+[{"hlc":v["events"][-1]["hlc"],"verdict":"echo"}]
        v["head"]="bbbb2222";v["chain"]=["bbbb2222","aaaa1111"]
A.append(vec("replay LIV 17:05 journal faults: three holders reassert the old bytes on the revert as base",
 [put(1,"a95946",None),put(2,"0ed591","a95946"),put(3,"a95946","0ed591"),put(4,"0ed591","a95946",True),put(5,"0ed591","a95946",True),put(6,"0ed591","a95946",True),put(7,"a95946","0ed591")],
 ["admitted","admitted","admitted","echo","echo","echo","noop"],"a95946",["a95946","0ed591"]))
A.append(vec("replay LIV 16:56 ping-pong: reasserts against the server never move the head",
 [put(1,"a95946",None),put(2,"0ed591","a95946"),put(3,"a95946","0ed591",True),put(4,"a95946","0ed591",True),put(5,"0ed591","a95946"),put(6,"a95946","0ed591",True),put(7,"0ed591","a95946")],
 ["admitted","admitted","echo","echo","noop","echo","noop"],"0ed591",["0ed591","a95946"]))
A.append(vec("replay SSH 17:37 fleet-status tests: three reasserts of the old bytes, then the next edit on the revert",
 [put(1,"97ef12",None),put(2,"321d8b","97ef12"),put(3,"97ef12","321d8b",True),put(4,"97ef12","321d8b",True),put(5,"97ef12","321d8b",True),put(6,"321d8b","97ef12"),put(7,"015e17","321d8b")],
 ["admitted","admitted","echo","echo","echo","noop","admitted"],"015e17",["015e17","321d8b","97ef12"]))
A.append(vec("replay SSH 17:37 fleet-status source: the revert survives three reasserts",
 [put(1,"b5863b",None),put(2,"8d3c06","b5863b"),put(3,"b5863b","8d3c06",True),put(4,"b5863b","8d3c06",True),put(5,"b5863b","8d3c06",True),put(6,"8d3c06","b5863b")],
 ["admitted","admitted","echo","echo","echo","noop"],"8d3c06",["8d3c06","b5863b"]))
open(fp,"w",encoding="utf8").write(json.dumps(f,ensure_ascii=False,indent=1)+"\n")
