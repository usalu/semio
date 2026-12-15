"""Reverts the format-10 fold and Grant.priority-required to the format-9 shape (flight 88 re-applies apply.py). Reference of the format-9 files: TREE (a pre-fold copy). --dry writes nothing."""
import json,os,re,shutil,subprocess,sys
DRY="--dry" in sys.argv
ROOT="/Users/ueli/Documents/semio"
TREE="/private/tmp/claude-501/s/321433564497/scratchpad/tree"
F=ROOT+"/🧰️framework/"
HC=F+"🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
THC=TREE+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
OV={};MISS=[];COPY=[]
def rd(p):return OV[p] if p in OV else open(p,encoding="utf-8").read()
def sub(rel,pairs):
    p=HC+rel;t=rd(p)
    for o,n,*c in pairs:
        c=c[0] if c else 1
        if t.count(o)!=c:MISS.append((rel[-40:],o[:90],t.count(o)));continue
        t=t.replace(o,n)
    OV[p]=t
def cp(rel):COPY.append(rel)
T=THC
tree_schema=json.load(open(THC+"🧬️schema/🔣️.json",encoding="utf-8"))
sp="🧬️schema/🔣️.json";t=rd(HC+sp)
a=t.index('    "Grant": {');b=t.index('    "GrantStats": {')
tg=open(THC+sp,encoding="utf-8").read()
ta=tg.index('    "GrantLadder": {');tb=tg.index('    "GrantStats": {')
ladder=tg[ta:tb]
ladder=ladder.replace('''        "priority": {
          "const": "speculative",
          "description": "Optional: the class of the grant when it is speculative. The row keeps `batch` so that an older process reads it as a batch grant."
        },''','''        "priority": {
          "enum": ["speculative", "lent", "top", "foreign"],
          "description": "Optional: the class of the grant when its row cannot carry it: `speculative`, `lent`, `top` or `foreign`. The row keeps `batch` (`interactive` for `top`) so that an older process reads it as a grant of a class it knows."
        },''')
