import hashlib,json,subprocess,sys,os
ARGS=[a for a in sys.argv[1:] if not a.startswith("--")]
DRY="--dry" in sys.argv
ROOT=ARGS[0] if ARGS else "/Users/ueli/Documents/semio"
OV={}
MISS=[]
F=ROOT+"/🧰️framework/"
HC=F+"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
LIB=F+"🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
REGEN=os.environ.get("REGEN")
touched=[]
def rd(p):return OV[p] if p in OV else open(p,encoding="utf-8").read()
def wr(p,t):
    OV[p]=t;touched.append(p)
def sub(p,pairs):
    t=rd(p)
    for o,n,*c in pairs:
        c=c[0] if c else 1
        if t.count(o)!=c:
            if not DRY:raise AssertionError((p[-50:],o[:80],t.count(o)))
            MISS.append((p[-60:],o[:100],t.count(o)));continue
        t=t.replace(o,n)
    wr(p,t)
R='requireHostCapacityV1<HostGrantV1>("Grant",'
sp=HC+"🧬️schema/🔣️.json"
t=rd(sp)
t=t.replace('    "/definitions/GrantLadder",\n','',1).replace('"grantFormat": 9,','"grantFormat": 10,',1)
a=t.index('    "GrantLadder": {');b=t.index('    "GrantStats": {');t=t[:a]+t[b:]
g=t.index('    "Grant": {');i=t.index('"priority": {',g);j=t.index('"enum": [',i);k=t.index(']',j)
t=t[:j]+'"enum": [\n'+",\n".join('            "'+name+'"' for name in ["batch","interactive","speculative","lent","top","foreign"])+'\n          ]'+t[k+1:]
m=t.index('"description"',j);mk='\n        },\n';e=t.index(mk,m)+len(mk)
add='''        "pausable": {
          "type": "boolean",
          "description": "Optional: the request of this grant declared the job pausable (see `Request.pausable`)."
        },
        "heavy": {
          "type": "boolean",
          "description": "Optional: the request of this grant was heavy when it was admitted (`wait.heavyBasisPoints`), so no other heavy request is admitted while it runs."
        },
        "servingSinceMs": {
          "type": "integer",
          "minimum": 0,
          "description": "Optional: the moment a resident service (operation `interactive-service`) finished its build and only serves. From `memory.serving.afterMilliseconds` later the ledger charges it what it measurably holds plus the serving headroom instead of the reservation it booked for the build; a rebuild books its memory again through `rebuildBookedAtMs`, which ends the serving charge for as long as it runs."
        },
'''
t=t[:e]+add+t[e:];json.loads(t);wr(sp,t)
pp=LIB+"🔣️policy.json";t=rd(pp)
a=t.index('  "hostCapacityLadder": {');b=t.index('  "hostCapacity": {');t=t[:a]+t[b:]
h=t.index('  "hostCapacity": {');m=t.index('    "memory": {',h)
t=t[:m]+'    "memory": {\n      "serving": {"afterMilliseconds": 60000, "keepMegabytes": 512, "keepBasisPoints": 15000},'+t[m+len('    "memory": {'):]
w=t.index('    "wait": {',h)
t=t[:w]+'    "wait": {\n      "unreachableYieldMilliseconds": 60000, "heavyBasisPoints": 5000, "classPreempt": {"afterMilliseconds": 15000, "pauseMaximumMilliseconds": 120000, "victimLimit": 4},'+t[w+len('    "wait": {'):]
json.loads(t);wr(pp,t)
p=HC+"📏️decision/🟦️.ts";t=rd(p)
a=t.index("/** 🧗️ Merges the priority ladder rules");b=t.index("/** 🧎️ Whether the head of the line yields");t=t[:a]+t[b:]
t=t.replace('|"GrantLadder"','',1)
wr(p,t)
sub(p,[('export function readHostCapacityPolicyV1(value:unknown,ladder?:unknown):HostCapacityPolicyV1{\n const policy=requireHostCapacityV1<HostCapacityPolicyV1>("Policy",ladder===undefined?value:mergeHostLadderPolicyV1(value as Record<string,Record<string,unknown>>,ladder as Record<string,Record<string,unknown>>));','export function readHostCapacityPolicyV1(value:unknown):HostCapacityPolicyV1{\n const policy=requireHostCapacityV1<HostCapacityPolicyV1>("Policy",value);')])
p=HC+"🧗️ladder/🟦️.ts";t=rd(p);a=t.index("/** 📎️ What the ladder keeps beside a grant row");k=t.index("/** 🍽️ Whether a grant may be marked serving now");wr(p,t[:a].rstrip("\n")+"\n\n"+t[k:])
sub(HC+"🎫️gate/🟦️.ts",[
 ("const {row,ladder}=splitHostGrantLadderV1(grant);\n const rows=[...ladder===undefined?[]:[[ladderPath(directory,grant.id),ladder] as const],[formatPath(directory,grant.id),{format:protocol.grantFormat}] as const,[grantPath(directory,grant.id),row] as const];"," const rows=[[formatPath(directory,grant.id),{format:protocol.grantFormat}] as const,[grantPath(directory,grant.id),grant] as const];"),
 ("try{unlinkSync(ladderPath(directory,held.id));}catch{}try{unlinkSync(hostGrantControlPathV1(directory,held.id,\"serve\"))","try{unlinkSync(hostGrantControlPathV1(directory,held.id,\"serve\"))"),
 ("const publish=(next:HostGrantV1):void=>{if(holding){const {row,ladder}=splitHostGrantLadderV1(next);if(ladder===undefined)try{unlinkSync(ladderPath(directory,held.id));}catch{}else writeJson(ladderPath(directory,held.id),ladder);writeJson(path,row);}state=next;};","const publish=(next:HostGrantV1):void=>{if(holding)writeJson(path,next);state=next;};"),
 ('const offeredGrant:HostGrantV1={...requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id','const offeredGrant:HostGrantV1=requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id'),
 ('{priority:request.priority==="speculative"?"batch":request.priority}','{priority:request.priority}'),
 ('host.availableMegabytes)}}),...request.pausable===true?{pausable:true}:{},...hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request})?{heavy:true}:{},...request.priority==="speculative"?{priority:"speculative" as const}:{}};','host.availableMegabytes)},...request.pausable===true?{pausable:true}:{},...hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request})?{heavy:true}:{}});'),
 ('grant=requireHostGrantV1({id:request.id','grant=requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id'),
 ('import {hostGrantMayServeV1,hostLadderClassV1,planHostClassPreemptionV1,requireHostGrantV1,resumeHostClassPauseV1,splitHostGrantLadderV1,type HostLadderGrantV1}','import {hostGrantMayServeV1,hostLadderClassV1,planHostClassPreemptionV1,resumeHostClassPauseV1,type HostLadderGrantV1}'),
 ("const ladderPath=(directory:string,id:string)=>join(directory,\"grants\",`${id}${protocol.ladderSuffix}`);\n",""),
])
IMP='import {requireHostGrantV1} from "'
for f,rel in((HC+"🎫️gate/🤝️handover/🟦️.ts","../../🧗️ladder/🟦️.ts"),(HC+"🔼️upgrade/🟦️.ts","../🧗️ladder/🟦️.ts")):
    sub(f,[(IMP+rel+'";\n',''),("requireHostGrantV1(",R,-1)] if False else [(IMP+rel+'";\n','')])
    t=rd(f).replace("requireHostGrantV1(",R);wr(f,t)
