"""📮️ Builds `workers-name-what-withholds-stage`: a worker sends what keeps it from a gate job and no longer folds its ledger room into `admits`; the same jobs are admitted as before. Lands after `refusal-names-its-cause-stage`, whose scheduler accepts the field. Layers on the pending stages that touch the same lines until they are landed. Usage: python3 -I workers-name-what-withholds-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='workers-name-what-withholds-stage';S=H+ID+'/'
FIRST='refusal-names-its-cause-stage'
PENDING=['held-back-counts-rounds-stage',FIRST]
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
('facts:Readonly<{admits:boolean;floorMegabytes:number;','facts:Readonly<{withheld:readonly RemoteExecutionNeedWithheldV1[];floorMegabytes:number;'),
('return {admits:facts.admits,','return {admits:facts.withheld.length===0,...facts.withheld.length===0?{}:{withheld:facts.withheld},'),
('''/** 🙊️ The sentence''','''/** 🧺️ The things that keep a machine from a gate action, of those that are true, in a fixed order. Memory is none of them: the decision judges it, the ledger room included. Pure.
 * @see ../../🧪️tests/📮️withheld/🐍️.py */
export function remoteExecutionNeedWithheldV1(facts:Readonly<Partial<Record<RemoteExecutionNeedWithheldV1,boolean>>>):readonly RemoteExecutionNeedWithheldV1[]{
 return (["draining","compiler","disk","cache","load"] as const).filter(cause=>facts[cause]===true);
}

/** 🙊️ The sentence'''))

agent=source(E+'🛰️agent/🟦️.ts').decode()
hold='hold=held()' in agent
old=('admits=!draining&&hold===undefined&&' if hold else 'admits=!draining&&')+'(options.ready===undefined||options.ready())&&diskWhy===undefined&&!remoteExecutionLoadSaturatedV1(current.host)&&ledger.roomMegabytes>0;'
edit(E+'🛰️agent/🟦️.ts',
('remoteExecutionNeedTextV1,type RemoteExecutionLedgerRoomV1','remoteExecutionNeedTextV1,remoteExecutionNeedWithheldV1,type RemoteExecutionLedgerRoomV1'),
('(current:RemoteExecutionHostViewV1,admits:boolean,ledger?','(current:RemoteExecutionHostViewV1,withheld:ReturnType<typeof remoteExecutionNeedWithheldV1>,ledger?'),
('remoteExecutionNeedReportV1({admits,','remoteExecutionNeedReportV1({withheld,'),
('needReport(current,true)','needReport(current,[])'),
(old,'withheld=remoteExecutionNeedWithheldV1({draining,compiler:options.ready!==undefined&&!options.ready(),disk:diskWhy!==undefined,'+('cache:hold!==undefined,' if hold else '')+'load:remoteExecutionLoadSaturatedV1(current.host)});'),
('need:needReport(current,admits,ledger)','need:needReport(current,withheld,ledger)'))

edit(E+'🌡️load/📣️refusal/🟦️.ts',
('(`need.ledger`, `gateWhy`)','(`need.ledger`, `need.withheld`, `gateWhy`)'),
('need?:Readonly<{ledger?:unknown}>;','need?:Readonly<{ledger?:unknown;withheld?:unknown}>;'),
('...report.need?.ledger===undefined?[]:["need.ledger"],','...report.need?.ledger===undefined?[]:["need.ledger"],...report.need?.withheld===undefined?[]:["need.withheld"],'))

edit(E+'🧪️tests/🧮️need-admission/🟦️.ts',('const base={admits:true,','const base={withheld:[],'))
edit(E+'🧪️tests/🎟️lease/🟦️.ts',('remoteExecutionNeedReportV1({admits:true,','remoteExecutionNeedReportV1({withheld:[],',3))

D=E+'🧪️tests/📮️withheld/'
new(D+'🔣️.json',json.dumps({
"withheld":[{"facts":{},"expected":[]},{"facts":{"draining":True},"expected":["draining"]},{"facts":{"load":True,"disk":True},"expected":["disk","load"]},{"facts":{"load":True,"cache":True,"disk":True,"compiler":True,"draining":True},"expected":["draining","compiler","disk","cache","load"]},{"facts":{"disk":False},"expected":[]}],
"before":[{"withheld":None,"expected":True},{"withheld":["disk"],"expected":False}]},indent=1)+'\n')
new(D+'🐍️.py','''"""📮️ Independent Python oracle of `🔣️.json`: what keeps a machine from a gate job, and that a scheduler whose report schema does not know `withheld` yet refuses a report that carries it. Usage: python3 -I 🐍️.py <schema of the wire>"""
import json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
F=json.load(open(os.path.join(HERE,"🔣️.json"),encoding="utf8"))
W=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["NeedReport"]
NEED=json.load(open(os.path.join(HERE,"..","🏷️refusal-cause","🔣️.json"),encoding="utf8"))["report"]["need"]
BEFORE=set(W["properties"])-{"withheld"}
order=["draining","compiler","disk","cache","load"]

def before(row):
    need=dict(NEED,**({} if row["withheld"] is None else {"withheld":row["withheld"]}))
    return W["additionalProperties"] is not False or not set(need)-BEFORE

print(json.dumps({"withheld":[[cause for cause in order if row["facts"].get(cause)] for row in F["withheld"]],"before":[before(row) for row in F["before"]]}))
''')
new(D+'🟦️.ts','''import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {remoteExecutionNeedReportV1,remoteExecutionNeedWithheldV1} from "../../🌡️load/🧮️need/🟦️.ts";
import {remoteExecutionOptionalFieldsV1} from "../../🌡️load/📣️refusal/🟦️.ts";
import schema from "../../../🏃️execution/🧬️schema/🌐️remote-execution.json";
import sent from "../🏷️refusal-cause/🔣️.json";
import fixture from "./🔣️.json";

const oracle=()=>{
 const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","..","..","🏃️execution","🧬️schema","🌐️remote-execution.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout) as {withheld:string[][];before:boolean[]};
};

test("the report names what keeps a machine from a gate job and admits exactly when nothing does",()=>{
 const want=oracle().withheld;
 fixture.withheld.forEach((row,index)=>{
  const got=remoteExecutionNeedWithheldV1(row.facts);
  expect(got).toEqual(row.expected as never);expect(want[index]).toEqual(row.expected);
  const need=remoteExecutionNeedReportV1({withheld:got,floorMegabytes:2457,host:{availableMegabytes:6000,swapOutMegabytesPerSecond:0},warden:null,nowMs:0,staleMilliseconds:1,ledger:{roomMegabytes:0,limit:"memory"}});
  expect(need.admits).toBe(row.expected.length===0);expect(need.withheld).toEqual(row.expected.length===0?undefined:got);
  expect(remoteExecutionOptionalFieldsV1({need})).toEqual(row.expected.length===0?["need.ledger"]:["need.ledger","need.withheld"]);
 });
});

test("a scheduler with the report schema as it was before refuses a report that carries the causes",()=>{
 const before=structuredClone(schema) as unknown as {definitions:{NeedReport:{properties:Record<string,unknown>}}};
 delete before.definitions.NeedReport.properties.withheld;
 const want=oracle().before;
 fixture.before.forEach((row,index)=>{
  const report={...sent.report,need:{...sent.report.need,...row.withheld===null?{}:{withheld:row.withheld}}};
  expect(validateJsonSchemaSubset({$ref:"#/definitions/LoadReport"},report,before as never).length===0).toBe(row.expected);
  expect(want[index]).toBe(row.expected);
 });
});
''')
new(D+'📣️optional.test.ts','''/** 📣️ Law by behaviour alone, so the same bytes are red on a text without the rule: a report with causes names the field an older scheduler does not know.
 * @see ../../🌡️load/📣️refusal/🟦️.ts */
import {expect,test} from "bun:test";
import {remoteExecutionOptionalFieldsV1} from "../../🌡️load/📣️refusal/🟦️.ts";

test("the causes of a report are named among the optional fields",()=>{expect(remoteExecutionOptionalFieldsV1({need:{withheld:["load"]}} as never)).toEqual(["need.withheld"]);});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"Workers send what keeps them from a gate job","after":sorted(set(after)|{FIRST}),"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files, after',sorted(set(after)|{FIRST}),'hold',hold)