assert '"enum": ["speculative"' in ladder
t=t[:b]+ladder+t[b:]
g=t.index('    "Grant": {')
req="        \"observedMegabytes\",\n        \"priority\",\n        \"pid\","
assert t.count(req)==1
t=t.replace(req,"        \"observedMegabytes\",\n        \"pid\",")
g=t.index('    "Grant": {');i=t.index('"priority": {',g);j=t.index('"enum": [',i);k=t.index(']',j)
t=t[:j]+'"enum": [\n            "batch",\n            "interactive"\n          ]'+t[k+1:]
m=t.index('"description"',j);q=t.index('"',m+len('"description": "'))
while t[q-1]=="\\":q=t.index('"',q+1)
od=tree_schema["definitions"]["Grant"]["properties"]["priority"]["description"]
t=t[:m]+'"description": '+json.dumps(od,ensure_ascii=False)+t[q+1:]
s=t.index('        "pausable": {',m);e=t.index('"servingSinceMs"',s);e=t.index('\n        },\n',e)+len('\n        },\n')
t=t[:s]+t[e:]
t=t.replace('    "/definitions/Grant",\n','    "/definitions/Grant",\n    "/definitions/GrantLadder",\n',1) if '"/definitions/GrantLadder"' not in t else t
assert '"/definitions/GrantLadder"' in t
t=t.replace('        "needSuffix": ".need",\n','        "needSuffix": ".need",\n        "ladderSuffix": ".ladder",\n',1)
assert '"ladderSuffix"' in t
json.loads(t);OV[HC+sp]=t
rs="🎫️gate/📜️receipt/🧬️schema/🔣️.json";t=rd(HC+rs);assert t.count('        ".need"\n')==1
OV[HC+rs]=t.replace('        ".need"\n','        ".need",\n        ".ladder"\n');json.loads(OV[HC+rs])
sub("📏️decision/🟦️.ts",[('|"Grant"|"WaitProgress"','|"Grant"|"GrantLadder"|"WaitProgress"')])
p=HC+"🧗️ladder/🟦️.ts";t=rd(p)
tl=open(THC+"🧗️ladder/🟦️.ts",encoding="utf-8").read()
a=tl.index("/** 📎️ What the ladder keeps");b=tl.index("/** 🍽️ Whether a grant may be marked serving now")
blk=tl[a:b]
blk=blk.replace('export type HostGrantLadderV1=Readonly<{priority?:"speculative";','export type HostGrantLadderV1=Readonly<{priority?:"speculative"|"lent"|"top"|"foreign";')
blk=blk.replace('const {pausable,heavy,servingSinceMs,...rest}=grant,speculative=grant.priority==="speculative",ladder:HostGrantLadderV1={...speculative?{priority:"speculative" as const}:{},','const {pausable,heavy,servingSinceMs,...rest}=grant,carried=grant.priority==="speculative"||grant.priority==="lent"||grant.priority==="top"||grant.priority==="foreign"?grant.priority:undefined,ladder:HostGrantLadderV1={...carried===undefined?{}:{priority:carried},')
blk=blk.replace('return{row:speculative?{...rest,priority:"batch"}:rest,','return{row:carried===undefined?rest:{...rest,priority:carried==="top"?"interactive":"batch"},')
assert "carried" in blk and "interactive" in blk
k=t.index("/** 🍽️ Whether a grant may be marked serving now")
t=t[:k]+blk+t[k:]
d=t.index("/** 🧗️ The class a request declares in its grant row");e=t.index("export const hostGrantDeclaredV1");e=t.index("\n\n",e)+2
t=t[:d]+t[e:]
t=t.replace('import {type HostClassPreemptPolicyV1,type HostGrantV1} from','import {requireHostCapacityV1,type HostClassPreemptPolicyV1,type HostGrantV1} from',1)
OV[p]=t
sub("🎫️gate/🟦️.ts",[
 ('import {hostGrantDeclaredV1,hostGrantMayServeV1,hostLadderClassV1,planHostClassPreemptionV1,resumeHostClassPauseV1,type HostLadderGrantV1}','import {hostGrantMayServeV1,hostLadderClassV1,planHostClassPreemptionV1,requireHostGrantV1,resumeHostClassPauseV1,splitHostGrantLadderV1,type HostLadderGrantV1}'),
 (' const rows=[[formatPath(directory,grant.id),{format:protocol.grantFormat}] as const,[grantPath(directory,grant.id),grant] as const];',' const {row,ladder}=splitHostGrantLadderV1(grant);\n const rows=[...ladder===undefined?[]:[[ladderPath(directory,grant.id),ladder] as const],[formatPath(directory,grant.id),{format:protocol.grantFormat}] as const,[grantPath(directory,grant.id),row] as const];'),
 ('const publish=(next:HostGrantV1):void=>{if(holding)writeJson(path,next);state=next;};','const publish=(next:HostGrantV1):void=>{if(holding){const {row,ladder}=splitHostGrantLadderV1(next);if(ladder===undefined)try{unlinkSync(ladderPath(directory,held.id));}catch{}else writeJson(ladderPath(directory,held.id),ladder);writeJson(path,row);}state=next;};'),
 ('try{unlinkSync(statsPath(directory,held.id));}catch{}try{unlinkSync(hostGrantControlPathV1(directory,held.id,"serve"))','try{unlinkSync(statsPath(directory,held.id));}catch{}try{unlinkSync(ladderPath(directory,held.id));}catch{}try{unlinkSync(hostGrantControlPathV1(directory,held.id,"serve"))'),
 ('const offeredGrant:HostGrantV1=requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id','const offeredGrant:HostGrantV1={...requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id'),
 ('...hostGrantDeclaredV1(request),...request.operation==="graph-plan"','...request.priority==="lent"?{}:{priority:request.priority==="speculative"?"batch":request.priority},...request.operation==="graph-plan"'),
 ('host.availableMegabytes)},...hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request})?{heavy:true}:{}});','host.availableMegabytes)}}),...request.pausable===true?{pausable:true}:{},...hostHeavyWaiterV1(policy,Math.max(0,host.totalMegabytes-evaluation.floorMegabytes),{request})?{heavy:true}:{},...request.priority==="speculative"?{priority:"speculative" as const}:{}};'),
 ('grant=requireHostCapacityV1<HostGrantV1>("Grant",{id:request.id,operation:request.operation,...request.exclusiveKey===undefined?{}:{exclusiveKey:request.exclusiveKey},jobs:decision.jobs','grant=requireHostGrantV1({id:request.id,operation:request.operation,...request.exclusiveKey===undefined?{}:{exclusiveKey:request.exclusiveKey},jobs:decision.jobs')])
