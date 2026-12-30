"""🏷️ Builds `refusal-names-its-cause-stage`: what the scheduler needs so that a machine that takes no gate job says why: its report schema accepts `need.withheld`, its sentences and the ledger sentence name the cause. No machine sends the field yet and the same jobs are admitted as before. Sits on live. Usage: python3 -I refusal-names-its-cause-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='refusal-names-its-cause-stage';S=H+ID+'/'
PENDING=[]
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';E=L+'🌐️remote-execution/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={};after=[]
sha=lambda b:hashlib.sha256(b).hexdigest()
def source(p):
    live=open(R+p,'rb').read()
    for s in PENDING:
        try:d=json.load(open(H+s+'/stage.json'))
        except OSError:continue
        if d['bases'].get(p)==sha(live):
            after.append(s);return open(H+s+'/tree/'+p,'rb').read()
    return live
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=source(p);bases[p]=sha(b);open(S+'base/'+sha(b),'wb').write(b);t=b.decode()
    for a,c,*n in pairs:
        want=n[0] if n else 1
        assert t.count(a)==want,(p[-60:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t);return t
def new(p,t):bases[p]=None;put(p,t)

NEED=E+'🌡️load/🧮️need/🟦️.ts'
edit(NEED,
('''/** 📒️ What the host capacity ledger''','''/** 🙅️ What keeps a machine from taking a gate action by anything but memory. */
export type RemoteExecutionNeedWithheldV1="draining"|"compiler"|"disk"|"cache"|"load";

/** 📒️ What the host capacity ledger'''),
('ledger?:number;limit?:string}>;','ledger?:number;limit?:string;ungrown?:number}>;'),
('''(`admits`: ready, disk, load, not draining)''','''(`admits`; `withheld`, when a worker sends it, names what keeps it from that)'''),
('learned?:Readonly<Partial<Record<RemoteExecutionNeedClassV1,number>>>;ledger?:RemoteExecutionLedgerRoomV1}>;\n\n/** 📻️','learned?:Readonly<Partial<Record<RemoteExecutionNeedClassV1,number>>>;ledger?:RemoteExecutionLedgerRoomV1;withheld?:readonly RemoteExecutionNeedWithheldV1[]}>;\n\n/** 📻️'),
('ledger:input.ledger.roomMegabytes,limit:input.ledger.limit});','ledger:input.ledger.roomMegabytes,limit:input.ledger.limit,...input.ungrownMegabytes?{ungrown:input.ungrownMegabytes}:{}});'),
('key=verdict.verdict==="refuse"?verdict.reason:verdict.verdict,facts=verdict.facts;','facts=verdict.facts,key=verdict.verdict!=="refuse"?verdict.verdict:verdict.reason==="ledger"&&facts.ungrown?"ledger-ungrown":verdict.reason;'),
('ledger:String(facts.ledger??"?"),limit:facts.limit??"?"};','ledger:String(facts.ledger??"?"),limit:facts.limit??"?",ungrown:String(facts.ungrown??0),left:String(Math.max(0,(facts.ledger??0)-(facts.ungrown??0)))};'),
('''/** 🔌️ The refusal reason the remote execution protocol knows for a need refusal''','''/** 🙊️ The sentence for a machine that takes no gate action now, in `language`: the cause it refused one for a moment ago, else what its report names, else that it names nothing (a worker that runs older code).
 * @see ./🧬️schema/🔣️.json */
export function remoteExecutionNeedWithheldTextV1(language:"en"|"de",withheld?:readonly RemoteExecutionNeedWithheldV1[],refused?:string):string{
 const texts=needSchema.definitions.Texts.const[language] as Readonly<Record<string,string>>;
 if(refused!==undefined)return texts["gate-refused"]!.replace("{cause}",refused);
 if(!withheld?.length)return texts["withheld-unknown"]!;
 return texts.withheld!.replace("{causes}",withheld.map(cause=>texts[`cause-${cause}`]).join(", "));
}

/** 🔌️ The refusal reason the remote execution protocol knows for a need refusal'''))

def lines(rows):return ''.join(f'          {json.dumps(k)}: {json.dumps(v,ensure_ascii=False)},\n' for k,v in rows)
EN=[("ledger-ungrown","{class} needs {need} MB, the host capacity ledger of this machine would admit only {ledger} MB for a lent job now ({limit}), less {ungrown} MB for work it runs that is not yet resident: {left} MB; {room} MB are physically free above the floor of {floor} MB"),
("withheld","takes no gate work now: {causes}"),("withheld-unknown","takes no gate work now and gives no cause"),("gate-refused","refused a gate action a moment ago: {cause}"),
("cause-draining","it is draining"),("cause-compiler","its compiler is not ready"),("cause-disk","its disk is full"),("cause-cache","its content cache holds it back"),("cause-load","its CPU load is at the ceiling")]
DE=[("ledger-ungrown","{class} braucht {need} MB, die Kapazitätsbuchung dieser Maschine ließe jetzt nur {ledger} MB für eine geliehene Arbeit zu ({limit}), abzüglich {ungrown} MB für laufende Arbeit, die noch nicht im Speicher liegt: {left} MB; {room} MB sind über der Reserve von {floor} MB physisch frei"),
("withheld","nimmt jetzt keine Gate-Arbeit: {causes}"),("withheld-unknown","nimmt jetzt keine Gate-Arbeit und nennt keinen Grund"),("gate-refused","hat gerade eine Gate-Arbeit abgelehnt: {cause}"),
("cause-draining","sie wird geleert"),("cause-compiler","ihr Compiler ist nicht bereit"),("cause-disk","ihr Datenträger ist voll"),("cause-cache","ihr Inhaltsspeicher hält sie zurück"),("cause-load","ihre CPU-Last ist an der Obergrenze")]
schema=edit(E+'🌡️load/🧮️need/🧬️schema/🔣️.json',
('          "over-grant": "stopped:',lines(EN)+'          "over-grant": "stopped:'),
('          "over-grant": "angehalten:',lines(DE)+'          "over-grant": "angehalten:'))
json.loads(schema)

OWN=E+'🌡️load/🧮️need/🧬️schema/🏷️withheld/🔣️.json'
new(OWN,json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","description":"The field a load report carries beside `NeedReport` of ../../../../../🏃️execution/🧬️schema/🌐️remote-execution.json. It stands apart because native programs embed that file.","type":"array","minItems":1,"items":{"enum":["draining","compiler","disk","cache","load"]},"title":"What keeps the machine from a gate action by anything but memory, absent when nothing does. A worker that runs older code sends none."},ensure_ascii=False,indent=2)+'\n')
edit(E+'🟦️.ts',('import schema from "../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};\n','import shared from "../🏃️execution/🧬️schema/🌐️remote-execution.json" with {type:"json"};\nimport withheld from "./🌡️load/🧮️need/🧬️schema/🏷️withheld/🔣️.json" with {type:"json"};\n'),
 ('const definitions=schema.definitions;\n','/** 🧩️ The schema every program reads, with the causes of a load report (`need.withheld`) that only TypeScript knows.\n * @see ./🌡️load/🧮️need/🧬️schema/🏷️withheld/🔣️.json */\nconst {$schema:_dialect,...causes}=withheld,schema={...shared,definitions:{...shared.definitions,NeedReport:{...shared.definitions.NeedReport,properties:{...shared.definitions.NeedReport.properties,withheld:causes}}}};\nconst definitions=schema.definitions;\n'))

P=E+'🗓️scheduler/⚖️placement/🟦️.ts'
edit(P,
('type RemoteExecutionPropertyV1} from "../../🟦️.ts";','type RemoteExecutionPropertyV1,type RemoteExecutionRefusalV1} from "../../🟦️.ts";'),
('remoteExecutionNeedTextV1,type RemoteExecutionNeedClassV1','remoteExecutionNeedTextV1,remoteExecutionNeedWithheldTextV1,type RemoteExecutionNeedClassV1'),
('offloadedOut:number;refused:number};','offloadedOut:number;refused:number;gateRefused?:RemoteExecutionRefusalV1};'),
('''until its next report, after it refused a gate action for a momentary state of its memory: its other work is not touched. */
 refuseGate(origin:string):void{''','''until its next report, after it refused a gate action for a momentary state of its memory, and keeps the cause for the sentence that names it: its other work is not touched. */
 refuseGate(origin:string,cause:RemoteExecutionRefusalV1):void{'''),
('this.entries.set(origin,{...entry,report:{...entry.report,need:{...entry.report.need,admits:false}}});','this.entries.set(origin,{...entry,gateRefused:cause,report:{...entry.report,need:{...entry.report.need,admits:false}}});'),
('''or that it does not take gate actions now. */''','''or why it takes no gate action now. */'''),
('if(verdict===undefined)return entry?.report.need===undefined?"no report of the need / kein Bericht des Bedarfs":"not ready for gate work / nicht bereit für Gate-Arbeit";',
 '''const need=entry?.report.need;
 if(need===undefined)return "no report of the need / kein Bericht des Bedarfs";
 if(verdict===undefined)return (["en","de"] as const).map(language=>remoteExecutionNeedWithheldTextV1(language,need.withheld,entry!.gateRefused)).join(" / ");'''),
('if(report===undefined||report.need===undefined||!report.need.admits)continue;','if(report===undefined||report.need===undefined||!report.need.admits||report.need.ledger?.roomMegabytes===0)continue;'))

edit(E+'🗓️scheduler/🟦️.ts',('this.load.refuseGate(worker.registration.origin);','this.load.refuseGate(worker.registration.origin,cause);'))

edit(E+'🧪️tests/🧮️need-admission/🟦️.ts',('table.refuseGate("m03");','table.refuseGate("m03","memory");'))

D=E+'🧪️tests/🏷️refusal-cause/'
cause=lambda en,de:{"en":en,"de":de}
new(D+'🔣️.json',json.dumps({
"floorMegabytes":2457,"class":"test-file",
"report":{"version":1,"origin":"g1-m03","platform":{"key":"macos-arm64","os":"macos","arch":"arm64","toolchain":None,"target":None},"capacity":{"cores":10,"memoryMegabytes":16384},"running":0,"queued":0,"pressure":"normal","freeMegabytes":0,"load":1,"headroom":False,"wallMs":0,"worker":{"state":"idle","concurrency":10,"running":0,"sandbox":None,"confinement":None,"network":None},"counters":{"unit":{"localHit":0,"remoteHit":0,"miss":0,"stored":0},"offload":{"out":0,"refused":0,"fellBack":0}},"need":{"admits":True,"availableMegabytes":6000,"floorMegabytes":2457,"swapOutMegabytesPerSecond":0,"warden":None,"background":[]}},
"accepted":[{"withheld":None,"expected":True},{"withheld":["disk","load"],"expected":True},{"withheld":["memory"],"expected":False},{"withheld":[],"expected":False}],
"decisions":[
 {"name":"room 0, smallest need","need":512,"available":9000,"ungrown":0,"ledger":0,"expected":"ledger"},
 {"name":"room 0, smallest need, ungrown memory","need":512,"available":9000,"ungrown":1024,"ledger":0,"expected":"ledger"},
 {"name":"room 0 and physically short","need":512,"available":2800,"ungrown":0,"ledger":0,"expected":"memory"},
 {"name":"753 against 1408 less 1024 not yet resident","need":753,"available":9000,"ungrown":1024,"ledger":1408,"expected":"ledger"},
 {"name":"753 against 1408","need":753,"available":9000,"ungrown":0,"ledger":1408,"expected":"admit"},
 {"name":"753 against 1408 less 512","need":753,"available":9000,"ungrown":512,"ledger":1408,"expected":"admit"}],
"why":[
 {"withheld":["disk","load"],"refused":None,"expected":cause("takes no gate work now: its disk is full, its CPU load is at the ceiling","nimmt jetzt keine Gate-Arbeit: ihr Datenträger ist voll, ihre CPU-Last ist an der Obergrenze")},
 {"withheld":None,"refused":None,"expected":cause("takes no gate work now and gives no cause","nimmt jetzt keine Gate-Arbeit und nennt keinen Grund")},
 {"withheld":None,"refused":"memory","expected":cause("refused a gate action a moment ago: memory","hat gerade eine Gate-Arbeit abgelehnt: memory")},
 {"withheld":["draining"],"refused":"pressure-warn","expected":cause("refused a gate action a moment ago: pressure-warn","hat gerade eine Gate-Arbeit abgelehnt: pressure-warn")}],
"shortage":{"need":1536,"run":{"megabytes":2000,"elapsedMs":1000,"expectedMs":5000},"cases":[
 {"name":"ledger room 0","available":9000,"ledger":0,"withheld":[],"soonest":None,"headroom":False},
 {"name":"ledger room 0 and physically short","available":3000,"ledger":0,"withheld":[],"soonest":None,"headroom":False},
 {"name":"ledger below the need","available":9000,"ledger":1024,"withheld":[],"soonest":4000,"headroom":False},
 {"name":"physically short","available":3000,"ledger":4096,"withheld":[],"soonest":4000,"headroom":False},
 {"name":"withheld by load","available":3000,"ledger":4096,"withheld":["load"],"soonest":None,"headroom":False},
 {"name":"room for it","available":9000,"ledger":4096,"withheld":[],"soonest":None,"headroom":True}]}},indent=1,ensure_ascii=False)+'\n')

new(D+'🐍️.py','''"""🏷️ Independent Python oracle of `🔣️.json`: what keeps a machine from a gate action, that a ledger room of 0 refuses every need, the sentences, and that placement and shortage count stand as they did while the ledger room was part of `admits`. Usage: python3 -I 🐍️.py <schema of the need>"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
T=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Texts"]["const"]
W=json.load(open(sys.argv[2],encoding="utf8"))["definitions"]["NeedReport"]
W["properties"]["withheld"]=json.load(open(sys.argv[3],encoding="utf8"))
FLOOR=F["floorMegabytes"]

