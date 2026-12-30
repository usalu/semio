"""🛰️ Builds `stage-typecheck-on-workers-stage` on `empty-runs-are-red-stage`: `repo stage typecheck` offers its scripts to a worker first and prepares an overlay on this machine only when none answered. Usage: python3 -I stage-typecheck-on-workers-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H=os.path.expanduser('~/.local/share/semio/');N='stage-typecheck-on-workers-stage';S=H+N+'/';UNDER='empty-runs-are-red-stage';LAYERS=[H+UNDER+'/tree/',R]
G='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/';bases={}
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base')
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(next(r for r in LAYERS if os.path.exists(r+p))+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
edit(G+'🟦️.ts',
 ('/** 🔬️ `repo stage typecheck`: type-checks the named files','''/** 📨️ Asks one worker for the type check of the staged text and waits for its answer: nothing when this run has no fleet, when a script is deleted and no file is named (only an overlay knows its importers), or when no worker answered; then this machine checks.
 * @see ../🛰️remote/🟦️.ts `landRemoteFleetV1` */
async function stageTypecheckAnswerV1(request:StageRunRequestV1,ports:StageRunPortsV1,policy:LandPolicyV1):Promise<Readonly<{passed:boolean;lines:readonly string[]}>|undefined>{
 if(ports.remote===undefined&&(ports.typecheck!==undefined||request.environment[policy.gates.remote.variable]==="never"))return undefined;
 const port=ports.remote===undefined?landRemoteFleetV1(request.root,request.environment,{},policy):ports.remote??undefined;
 if(port===undefined)return undefined;
 const changeset=landChangesetV1(realpathSync(request.directory),policy),script=(path:string):boolean=>policy.gates.scriptExtensions.some(extension=>path.endsWith(extension)),scripts=changeset.entries.filter(entry=>script(entry.path));
 const files=request.files.length?stageNamedV1(request,changeset,policy):scripts.some(entry=>entry.op==="delete")?undefined:scripts.map(entry=>entry.path).sort();
 if(!files?.length)return undefined;
 const notice=request.notice??(()=>{}),text=stagedTextDigestV1(changeset.entries).slice(0,12);
 notice(stageRunTextV1(request.language,"fleet.typecheck.offered",{count:files.length}));
 const answer=await port({gate:{kind:"typecheck",paths:files},changeset,language:request.language,notice,...request.signal?{signal:request.signal}:{}}).catch(()=>undefined);
 if(answer?.kind!=="verdict"){if(!request.signal?.aborted)notice(stageRunTextV1(request.language,"fleet.typecheck.here"));return undefined;}
 return {passed:answer.passed,lines:[stageRunTextV1(request.language,answer.passed?"fleet.typecheck.passed":"fleet.typecheck.failed",{count:files.length,worker:answer.worker,seconds:answer.seconds,text}),...answer.passed?[]:answer.lines]};
}

/** 🔬️ `repo stage typecheck`: asks a worker first and prepares an overlay only when none answered; type-checks the named files'''),
 ('stageRunTextV1(request.language,key,values);\n return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{\n  const named=','''stageRunTextV1(request.language,key,values);
 if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const there=await stageTypecheckAnswerV1(request,ports,ports.policy??readLandPolicyV1());
 if(there!==undefined||request.signal?.aborted)return {version:1,command:"typecheck",stage:request.directory,overlay:"",status:request.signal?.aborted?"cancelled":there!.passed?"passed":"failed",seconds:seconds(begin,now),lines:there?.lines??[]} as StageRunResultV1;
 return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  const named='''))
edit(G+'📖️texts/🔢️counts/🔣️.json',('    "fleet.counted.passed": {\n','''    "fleet.typecheck.offered": {
      "en": "Offering the type check of {count} script(s) to a worker; an overlay is prepared here only when none answers",
      "de": "Biete die Typprüfung von {count} Skript(en) einem Arbeitsrechner an; ein Overlay entsteht hier nur ohne dessen Antwort"
    },
    "fleet.typecheck.here": {
      "en": "No worker answered for the type check: preparing the overlay here",
      "de": "Kein Arbeitsrechner hat die Typprüfung beantwortet: bereite das Overlay hier vor"
    },
    "fleet.typecheck.passed": {
      "en": "types of {count} script(s): passed on {worker} in {seconds} s, staged text {text}",
      "de": "Typen von {count} Skript(en): auf {worker} bestanden, {seconds} s, vorbereiteter Text {text}"
    },
    "fleet.typecheck.failed": {
      "en": "types of {count} script(s): failed on {worker} in {seconds} s, staged text {text}",
      "de": "Typen von {count} Skript(en): auf {worker} gescheitert, {seconds} s, vorbereiteter Text {text}"
    },
    "fleet.counted.passed": {
'''))
new(G+'🛰️fleet/🧪️tests/🔬️typecheck/🟦️.ts','''/** 🔬️ Law: the type check of a stage is a worker's when one answers, and this machine's only when none does; a worker's red is red. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {STAGE_RUN_PROTOCOL_V1,stageTypecheckV1} from "../../../🟦️.ts";
import {landHashV1,readLandPolicyV1} from "../../../../🟦️.ts";
import type {LandRemoteOutcomeV1} from "../../../../🛰️remote/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);},A="🧰️framework/m/a.ts",GONE="🧰️framework/m/gone.ts";
const ANSWERS:Readonly<Record<string,LandRemoteOutcomeV1|"fault"|null>>={green:{kind:"verdict",worker:"g1-m99",seconds:9,passed:true,lines:["No errors"]},red:{kind:"verdict",worker:"g1-m99",seconds:9,passed:false,lines:["a.ts(1,1): error TS1"]},refused:{kind:"unavailable",reason:"no-idle-machine",detail:""},fault:"fault",nobody:null};

for(const row of cases.rows)test(row.name,async()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-types-"));
 try{
  const live=join(directory,"live"),stage=join(directory,"stage"),asked:string[][]=[],old=landHashV1(new TextEncoder().encode("old"));let built=0,checked=0;
  for(const file of [A,GONE])put(live,file,"old");put(live,"MODULE.bazel","");mkdirSync(join(live,".cache"),{recursive:true});put(stage,"tree/"+A,"new");
  writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[A]:old,...row.deletes?{[GONE]:old}:{}},deletes:row.deletes?[GONE]:[]}));
  const answer=ANSWERS[row.answer]!;
  const result=await stageTypecheckV1({root:live,directory:stage,files:row.named?[A]:[],language:"en",environment:{},notice:()=>{}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),
   remote:answer===null?null:async request=>{expect(request.gate.kind).toBe("typecheck");asked.push([...request.gate.paths]);if(answer==="fault")throw Error("lost");return answer;},
   build:async(_root,overlay)=>{built++;put(overlay,A,"new");},typecheck:async()=>{checked++;return {passed:true,lines:[]};}});
  expect({status:result.status,asked:asked.length,built,checked}).toEqual(row.expected as never);
  if(row.expected.asked)expect(asked[0]).toEqual([A]);
  if(row.answer==="red"&&row.expected.asked)expect(result.lines.join("\\n")).toContain("error TS1");
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
''')
row=lambda name,answer,status,asked,here,**more:{"name":name,"answer":answer,"named":more.get("named",False),"deletes":more.get("deletes",False),"expected":{"status":status,"asked":asked,"built":here,"checked":here}}
new(G+'🛰️fleet/🧪️tests/🔬️typecheck/🔣️.json',json.dumps({"rows":[row("a worker's green needs no overlay here","green","passed",1,0),row("a worker's red is red without an overlay here","red","failed",1,0),row("a named file is offered as well","green","passed",1,0,named=True),row("without room on a worker this machine checks","refused","passed",1,1),row("a lost answer is no verdict: this machine checks","fault","passed",1,1),row("a run without a fleet asks nobody","nobody","passed",0,1),row("a deleted script without named files needs the overlay to find its importers","green","passed",0,1,deletes=True)]},ensure_ascii=False,indent=1)+'\n')
json.dump({"version":1,"id":N,"lane":"agent","title":"The type check of a stage runs on a worker first","after":[UNDER],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
