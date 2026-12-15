"""Makes `Grant.priority` required and gives a foreign holder its own class, after LANDED and after the format-10 fold (it works on the folded and the unfolded tree): every edit is computed in memory, `--dry` reports each substitution that does not match and writes nothing; otherwise all files are written together and the runtime subset is regenerated with `REGEN=<bun script>`."""
import json,os,subprocess,sys
ARGS=[a for a in sys.argv[1:] if not a.startswith("--")]
DRY="--dry" in sys.argv
ROOT=ARGS[0] if ARGS else "/Users/ueli/Documents/semio"
HC=ROOT+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
OV,MISS={},[]
def rd(p):return OV[p] if p in OV else open(p,encoding="utf-8").read()
def sub(rel,pairs):
    p=HC+rel;t=rd(p)
    for o,n,*c in pairs:
        c=c[0] if c else 1
        if t.count(o)!=c:
            MISS.append((rel,o[:90],t.count(o)));continue
        t=t.replace(o,n)
    OV[p]=t
sp="🧬️schema/🔣️.json";t=rd(HC+sp)
a="        \"admittedAtMs\",\n        \"observedMegabytes\",\n        \"pid\","
if t.count(a)!=1:MISS.append((sp,"required",t.count(a)))
else:t=t.replace(a,"        \"admittedAtMs\",\n        \"observedMegabytes\",\n        \"priority\",\n        \"pid\",")
g=t.index('    "Grant": {');i=t.index('"priority": {',g);j=t.index('"enum": [',i);k=t.index(']',j)
ENUM=["batch","interactive","speculative","lent","top","foreign"]
t=t[:j]+'"enum": [\n'+",\n".join('            "'+name+'"' for name in ENUM)+'\n          ]'+t[k+1:]
i=t.index('"description"',j);d=t.index('"',i+len('"description": "'))
j=i+len('"description": "')
while t[d-1]=="\\":d=t.index('"',d+1)
t=t.replace(" A grant without the field counts as batch when its operation is `command`.","",1) if False else t
t=t[:d]+" A grant that the evaluator stands in for (a light-lane start, a lent loan) carries the priority of the request it stands for. The request classes `lent` and `top` are carried as they are. Only a holder of another system, for which no request exists, has the fixed class `foreign`: this gate cannot rank it, so it is never lent from, never taken back and ranks after every class of ours when victims are chosen."+t[d:]
t=t.replace(" A grant without the field counts as batch when its operation is `command`.","")
json.loads(t);OV[HC+sp]=t
sub("📏️decision/🟦️.ts",[
 ('priority?:"batch"|"interactive"|"speculative";','priority:"batch"|"interactive"|"speculative"|"lent"|"top"|"foreign";'),
 ('observedMegabytes:null,pid:wholeV1(pid)','observedMegabytes:null,priority:"foreign" as const,pid:wholeV1(pid)'),
 ('waiter.pid,...waiter.startMs===undefined?{}:{startMs:waiter.startMs},bootAtMs:0,holder,','waiter.pid,...waiter.startMs===undefined?{}:{startMs:waiter.startMs},bootAtMs:0,priority:waiter.request.priority,holder,'),
 ('\n const request:HostRequestV1={id:grant.id,operation:grant.operation,priority:grant.priority??"batch",','\n if(grant.priority==="foreign")return false;\n const request:HostRequestV1={id:grant.id,operation:grant.operation,priority:grant.priority,'),
 ('!["batch","speculative"].includes(grant.priority??(grant.operation==="command"?"batch":"interactive"))','!["batch","speculative"].includes(grant.priority)')])
sub("🎫️gate/🟦️.ts",[
 ('...request.priority==="lent"?{}:{priority:request.priority==="speculative"?"batch":request.priority},','...{priority:request.priority==="speculative"?"batch":request.priority},'),
 ('admittedAtMs:at,observedMegabytes:null,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs},bootAtMs:hostGrantBootAtV1(directory,at),checkout:process.cwd(),','admittedAtMs:at,observedMegabytes:null,priority:request.priority,pid,...holder===undefined?holderStartV1(pid):{startMs:holder.startMs},bootAtMs:hostGrantBootAtV1(directory,at),checkout:process.cwd(),')])
sub("⛓️hold-and-wait/🟦️.ts",[
 ('then `batch` (0), then every other class (1);','then `batch` and `lent` (0), then `interactive` and `top` (1), and a `foreign` holder, which we cannot rank and so never take back before our own work, last (2);'),
 ('const priority=grant.priority??(grant.operation==="command"?"batch":"interactive");return priority==="speculative"?-1:priority==="batch"?0:1;};','return ({speculative:-1,lent:0,batch:0,interactive:1,top:1,foreign:2} as const)[grant.priority];};'),
 ('Pick<HostGrantV1,"priority"|"operation">','Pick<HostGrantV1,"priority">')])