imp='import {mergeHostGrantLadderV1,type HostGrantLadderV1} from "../../🧗️ladder/🟦️.ts";\n'
sub(HC+"🎫️gate/📖️status/🟦️.ts",[(imp,''),(" and its priority ladder declarations (`<id>.ladder`, schema `GrantLadder`), merged into the row the decision reads;"," merged into the row the decision reads;"),(" const ladder=readJson(join(directory,\"grants\",`${row.id}.ladder`)),grant=isHostCapacityV1(\"GrantLadder\",ladder)?mergeHostGrantLadderV1(row,ladder as HostGrantLadderV1):row;\n"," const grant=row;\n")])
sub(HC+"🛡️warden/🔁️loop/🟦️.ts",[(imp,''),("ladder=readJson(join(folder,`${value.id}.ladder`)),row=(isHostCapacityV1(\"GrantLadder\",ladder)?mergeHostGrantLadderV1(value as unknown as HostGrantV1,ladder as HostGrantLadderV1):value) as unknown as HostGrantV1,","row=value as unknown as HostGrantV1,")])
sub(HC+"🛡️warden/⌨️main/🟦️.ts",[(",(buildPolicy as unknown as {hostCapacityLadder:unknown}).hostCapacityLadder)",")")])
sub(F+"🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts",[("buildPolicy.hostCapacity,buildPolicy.hostCapacityLadder)","buildPolicy.hostCapacity)",4)])
sub(LIB+"🗓️scheduler/💾️store/🟦️.ts",[("buildPolicy.hostCapacity,buildPolicy.hostCapacityLadder)","buildPolicy.hostCapacity)")])
sub(LIB+"🧾️ci-report/🗂️suites/📜️script.ts",[(",(policyDocument as unknown as {hostCapacityLadder:unknown}).hostCapacityLadder)",")")])
sub(LIB+"🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🛡️overlay/👷️worker.ts",[("policy.hostCapacity,policy.hostCapacityLadder)","policy.hostCapacity)")])
sub(LIB+"🌡️host-capacity/🎛️control/🟦️.ts",[(",(buildPolicy as unknown as {hostCapacityLadder:unknown}).hostCapacityLadder)",")")])
sub(LIB+"🌡️host-capacity/🧪️workers/🟦️.ts",[(",(buildPolicy as unknown as{hostCapacityLadder:unknown}).hostCapacityLadder)",")")])
T=HC+"🧪️tests/"
sub(T+"🧗️ladder/🟦️.ts",[(",ladder=(buildPolicy as unknown as {hostCapacityLadder:{memory:object;wait:{heavyBasisPoints:number;classPreempt:object}}}).hostCapacityLadder,policy=readHostCapacityPolicyV1(shipped,ladder),",",policy=readHostCapacityPolicyV1(shipped),"),
 ('{heavyBasisPoints:_h,...bare}=ladder.wait,tuned=readHostCapacityPolicyV1(shipped,{...ladder,wait:"withoutHeavy" in row?bare:ladder.wait});','{heavyBasisPoints:_h,...bare}=shipped.wait,tuned=readHostCapacityPolicyV1("withoutHeavy" in row?{...shipped,wait:bare}:shipped);')])