def fill(language,key,**values):
    text=T[language][key]
    for name,value in values.items():text=text.replace("{%s}"%name,str(value))
    return text

def decide(row):
    room=row["available"]-FLOOR-row["ungrown"]
    if room<row["need"]:return {"reason":"memory"}
    if row["need"]<=row["ledger"]-row["ungrown"]:return {"reason":"admit"}
    key="ledger-ungrown" if row["ungrown"] else "ledger"
    values={"class":F["class"],"need":row["need"],"ledger":row["ledger"],"limit":"memory","ungrown":row["ungrown"],"left":max(0,row["ledger"]-row["ungrown"]),"room":room,"floor":FLOOR}
    return {"reason":"ledger","en":fill("en",key,**values),"de":fill("de",key,**values)}

def why(row):
    def one(language):
        if row["refused"]:return fill(language,"gate-refused",cause=row["refused"])
        if not row["withheld"]:return fill(language,"withheld-unknown")
        return fill(language,"withheld",causes=", ".join(fill(language,"cause-"+cause) for cause in row["withheld"]))
    return {"en":one("en"),"de":one("de")}

def placed(row):
    need,run=F["shortage"]["need"],F["shortage"]["run"]
    if row["withheld"] or row["ledger"]==0:return {"soonest":None,"headroom":False}
    room=row["available"]-FLOOR
    short=need-room if room<need else max(0,need-row["ledger"])
    return {"soonest":run["expectedMs"]-run["elapsedMs"] if 0<short<=run["megabytes"] else None,"headroom":short==0}