sub("🎫️gate/🟦️.ts",[
 ('ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined&&row.id!==request.id).map((row):HostLadderGrantV1=>({id:row.id,class:hostLadderClassV1(row.priority??(row.operation==="command"?"batch":"interactive"))??"batch",','ledger.filter(row=>row.lentSinceMs===undefined&&row.nestedIn===undefined&&row.id!==request.id&&row.priority!=="foreign").map((row):HostLadderGrantV1=>({id:row.id,class:hostLadderClassV1(row.priority)!,')])
sub("📏️decision/🦀️.rs",[('"operation":"command","jobs":row["jobs"],"cpu":1,"reservedMegabytes":row["reservedMegabytes"],"admittedAtMs":now,"observedMegabytes":row["reservedMegabytes"],"pid":0','"operation":"command","jobs":row["jobs"],"cpu":1,"reservedMegabytes":row["reservedMegabytes"],"admittedAtMs":now,"observedMegabytes":row["reservedMegabytes"],"priority":waiters.iter().find(|waiter|waiter["request"]["id"]==row["id"]).expect("a light-lane decision names a waiter")["request"]["priority"].clone(),"pid":0')])
sub("📏️decision/🤲️lend/🦀️.rs",[('"observedMegabytes":null,"pid":source["pid"],"bootAtMs":0,"holder":loan.holder}','"observedMegabytes":null,"priority":request["priority"].clone(),"pid":source["pid"],"bootAtMs":0,"holder":loan.holder}')])
sub("🎫️gate/📂️roster/🦀️.rs",[('"admittedAtMs": whole(&row["admittedAtMs"]).unwrap_or(modified_ms), "observedMegabytes": null,','"admittedAtMs": whole(&row["admittedAtMs"]).unwrap_or(modified_ms), "observedMegabytes": null, "priority": "foreign",')])
sub("📏️decision/🧗️ladder/🦀️.rs",[
 ('/// 🎯️ How hold-and-wait ranks a grant as a victim: speculative first (-1), batch and unnamed next (0), every other class last (1).\npub fn victim_rank(priority: Option<&str>, operation: &str) -> Number {\n    match priority.unwrap_or(if operation == "command" { "batch" } else { "interactive" }) {\n        "speculative" => -1.,\n        "batch" => 0.,\n        _ => 1.,\n    }\n}','/// 🎯️ How hold-and-wait ranks a grant as a victim: speculative first (-1), batch next (0), interactive (1), a foreign holder, which this gate cannot rank, last (2).\npub fn victim_rank(priority: &str) -> Number {\n    match priority {\n        "speculative" => -1.,\n        "batch" | "lent" => 0.,\n        "interactive" | "top" => 1.,\n        _ => 2.,\n    }\n}')])
sub("📏️decision/🤲️lend/🦀️.rs",[
 ('        let default=if grant.text("operation")=="command"{"batch"}else{"interactive"};\n',''),
 ('||grant.named("priority").unwrap_or(default)!="batch"||','||!matches!(grant.text("priority"),"batch"|"speculative")||')])
sub("🧪️tests/🧗️ladder/🐍️.py",[
 ('    name = row["priority"] or ("batch" if row["operation"] == "command" else "interactive")\n    return -1 if name == "speculative" else 0 if name == "batch" else 1','    return {"speculative": -1, "lent": 0, "batch": 0, "interactive": 1, "top": 1, "foreign": 2}[row["priority"]]')])
sub("🧪️tests/🧗️ladder/🦀️.rs",[('victim_rank(row["priority"].as_str(), row["operation"].as_str().unwrap())','victim_rank(row["priority"].as_str().unwrap())')])
sub("🧪️tests/🧗️ladder/🟦️.ts",[
 ('const grant={priority:(row.priority??undefined) as HostGrantV1["priority"],operation:row.operation};','const grant={priority:row.priority as HostGrantV1["priority"]};'),
 ('hostVictimRankV1(grant),row.operation)','hostVictimRankV1(grant),row.priority)'),('expected.victimRank[at],row.operation)','expected.victimRank[at],row.priority)'),
 ('takes speculative grants back first, then batch, then every other class, like the oracle','takes speculative grants back first, then batch, then interactive and a foreign holder last, like the oracle')])
fx="🧪️tests/🧗️ladder/🧫️fixtures/🔣️.json";doc=json.loads(rd(HC+fx))
doc["victimRank"]=[{"priority":"speculative","expect":-1},{"priority":"lent","expect":0},{"priority":"batch","expect":0},{"priority":"interactive","expect":1},{"priority":"top","expect":1},{"priority":"foreign","expect":2}]
OV[HC+fx]=json.dumps(doc,indent=1,ensure_ascii=False)+"\n"
for row in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"fixture-edits.json"),encoding="utf-8")):sub(row["file"],[(row["old"],row["new"],row["count"])])
if DRY or MISS:
    for row in MISS:print("DRIFT",row)
    print("dry:" if DRY else "refused:",len(MISS),"substitutions do not match, nothing written");sys.exit(1 if MISS else 0)
for p,t in OV.items():open(p,"w",encoding="utf-8").write(t)
if os.environ.get("REGEN"):subprocess.run(["bun",os.environ["REGEN"]],check=True)
print("written",len(OV),"files")