sub(T+"🧗️ladder/🦀️.rs",[('    for part in ["memory", "wait"] {\n        for (name, value) in build["hostCapacityLadder"][part].as_object().unwrap() { policy[part][name] = value.clone(); }\n    }\n',''),
 ('    for part in ["memory", "wait"] {\n        for (name, value) in build["hostCapacityLadder"][part].as_object().unwrap() {\n            if without_heavy && name == "heavyBasisPoints" { continue; }\n            policy[part][name] = value.clone();\n        }\n    }\n','    if without_heavy { policy["wait"].as_object_mut().unwrap().remove("heavyBasisPoints"); }\n')])
sub(T+"🧗️ladder/🐍️.py",[('POLICY = {**BUILD["hostCapacity"], "memory": {**BUILD["hostCapacity"]["memory"], **BUILD["hostCapacityLadder"]["memory"]}, "wait": {**BUILD["hostCapacity"]["wait"], **BUILD["hostCapacityLadder"]["wait"]}}','POLICY = BUILD["hostCapacity"]')])
sub(T+"🚧️unreachable-head/🦀️.rs",[('    wait.insert("unreachableYieldMilliseconds".into(), build["hostCapacityLadder"]["wait"]["unreachableYieldMilliseconds"].clone());\n','')])
sub(T+"🚧️unreachable-head/🟦️.ts",[("hostCapacity,(buildPolicy as unknown as {hostCapacityLadder:unknown}).hostCapacityLadder)","hostCapacity)")])
sub(T+"🧗️ladder/🚪️gate/🟦️.ts",[('test("the row of a speculative pausable grant keeps the grant format and priority an older process reads; the ladder lives beside it"','test("the row of a speculative pausable grant carries its class and its pausable declaration in format 10"'),
 ('  expect(row.priority).toBe("batch");\n  expect(row.pausable).toBeUndefined();\n','  expect(row.priority).toBe("speculative");\n  expect(row.pausable).toBe(true);\n'),
 ('{format:9}','{format:10}'),
 ('  expect(read(`${handle.id}.ladder`)).toEqual({priority:"speculative",pausable:true});\n  expect(isHostCapacityV1("GrantLadder",read(`${handle.id}.ladder`))).toBe(true);\n','')])
sub(T+"🪤️foreign-row/🛑️outdated.test.ts",[("format:10,current:9","format:11,current:10"),('toContain("10");expect(error.message).toContain("9")','toContain("11");expect(error.message).toContain("10")'),("grantFormat).toBe(9)","grantFormat).toBe(10)")])
fp=T+"🪤️foreign-row/🧫️fixtures/🔣️.json";t=rd(fp);doc=json.loads(rd(sp))
def srt(v):
    if isinstance(v,list):return[srt(x) for x in v]
    if isinstance(v,dict):return{k:srt(x) for k,x in sorted(v.items()) if k!="description"}
    return v
d=doc["definitions"];fpv=hashlib.sha256(json.dumps(srt({k:d[k] for k in("Grant","Handover","Phase","GrantFormat")}),separators=(",",":"),ensure_ascii=False).encode()).hexdigest()
fx=json.loads(t);fx["current"]=10;fx["fingerprints"]["10"]=fpv
for r in fx["rows"]:
    if r["format"]==10:r["format"]=11
    elif r["format"]==9 and r["relation"]=="invalid":r["format"]=10
    elif r["format"]==9:print("REVIEW row format 9:",r["name"])
wr(fp,json.dumps(fx,indent=1,ensure_ascii=False)+"\n")
print("\n".join(touched))
if DRY:
    for row in MISS:print("DRIFT",row)
    print("dry:",len(MISS),"substitutions do not match, nothing written")
else:
    for path,text in OV.items():open(path,"w",encoding="utf-8").write(text)
    if REGEN:subprocess.run(["bun",REGEN],check=True)