def accepted(row):
    need=dict(F["report"]["need"],**({} if row["withheld"] is None else {"withheld":row["withheld"]}))
    if set(need)-set(W["properties"]) or set(W["required"])-set(need):return False
    rule=W["properties"].get("withheld",{})
    return "withheld" not in need or len(need["withheld"])>=rule["minItems"] and all(cause in rule["items"]["enum"] for cause in need["withheld"])

print(json.dumps({"accepted":[accepted(row) for row in F["accepted"]],"decisions":[decide(row) for row in F["decisions"]],"why":[why(row) for row in F["why"]],"shortage":[placed(row) for row in F["shortage"]["cases"]]}))
''')

new(D+'🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {decideRemoteExecutionNeedV1,remoteExecutionNeedInputV1,remoteExecutionNeedTextV1,remoteExecutionNeedWithheldTextV1,type RemoteExecutionNeedReportV1,type RemoteExecutionNeedWithheldV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import {placementFreeInMillisecondsV1,placementHasHeadroomV1,placementNeedVerdictV1,placementNeedWhyV1,RemoteExecutionLoadTableV1,type PlacementWorkerV1,type RemoteExecutionLoadEntryV1} from "../../🗓️scheduler/⚖️placement/🟦️.ts";
import fixture from "./🔣️.json";

const oracle=()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","🌡️load","🧮️need","🧬️schema","🔣️.json"),join(import.meta.dir,"..","..","..","🏃️execution","🧬️schema","🌐️remote-execution.json"),join(import.meta.dir,"..","..","🌡️load","🧮️need","🧬️schema","🏷️withheld","🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {accepted:boolean[];decisions:{reason:string;en?:string;de?:string}[];why:{en:string;de:string}[];shortage:{soonest:number|null;headroom:boolean}[]};
};
const report=(available:number,ledger:number,withheld:readonly RemoteExecutionNeedWithheldV1[]):RemoteExecutionNeedReportV1=>({admits:withheld.length===0,availableMegabytes:available,floorMegabytes:fixture.floorMegabytes,swapOutMegabytesPerSecond:0,warden:null,background:[],ledger:{roomMegabytes:ledger,limit:"memory"},...withheld.length===0?{}:{withheld}});
const entryOf=(need:ReturnType<typeof report>|object):RemoteExecutionLoadEntryV1=>({report:{version:1,origin:"m03",platform:{key:"k",os:"macos",arch:"arm64",toolchain:"t",target:"x"},capacity:{cores:8,memoryMegabytes:16384},running:0,queued:0,pressure:"normal",freeMegabytes:0,load:1,headroom:false,need,wallMs:0,worker:{state:"idle",concurrency:2,running:0,sandbox:"darwin-sandbox",confinement:"full",network:"denied"},counters:{}} as never,receivedAtMs:0,offloadedIn:0,offloadedOut:0,refused:0});
const WORKER:PlacementWorkerV1={id:"w",name:"n",origin:"m03",properties:[],concurrency:2,running:1,waiting:true,draining:false,refusedUntilMs:0};

test("the report schema accepts a report with the causes and one without them",()=>{
 const want=oracle().accepted;
 fixture.accepted.forEach((row,index)=>{
  const sent={...fixture.report,need:{...fixture.report.need,...row.withheld===null?{}:{withheld:row.withheld}}},check=()=>requireRemoteExecutionShapeV1("LoadReport",sent,"Closed load report required");
  if(row.expected)expect(check).not.toThrow();else expect(check).toThrow();
  expect(want[index]).toBe(row.expected);
 });
});

test("a ledger room of 0 refuses the smallest need, and the ledger sentence names what it subtracts",()=>{
 const want=oracle().decisions;
 fixture.decisions.forEach((row,index)=>{
  const verdict=decideRemoteExecutionNeedV1(remoteExecutionNeedInputV1("test-file",report(row.available,row.ledger,[]),{totalMegabytes:16384,pressure:"normal"},row.ungrown,row.need));
  const reason=verdict.verdict==="refuse"?verdict.reason:verdict.verdict;
  expect({name:row.name,reason}).toEqual({name:row.name,reason:row.expected as never});
  expect(want[index]!.reason).toBe(row.expected);
  if(reason!=="ledger")return;
  for(const language of ["en","de"] as const)expect(remoteExecutionNeedTextV1(language,"test-file",verdict)).toBe(want[index]![language]!);
 });
});

test("a machine that takes no gate action says why, in English and German",()=>{
 const want=oracle().why;
 fixture.why.forEach((row,index)=>{
  for(const language of ["en","de"] as const)expect(remoteExecutionNeedWithheldTextV1(language,(row.withheld??undefined) as never,row.refused??undefined)).toBe(row.expected[language]);
  expect(want[index]).toEqual(row.expected);
 });
 const table=new RemoteExecutionLoadTableV1(60_000,()=>0),fresh=entryOf(report(9000,4096,[])).report;
 table.accept(fresh);table.refuseGate("m03","swap-activity");
 expect(placementNeedWhyV1(WORKER,table.get("m03"),"test-file")).toBe("refused a gate action a moment ago: swap-activity / hat gerade eine Gate-Arbeit abgelehnt: swap-activity");
 table.accept(fresh);
 expect(table.get("m03")!.gateRefused).toBeUndefined();
 expect(placementHasHeadroomV1(WORKER,table.get("m03"),0,0,"test-file")).toBe(true);
});

test("the placement refuses a machine without ledger room for the reason ledger, although its report admits and its memory is free, for every class and for the smallest declared need",()=>{
 const entry=entryOf(report(14000,0,[]));expect(entry.report.need?.admits).toBe(true);
 for(const klass of ["test-file","typecheck","cargo"] as const)for(const declared of [undefined,1,512]){
  const verdict=placementNeedVerdictV1(WORKER,entry,klass,declared);
  expect({klass,declared,verdict:verdict?.verdict,reason:verdict?.verdict==="refuse"?verdict.reason:undefined}).toEqual({klass,declared,verdict:"refuse",reason:"ledger"});
  expect(placementHasHeadroomV1(WORKER,entry,0,declared??0,klass)).toBe(false);
 }
 expect(placementNeedVerdictV1(WORKER,entryOf(report(14000,8192,[])),"test-file",512)?.verdict).toBe("admit");
});

test("placement and shortage count stand as they did while the ledger room was part of admits",()=>{
 const want=oracle().shortage,{need,run,cases}=fixture.shortage;
 cases.forEach((row,index)=>{
  const entry=entryOf(report(row.available,row.ledger,row.withheld as never)),table={get:()=>entry};
  const got={soonest:placementFreeInMillisecondsV1({id:"o",platform:[],tried:new Set<string>(),requester:undefined,peakMegabytes:need,needClass:"test-file"},[WORKER],table,0,()=>[run])??null,headroom:placementHasHeadroomV1(WORKER,entry,0,need,"test-file")};
  expect({name:row.name,...got}).toEqual({name:row.name,soonest:row.soonest,headroom:row.headroom});
  expect(want[index]).toEqual(got);
 });
});
''')
new(D+'🗣️sentence.test.ts','''/** 🗣️ Law by behaviour alone, so the same bytes are red on a text without the rule: a machine that refused a gate job is named with its cause, and a report that names causes is accepted.
 * @see ../../🗓️scheduler/⚖️placement/🟦️.ts `placementNeedWhyV1` */
import {expect,test} from "bun:test";
import {requireRemoteExecutionShapeV1} from "../../🟦️.ts";
import {placementNeedWhyV1,RemoteExecutionLoadTableV1} from "../../🗓️scheduler/⚖️placement/🟦️.ts";
import fixture from "./🔣️.json";

test("the sentence about a machine that refused a gate job names the cause it gave",()=>{
 const table=new RemoteExecutionLoadTableV1(60_000,()=>0);table.accept(fixture.report as never);
 (table.refuseGate as (origin:string,cause:string)=>void).call(table,fixture.report.origin,"swap-activity");
 expect(placementNeedWhyV1({committedMegabytes:0},table.get(fixture.report.origin),"test-file")).toContain("swap-activity");
});
test("a report that names what withholds the machine is accepted",()=>{
 const named=fixture.accepted.find(row=>row.expected&&row.withheld!==null)!;
 expect(()=>requireRemoteExecutionShapeV1("LoadReport",{...fixture.report,need:{...fixture.report.need,withheld:named.withheld}},"Closed load report required")).not.toThrow();
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"The scheduler says why a machine takes no gate job","after":sorted(set(after)),"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files, after',sorted(set(after)))