OV[HC+"🎫️gate/🟦️.ts"]=OV[HC+"🎫️gate/🟦️.ts"].replace('const grantPath=','const ladderPath=(directory:string,id:string)=>join(directory,"grants",`${id}${protocol.ladderSuffix}`);\nconst grantPath=',1) if "const ladderPath=" not in OV[HC+"🎫️gate/🟦️.ts"] else OV[HC+"🎫️gate/🟦️.ts"]
IMP='import {requireHostGrantV1} from "'
R='requireHostCapacityV1<HostGrantV1>("Grant",'
for rel,imp in(("🎫️gate/🤝️handover/🟦️.ts","../../🧗️ladder/🟦️.ts"),("🔼️upgrade/🟦️.ts","../🧗️ladder/🟦️.ts")):
    p=HC+rel;t=rd(p);assert R in t;t=t.replace(R,"requireHostGrantV1(");lines=t.split("\n");i=max(n for n,l in enumerate(lines) if l.startswith("import "));lines.insert(i+1,IMP+imp+'";');OV[p]="\n".join(lines)
imp='import {mergeHostGrantLadderV1,type HostGrantLadderV1} from "../../🧗️ladder/🟦️.ts";\n'
for rel,pairs in(("🎫️gate/📖️status/🟦️.ts",[(" merged into the row the decision reads;"," and its priority ladder declarations (`<id>.ladder`, schema `GrantLadder`), merged into the row the decision reads;"),(" const grant=row;"," const ladder=readJson(join(directory,\"grants\",`${row.id}.ladder`)),grant=isHostCapacityV1(\"GrantLadder\",ladder)?mergeHostGrantLadderV1(row,ladder as HostGrantLadderV1):row;")]),
 ("🛡️warden/🔁️loop/🟦️.ts",[("row=value as unknown as HostGrantV1,charged=","ladder=readJson(join(folder,`${value.id}.ladder`)),row=(isHostCapacityV1(\"GrantLadder\",ladder)?mergeHostGrantLadderV1(value as unknown as HostGrantV1,ladder as HostGrantLadderV1):value) as unknown as HostGrantV1,charged=")])):
    sub(rel,pairs)
    p=HC+rel;t=rd(p);lines=t.split("\n");i=max(n for n,l in enumerate(lines) if l.startswith("import ") and n<10);lines.insert(i+1,imp.rstrip("\n"));OV[p]="\n".join(lines)
lw=HC+"🛡️warden/🔁️loop/🟦️.ts"
lp=HC+"📏️decision/🤲️lend/🦀️.rs";t=rd(lp);dl='        let default=if grant.text("operation")=="command"{"batch"}else{"interactive"};\n';k=t.index('        if grant.has("lentSinceMs")||!grant.yes("retainReservation")')
OV[lp]=(t[:k]+dl+t[k:]).replace('||!matches!(grant.text("priority"),"batch"|"speculative")||','||grant.named("priority").unwrap_or(default)!="batch"||',1)
for rel in("🎫️gate/📜️receipt/🦀️.rs","🎫️gate/🚪️selection/🦀️.rs","🎫️gate/🧪️tests/🦀️.rs","🧪️tests/🧗️declare-ladder/🟦️.ts","🧪️tests/🧗️declare-ladder/🔣️.json","🧪️tests/🪤️foreign-row/🛑️outdated.test.ts","🧪️tests/🪤️foreign-row/🧫️fixtures/🔣️.json"):cp(rel)
sub("🧪️tests/🧗️ladder/🚪️gate/🟦️.ts",[('test("the row of a speculative pausable grant carries its class and its pausable declaration in format 10"','test("the row of a speculative pausable grant keeps the grant format and priority an older process reads; the ladder lives beside it"'),
 ('  expect(row.priority).toBe("speculative");\n  expect(row.pausable).toBe(true);\n','  expect(row.priority).toBe("batch");\n  expect(row.pausable).toBeUndefined();\n'),
 ('{format:10}','{format:9}\n  expect(read(`${handle.id}.ladder`)).toEqual({priority:"speculative",pausable:true});\n  expect(isHostCapacityV1("GrantLadder",read(`${handle.id}.ladder`))).toBe(true);')])
print("\n".join(os.path.relpath(p,HC) for p in OV));print("COPY",COPY)
if MISS:
    for m in MISS:print("DRIFT",m)
    print("refused: nothing written");sys.exit(1)
if DRY:print("dry ok");sys.exit(0)
for p,t in OV.items():open(p,"w",encoding="utf-8").write(t)
for rel in COPY:shutil.copyfile(THC+rel,HC+rel)
print("written",len(OV),"copied",len(COPY))
