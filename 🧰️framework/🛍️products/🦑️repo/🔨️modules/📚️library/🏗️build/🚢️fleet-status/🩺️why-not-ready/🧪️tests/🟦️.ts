/** 🩺️ Contract: the first blocker of a worker is read from its records in a fixed order and said in English and German, a failed or stalled stage with the cause of its newest timed run; the TypeScript reading equals an independent Python model on the shared cases, and the reader of a real store directory finds the same blocker.
 * @see ../🔣️.json @see ../🧪️cases.json */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import cases from "../🧪️cases.json" with {type:"json"};
import {createFleetSchedulerFallbackV1,fleetBlockerExitV1,fleetBlockerV1,fleetLastCausesV1,fleetReadyRoleV1,fleetSchedulerDeadlineV1,fleetSchedulerKeptV1,fleetWhyNotReadyV1,observeFleetSchedulerV1,readFleetBlockersV1,type FleetBlockerEvidenceV1} from "../🟦️.ts";
import {Database} from "bun:sqlite";
import readySchema from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {readyStageCauseOfRunV1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🔬️stage-cause/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));

test("the selected registration agrees with SQLite and the shared readiness corpus",async()=>{
 const database=new Database(":memory:");
 const oracle=database.query(`select case when ?1 is null then 'unavailable'
  when exists (select 1 from json_each(?1) where json_type(value,'$.origin') is not 'text') then 'invalid'
  when count(*)=0 then 'missing' when count(*)>1 then 'ambiguous'
  when max(json_extract(value,'$.os'))!='["linux"]' or max(json_extract(value,'$.arch'))!='["amd64"]' then 'invalid-platform'
  else 'registered' end as state from json_each(?1) where json_extract(value,'$.origin')=?2`);
 const base=cases.cases.find(row=>row.kind==="ready")!.evidence as FleetBlockerEvidenceV1;
 const blocked=fleetBlockerV1({...base,origin:"g1-retired",retired:{retired:true,probationUntilMs:null}});
 for(const row of cases.schedulerObservations){
  const actual=oracle.get(row.workers===null?null:JSON.stringify(row.workers),row.origin) as {state:string};
  expect(actual.state,row.name).toBe(row.state);
  const work=fleetBlockerV1({...base,origin:row.origin});
  const raw=row.workers?.map(item=>({origin:item.origin,concurrency:1,running:0,properties:[...item.os.map(value=>({name:"OSFamily",value})),...item.arch.map(value=>({name:"Arch",value}))]}));
  let calls=0;
  const result=await observeFleetSchedulerV1([work,blocked],async()=>{
   calls++;
   return raw===undefined?{state:"unavailable"}:{state:"observed",body:{workers:raw}};
  },()=>1001);
  expect(calls,row.name).toBe(1);
  expect<unknown>(result[0]!.observation.scheduler,row.name).toEqual({atMs:1001,state:row.state});
  expect(result[1],row.name).toEqual(blocked);
  expect<number>(fleetBlockerExitV1(result.slice(0,1)),row.name).toBe(row.exit);
 }
 await observeFleetSchedulerV1([blocked],async()=>{throw new Error("local blockers already decide");});
 database.close();
});

test("a draining older process of a restarted worker is not a live registration: the readiness view counts the live one only",async()=>{
 const base=cases.cases.find(row=>row.kind==="ready")!.evidence as FleetBlockerEvidenceV1,work=fleetBlockerV1({...base,origin:"g1-m10"});
 const row=(draining:boolean)=>({origin:"g1-m10",concurrency:1,running:draining?1:0,draining,properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}]});
 const state=async(workers:readonly object[])=>(await observeFleetSchedulerV1([work],async()=>({state:"observed",body:{workers}}),()=>1))[0]!.observation.scheduler!.state;
 expect(await state([row(true),row(false)])).toBe("registered");
 expect(await state([row(false),row(false)])).toBe("ambiguous");
 expect(await state([row(true)])).toBe("missing");
});

test("the blocker equals an independent Python model on every shared case, in both languages, and so do the last causes read from timed runs",()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",here("../🐍️.py"),here("../🔣️.json"),here("../🧪️cases.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {cases:{kind:string;en:string;de:string;binary:unknown}[];lastCauses:unknown[]},expected=model.cases;
 cases.lastCauses.forEach((row,index)=>{expect<unknown>(fleetLastCausesV1(row.timings),row.name).toEqual(row.expected);expect(model.lastCauses[index],row.name).toEqual(row.expected);});
 cases.cases.forEach((row,index)=>{
  const evidence=row.evidence as FleetBlockerEvidenceV1,want=expected[index]!;
  const {kind,en,de,binary}=fleetBlockerV1(evidence);
  expect<string>(kind,row.name).toBe(row.kind);
  expect<unknown>({kind,en,de,binary},row.name).toEqual(want);
  expect({kind:want.kind,en:want.en,de:want.de},row.name).toEqual(row.expected);
  if("binary" in row)expect<unknown>(binary,row.name).toEqual(row.binary);
 });
 expect(new Set(cases.cases.map(row=>row.kind)).size).toBe(15);
});

test("the setup result uses the record timestamp independently of the heartbeat",()=>{
 const database=new Database(":memory:");
 const classify=database.query(`select case when not ?1 then 'absent' when ?2 is null then 'unknown'
  when ?2 > ?3 then 'future' when ?3 - ?2 >= ?4 then 'stale' else 'fresh' end as freshness`);
 const base=cases.cases.find(row=>row.kind==="ready")!.evidence as FleetBlockerEvidenceV1;
 for(const row of cases.readinessObservations){
  const record=Number.isSafeInteger(row.recordUpdatedMs)&&row.recordUpdatedMs!>0?row.recordUpdatedMs:null;
  const hasRecord=row.hasRecord!==false;
  const oracle=classify.get(Number(hasRecord),record,row.atMs,readySchema.definitions.Policy.const.offlineMilliseconds) as {freshness:string};
  expect(oracle.freshness,row.name).toBe(row.freshness);
  const current=fleetBlockerV1({...base,nowMs:row.atMs,heartbeatUpdatedMs:row.heartbeatUpdatedMs,ready:hasRecord?{...base.ready!,updatedMs:row.recordUpdatedMs}:null});
  expect<string>(current.kind,row.name).toBe(row.kind);
  expect<unknown>(current.observation,row.name).toEqual({atMs:row.atMs,recordUpdatedMs:record,heartbeatUpdatedMs:row.heartbeatUpdatedMs,freshness:row.freshness});
 }
 database.close();
});

test("a store directory is read into the same verdict, one worker or all, and a short name resolves",()=>{
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-"));roots.push(store);
 const origin=(name:string,files:Record<string,unknown>)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});for(const [file,value] of Object.entries(files))writeFileSync(join(folder,file),JSON.stringify(file==="ready.json"?{origin:name,state:"ready",platform:"linux",...value as object}:value));};
 const record=(over:object)=>({version:1,updatedMs:999,ready:false,stage:"repo-mcp",stageIndex:2,stageCount:5,refusal:null,reason:{code:"previous-failed"},fault:null,lastFailure:{stage:"repo-mcp",code:"source-transient",fault:"boom"},consentBlocked:null,...over});
 origin("g1-m12",{"ready.json":record({}),"fleet-auth.json":{version:1}});
 origin("g1-m04",{"ready.json":record({ready:true,stage:null,stageIndex:5,lastFailure:null}),"fleet-auth.json":{version:1}});
 origin("g1-m05",{"ready.json":record({ready:true,stage:null,stageIndex:0,lastFailure:null,degraded:{stage:"native",capabilitiesWithheld:["tools","cargo"],fault:"boom"}}),"fleet-auth.json":{version:1}});
 origin("g1-m07",{"fleet-auth.json":{version:1},"retired.json":{retired:true}});
 origin("g1-server",{"fleet-auth.json":{version:1}});
 const all=fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en"});
 expect(all.map(row=>[row.origin,row.kind])).toEqual([["g1-m04","ready"],["g1-m05","degraded"],["g1-m07","retired"],["g1-m12","stage"]]);
 expect(all.find(row=>row.origin==="g1-m05")!.text).toBe("g1-m05: ready but degraded: stage native keeps failing (boom); withholds tools, cargo, retrying in the background.");
 expect(all.find(row=>row.origin==="g1-m12")!.text).toBe("g1-m12: working in stage repo-mcp 2/5; the previous attempt failed: boom");
 const one=fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"de",worker:"m12"});
 expect(fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"de",worker:"m05"})[0]!.text).toBe("g1-m05: bereit, aber eingeschränkt: Stufe native scheitert immer wieder (boom); hält tools, cargo zurück, Wiederholung im Hintergrund.");
 expect(one).toHaveLength(1);expect(one[0]!.text).toBe("g1-m12: arbeitet in Stufe repo-mcp 2/5; der vorige Versuch scheiterte: boom");
 expect(fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en",worker:"m99"})).toEqual([]);
 expect(fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en",worker:"g1-server"})).toEqual([]);
 expect(fleetWhyNotReadyV1({storeRoot:store,nowMs:1000,language:"en",worker:"server"})).toEqual([]);
 origin("g1-m20",{"ready.json":record({ready:true,updatedMs:300000}),"fleet-auth.json":{version:1},"head.json":{}});
 const heartbeat=join(store,"v1","origins","g1-m20","head.json");
 utimesSync(heartbeat,920,920);
 const observed=readFleetBlockersV1({storeRoot:store,nowMs:1000000,worker:"m20"})[0]!;
 expect(observed.kind).toBe("unverified-record");
 expect(observed.en).toContain("the readiness loop is not running: its record is 11 minutes old although the machine reported 1 minutes ago");
 expect(observed.de).toContain("die Bereitschaftsschleife läuft nicht");
 expect(observed.observation).toEqual({atMs:1000000,recordUpdatedMs:300000,heartbeatUpdatedMs:920000,freshness:"stale"});
 origin("g1-m21",{"ready.json":record({ready:true,updatedMs:999999,refusal:{code:"bootstrap-refused",en:"refused",de:"verweigert"}}),"fleet-auth.json":{version:1}});
 const refused=readFleetBlockersV1({storeRoot:store,nowMs:1000000,worker:"g1-m21"})[0]!;
 expect(refused.kind).toBe("refusal");
 expect(refused.en).toContain("bootstrap-refused");
});

test("a store directory names the switch that keeps the readiness role of a worker off, from the role-state record its build agent published, ahead of the stale record, until a readiness record is written after that decision",()=>{
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-roles-"));roots.push(store);
 const origin=(name:string,updatedMs:number,ready:object)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:name,state:"ready",platform:"linux",ready:true,stage:null,stageIndex:5,stageCount:5,refusal:null,reason:null,consentBlocked:null,lastFailure:null,updatedMs}));writeFileSync(join(folder,"roles.json"),JSON.stringify({version:1,pid:4242,agentVersion:"0123456789abcdef",wallMs:2_000_000,roles:{ready}}));};
 origin("g1-m01",1_000_000,{state:"off",switch:"SEMIO_READY",atMs:2_000_000});
 origin("g1-m02",9_990_000,{state:"off",switch:"SEMIO_READY",atMs:2_000_000});
 origin("g1-m03",1_000_000,{state:"started",atMs:2_000_000});
 origin("g1-m04",1_000_000,{state:"off",switch:"SEMIO_ELSEWHERE",atMs:2_000_000});
 const rows=readFleetBlockersV1({storeRoot:store,nowMs:10_000_000});
 expect(rows.map(row=>[row.origin,row.kind])).toEqual([["g1-m01","roles-off"],["g1-m02","ready"],["g1-m03","unverified-record"],["g1-m04","unverified-record"]]);
 expect(rows[0]!.en).toBe("g1-m01: roles switched off by SEMIO_READY=off in the service environment (operator); its build agent starts no readiness role until the switch is removed and the agent is restarted.");
 expect(rows[0]!.de).toBe("g1-m01: Rollen durch SEMIO_READY=off in der Dienstumgebung abgeschaltet (Betreiber); sein Build-Agent startet keine Bereitschaftsrolle, bis der Schalter entfernt und der Agent neu gestartet ist.");
 expect(fleetReadyRoleV1({version:1,roles:{ready:{state:"off",switch:"SEMIO_READY",atMs:5}}})).toEqual({state:"off",switch:"SEMIO_READY",atMs:5});
 expect(fleetReadyRoleV1({version:2,roles:{ready:{state:"off",switch:"SEMIO_READY",atMs:5}}})).toBeNull();
 expect(fleetReadyRoleV1({version:1,roles:{graph:{state:"off",switch:"SEMIO_GRAPH_SERVER",atMs:5}}})).toBeNull();
 const validate=new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Worker"});
 for(const row of rows)expect(validate(JSON.parse(JSON.stringify(row))),JSON.stringify(validate.errors)).toBe(true);
});

test("a store directory reports the sealed fallback of a worker and compares its repo generation with the one the group server reports",()=>{
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-binary-"));roots.push(store);
 const fresh="c".repeat(64),old="d".repeat(64);
 const origin=(name:string,ready:object|null)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");if(ready!==null)writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:name,state:"ready",platform:"linux",ready:true,stage:null,stageIndex:0,stageCount:5,refusal:null,reason:null,consentBlocked:null,lastFailure:null,updatedMs:999999,...ready}));};
 origin("g1-server",{state:"server",generation:fresh});
 origin("g1-m01",{generation:fresh});
 origin("g1-m02",{generation:old});
 origin("g1-m03",{});
 origin("g1-m04",{generation:fresh,fallback:{version:1,source:"sealed",digest:"a".repeat(64),reason:"Cannot find module './🩹️torn/🟦️.ts'"}});
 const rows=readFleetBlockersV1({storeRoot:store,nowMs:1000000});
 expect(rows.map(row=>[row.origin,row.kind,row.binary.state])).toEqual([["g1-m01","ready","current"],["g1-m02","binary-behind","behind"],["g1-m03","ready","unreported"],["g1-m04","sealed-fallback","current"]]);
 expect(rows[1]!.en).toBe(`g1-m02: reports setup ready but runs repo generation ${old.slice(0,12)}, behind the server's ${fresh.slice(0,12)}; it has not adopted the fresh binary.`);
 expect(rows[3]!.de).toContain("läuft aus versiegeltem Code");expect(rows[3]!.en).toContain("Cannot find module");
 expect(readFleetBlockersV1({storeRoot:store,nowMs:1000000,worker:"m02"})[0]!.binary).toEqual({state:"behind",generation:old,expected:fresh});
});

test("the command prints every worker in the language asked for, both when none is resolvable, and its exit code says whether all are ready",async()=>{
 const {runFleetWhyNotReadyCliV1}=await import("../⌨️command/🟦️.ts");
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-cli-"));roots.push(store);
 const folder=join(store,"v1","origins","g1-m03");mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");
 const scheduler=async()=>({state:"observed",body:{workers:[{origin:"g1-m03",concurrency:1,running:0,properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}]}]}} as const);
 const run=async(args:string[],environment:Record<string,string>,nowMs=1)=>{const lines:string[]=[];const code=await runFleetWhyNotReadyCliV1("/nowhere",args,environment,line=>lines.push(line),{storeRoot:store,nowMs,scheduler});return{code,lines};};
 expect(await run(["m03"],{SEMIO_LANGUAGE:"de"})).toEqual({code:1,lines:["g1-m03: hat noch keinen Bereitschaftseintrag veröffentlicht."]});
 expect(await run([],{})).toEqual({code:1,lines:["g1-m03: has published no readiness record yet.","g1-m03: hat noch keinen Bereitschaftseintrag veröffentlicht."]});
 expect((await run(["m99"],{SEMIO_LANGUAGE:"en"})).code).toBe(2);
 const validate=new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Report"});
 expect(Object.keys(schema.errors).sort()).toEqual([...schema.definitions.Report.properties.error.enum].sort());
 for(const [args,code,want] of [[["m03","--json"],1,cases.reports.blocked],[["m99","--json"],2,cases.reports.unknown]] as const){
  const result=await run([...args],{SEMIO_LANGUAGE:"de"});
  expect(result.code).toBe(code);
  expect(result.lines).toHaveLength(1);
  const report:unknown=JSON.parse(result.lines[0]!);
  expect(validate(report),JSON.stringify(validate.errors)).toBe(true);
  expect(report).toEqual(want);
 }
 writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:"g1-m03",state:"ready",platform:"linux",ready:true,updatedMs:1000000}));
 for(const [nowMs,exit,kind] of [[1000000,0,"ready"],[1600000,1,"unverified-record"]] as const){
  const result=await run(["m03","--json"],{},nowMs);
  const report=JSON.parse(result.lines[0]!);
  expect(result.code).toBe(exit);
  expect(validate(report),JSON.stringify(validate.errors)).toBe(true);
  expect(report.workers[0].kind).toBe(kind);
 }
 writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:"different-origin",state:"ready",platform:"linux",ready:true,updatedMs:1000000}));
 const invalid=await run(["m03","--json"],{},1000000);
 expect(invalid.code).toBe(1);
 expect(JSON.parse(invalid.lines[0]!).workers[0].kind).toBe("unverified-record");
});

test("the roster observation makes one bounded GET and stops when cancelled",async()=>{
 const {fleetSchedulerRosterV1}=await import("../../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts");
 const environment={SEMIO_WORKSPACE_ROOT:"/nowhere",SEMIO_REMOTE_EXECUTION_ENDPOINT:"http://127.0.0.1:45100",SEMIO_REMOTE_EXECUTION_SCHEDULER:"http://127.0.0.1:45101"};
 const requests:string[]=[];
 const fetcher=((input:RequestInfo|URL,init?:RequestInit)=>{
  requests.push(`${init?.method??"GET"} ${input}`);
  expect(init?.signal).toBeDefined();
  return Promise.resolve(new Response('{"workers":[]}'));
 }) as typeof fetch;
 expect(await fleetSchedulerRosterV1(environment,{fleet:{fetch:fetcher,observeOnly:true}})).toEqual({state:"observed",body:{workers:[]}});
 expect(requests).toEqual(["GET http://127.0.0.1:45101/status"]);
 const abort=new AbortController();
 let callCount=0,stopped=false;
 const pending=((_input:RequestInfo|URL,init?:RequestInit)=>new Promise<Response>((_accept,reject)=>{
  callCount++;
  init?.signal?.addEventListener("abort",()=>{stopped=true;reject(init.signal!.reason);},{once:true});
  abort.abort();
 })) as typeof fetch;
 expect(await fleetSchedulerRosterV1(environment,{signal:abort.signal,fleet:{fetch:pending,observeOnly:true}})).toEqual({state:"unavailable"});
 expect({callCount,stopped}).toEqual({callCount:1,stopped:true});
});

test("the roster observation authenticates to its endpoint and leaves refusals read-only",async()=>{
 const {remoteCacheFetchV1}=await import("../../../🌐️remote-cache/🛰️fleet/🟦️.ts");
 const root=mkdtempSync(join(tmpdir(),"readiness-transport-"));roots.push(root);
 const endpoint="http://127.0.0.1:45101",environment={SEMIO_REMOTE_CACHE_ENDPOINT:endpoint};
 const requests:string[]=[];
 const base=((input:RequestInfo|URL,init?:RequestInit)=>{
  requests.push(`${input} ${new Headers(init?.headers).get("authorization")}`);
  return Promise.resolve(new Response(null,{status:401}));
 }) as typeof fetch;
 const options={root,base,observeOnly:true,audience:"execution",roleOf:():"submit"=>"submit"} as const;
 await expect(remoteCacheFetchV1(environment,options)(endpoint+"/status")).rejects.toThrow("credentials unavailable");
 const observe=remoteCacheFetchV1({...environment,SEMIO_REMOTE_CACHE_TOKEN:"fixture"},options);
 expect((await observe(endpoint+"/status")).status).toBe(401);
 await expect(observe("http://127.0.0.1:45102/status")).rejects.toThrow("credentials unavailable");
 await expect(observe(endpoint+"/status",{method:"POST"})).rejects.toThrow("Only GET");
 expect(requests).toEqual([`${endpoint}/status Bearer fixture`]);
});

test("the command refuses a partial roster while a valid exact worker lookup stays available",async()=>{
 const {runFleetWhyNotReadyCliV1}=await import("../⌨️command/🟦️.ts");
 const store=mkdtempSync(join(tmpdir(),"capped-readiness-"));roots.push(store);
 const directory=join(store,"v1","origins");
 mkdirSync(directory,{recursive:true});
 for(let index=0;index<=readySchema.definitions.WorkerReadPolicy.const.maximumOrigins;index++)mkdirSync(join(directory,`fleet-peer-${index}`));
 const run=async(words:string[])=>{
  const lines:string[]=[];
  const exit=await runFleetWhyNotReadyCliV1("/nowhere",[...words,"--json"],{},line=>lines.push(line),{storeRoot:store,nowMs:1000000});
  return{exit,report:JSON.parse(lines[0]!)};
 };
 for(const words of [[],["peer-0"]]){
  const {exit,report}=await run(words);
  expect(exit).toBe(2);
  expect(report.workers).toHaveLength(0);
  expect(report).toEqual(cases.reports.observationLimit);
 }
 const exact=await run(["fleet-peer-0"]);
 expect(exact.exit).toBe(1);
 expect(exact.report.workers.map((worker:{origin:string})=>worker.origin)).toEqual(["fleet-peer-0"]);
});

test("a roster read lost to the load keeps a registration its own agent vouches for; the kept rule and the deadline equal the vectors and the independent Python model",async()=>{
 const run=spawnSync(testPythonV1()??"python3",["-I",here("../🐍️kept.py"),here("../🔣️.json"),here("../🧪️cases.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {kept:boolean[];deadlines:number[]};
 cases.schedulerKept.forEach((row,index)=>{const got=fleetSchedulerKeptV1({...row,kept:row.kept??undefined,agent:row.agent??undefined} as never);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(model.kept[index]);});
 cases.schedulerDeadlines.forEach((row,index)=>{const got=fleetSchedulerDeadlineV1(row.loadPerCore as number,row.attempt);expect(got,row.name).toBe(row.expected);expect(got,row.name).toBe(model.deadlines[index]);});
 const root=mkdtempSync(join(tmpdir(),"why-kept-")),store=mkdtempSync(join(tmpdir(),"why-kept-store-"));
 try{
  mkdirSync(join(store,"v1","origins","g1-m10"),{recursive:true});
  const fallback=createFleetSchedulerFallbackV1({root,storeRoot:store}),base=cases.cases.find(row=>row.kind==="ready")!.evidence as FleetBlockerEvidenceV1,work=fleetBlockerV1({...base,origin:"g1-m10"});
  const row={origin:"g1-m10",concurrency:1,running:0,properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}]};
  const answered=await observeFleetSchedulerV1([work],async()=>({state:"observed",body:{workers:[row]}}),()=>1_000_000,fallback);
  expect(answered[0]!.observation.scheduler).toEqual({atMs:1_000_000,state:"registered"});
  expect(fallback.read()).toEqual({atMs:1_000_000,registered:["g1-m10"]});
  const lost=()=>observeFleetSchedulerV1([work],async()=>({state:"unavailable"}),()=>1_060_000,fallback).then(rows=>rows[0]!);
  expect((await lost()).kind,"no sidecar record of the agent: not vouched").toBe("scheduler-unavailable");
  writeFileSync(join(store,"v1","origins","g1-m10","sidecars.json"),JSON.stringify({originId:"g1-m10",wallMs:1_050_000,roles:[{name:"build-agent",state:"running",startedMs:500_000}]}));
  const kept=await lost();
  expect(kept.kind).toBe("ready");expect(kept.observation.scheduler).toEqual({atMs:1_000_000,state:"registered",kept:true});
  writeFileSync(join(store,"v1","origins","g1-m10","sidecars.json"),JSON.stringify({originId:"g1-m10",wallMs:1_050_000,roles:[{name:"build-agent",state:"running",startedMs:1_020_000}]}));
  expect((await lost()).kind,"the agent restarted after the observation").toBe("scheduler-unavailable");
  const missing=await observeFleetSchedulerV1([work],async()=>({state:"observed",body:{workers:[]}}),()=>1_070_000,fallback);
  expect(missing[0]!.kind,"an answered roster always wins over the kept one").toBe("scheduler-missing");
  expect(fallback.read()!.registered).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
});

test("a store directory names the fresh serve verdict a worker publishes: not serving until promoted, or ready on its previous implementation also once registered with the scheduler; a stale verdict says nothing",async()=>{
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-serving-"));roots.push(store);
 const previous={serves:true,reason:"previous" as const,detail:"a".repeat(64),en:"ready, serving the previous implementation (state aaaaaaaaaaaa) while the new one is promoted: the own sources of its commands are unchanged",de:"bereit, bedient mit der vorigen Implementierung (Zustand aaaaaaaaaaaa), während die neue befördert wird: die eigenen Quellen seiner Befehle sind unverändert"};
 const promoting={serves:false,reason:"promoting" as const,detail:"42",en:"not serving until promoted: the new implementation has been promoting for 42 s",de:"bedient nicht bis zur Beförderung: die neue Implementierung wird seit 42 s befördert"};
 const origin=(name:string,verdict:object,updatedMs:number)=>{const folder=join(store,"v1","origins",name);mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:name,state:"ready",platform:"linux",ready:true,stage:null,stageIndex:0,stageCount:5,refusal:null,reason:null,consentBlocked:null,lastFailure:null,updatedMs:999999}));writeFileSync(join(folder,readySchema.definitions.ServingPolicy.const.name),JSON.stringify({version:1,origin:name,updatedMs,verdict}));};
 origin("g1-m11",promoting,999000);origin("g1-m12",previous,999000);origin("g1-m13",promoting,1000000-readySchema.definitions.ServingPolicy.const.freshMilliseconds);
 const rows=readFleetBlockersV1({storeRoot:store,nowMs:1000000});
 expect(rows.map(row=>[row.origin,row.kind])).toEqual([["g1-m11","not-serving"],["g1-m12","ready"],["g1-m13","ready"]]);
 expect(rows[0]!.en).toBe("g1-m11: ready, but not serving until promoted: the new implementation has been promoting for 42 s.");
 expect(rows[0]!.serving).toEqual(promoting);expect(rows[2]!.serving).toBeUndefined();
 expect(rows[1]!.de).toBe(`g1-m12: ${previous.de}.`);
 expect(fleetBlockerExitV1(rows.slice(1))).toBe(0);expect(fleetBlockerExitV1(rows)).toBe(1);
 const registered=await observeFleetSchedulerV1(rows,async()=>({state:"observed",body:{workers:["g1-m12","g1-m13"].map(origin=>({origin,concurrency:1,running:0,properties:[{name:"OSFamily",value:"linux"},{name:"Arch",value:"amd64"}]}))}}),()=>1000001);
 expect(registered.map(row=>row.en)).toEqual([rows[0]!.en,`g1-m12: ${previous.en}; registered with the scheduler.`,"g1-m13: reports setup ready and is registered with the scheduler."]);
 expect(registered[1]!.de).toBe(`g1-m12: ${previous.de}; beim Scheduler registriert.`);
 const validate=new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Worker"});
 for(const row of registered)expect(validate(JSON.parse(JSON.stringify(row))),JSON.stringify(validate.errors)).toBe(true);
});

const resolved=(node:unknown,definitions:Readonly<Record<string,unknown>>):unknown=>{
 if(Array.isArray(node))return node.map(item=>resolved(item,definitions));
 if(typeof node!=="object"||node===null)return node;
 const {description:_description,...rest}=node as Record<string,unknown>;
 return typeof rest.$ref==="string"?resolved(definitions[rest.$ref.replace("#/definitions/","")],definitions):Object.fromEntries(Object.entries(rest).map(([key,value])=>[key,resolved(value,definitions)]));
};

test("a stage the supervisor stopped and a run that ended without output name their cause from ready-timings.json, in English and German, in the text and the JSON row; the row's cause is the readiness StageCause",()=>{
 expect(resolved(schema.definitions.StageCause,schema.definitions)).toEqual(resolved(readySchema.definitions.StageCause,readySchema.definitions));
 const store=mkdtempSync(join(tmpdir(),"why-not-ready-cause-"));roots.push(store);
 const base={tail:[] as string[],exit:1 as number|null,timedOut:false,cancelled:false,stalled:false,startedMs:900000};
 const stalled=readyStageCauseOfRunV1({...base,exit:130,stalled:true,sender:"supervisor",stopBy:{reason:"stall"},failure:["Waiting for the repo install, 600 s elapsed (Ctrl-C cancels). / Warte auf die repo-Installation, 600 s vergangen (Strg-C bricht ab)."]},"stalled",960000);
 const silent=readyStageCauseOfRunV1(base,"stage-failed",905000);
 const run=(stage:string,endedMs:number,outcome:string,cause?:object)=>({stage,startedMs:900000,endedMs,seconds:Math.round((endedMs-900000)/1000),exit:1,outcome,peakMegabytes:null,attempts:1,digest:null,...cause===undefined?{}:{cause}});
 const origin=(name:string,ready:object,runs:object[])=>{
  const folder=join(store,"v1","origins",name),timings={version:1,origin:name,updatedMs:999000,runs};
  expect(validateJsonSchemaSubset(readySchema.definitions.Timings,timings,readySchema),name).toEqual([]);
  mkdirSync(folder,{recursive:true});writeFileSync(join(folder,"fleet-auth.json"),"{}");
  writeFileSync(join(folder,"ready.json"),JSON.stringify({version:1,origin:name,state:"ready",platform:"linux",ready:false,stage:"native",stageIndex:1,stageCount:5,refusal:null,reason:{code:"previous-failed"},consentBlocked:null,updatedMs:999999,...ready}));
  writeFileSync(join(folder,readySchema.definitions.Policy.const.timingsName),JSON.stringify(timings));
 };
 origin("g1-m16",{fault:null,lastFailure:{stage:"native",code:"stage-stall-exhausted",fault:"Waiting for the repo install"}},[run("native",960000,"stalled",stalled)]);
 origin("g1-m17",{stage:"repo-mcp",stageIndex:4,fault:null,lastFailure:{stage:"repo-mcp",code:"stage-failed",fault:"exit 1"}},[run("native",901000,"ok"),run("repo-mcp",905000,"stage-failed",silent)]);
 origin("g1-m18",{stage:"repo-mcp",stageIndex:4,fault:null,lastFailure:{stage:"repo-mcp",code:"stage-failed",fault:"exit 1"}},[run("repo-mcp",905000,"stage-failed",silent),run("repo-mcp",990000,"ok")]);
 const rows=readFleetBlockersV1({storeRoot:store,nowMs:1000000});
 expect(rows.map(row=>[row.origin,row.kind])).toEqual([["g1-m16","stage"],["g1-m17","stage"],["g1-m18","stage"]]);
 expect(rows[0]!.en).toBe(`g1-m16: working in stage native 1/5; the previous attempt failed: Waiting for the repo install; last cause in stage native: ${stalled.en}`);
 expect(rows[0]!.de).toBe(`g1-m16: arbeitet in Stufe native 1/5; der vorige Versuch scheiterte: Waiting for the repo install; letzte Ursache in Stufe native: ${stalled.de}`);
 expect(stalled.en).toBe("stopped by supervisor after 60 s while waiting: Waiting for the repo install, 600 s elapsed (Ctrl-C cancels).");
 expect(rows[0]!.lastCause).toEqual({stage:"native",endedMs:960000,cause:stalled});
 expect(rows[1]!.en).toBe("g1-m17: working in stage repo-mcp 4/5; the previous attempt failed: exit 1; last cause in stage repo-mcp: no output; exit 1");
 expect(rows[1]!.de).toBe("g1-m17: arbeitet in Stufe repo-mcp 4/5; der vorige Versuch scheiterte: exit 1; letzte Ursache in Stufe repo-mcp: keine Ausgabe; Exit 1");
 expect(rows[1]!.lastCause).toEqual({stage:"repo-mcp",endedMs:905000,cause:silent});
 expect(rows[2]!.lastCause,"a newer passing run clears the cause").toBeUndefined();expect(rows[2]!.en).not.toContain("last cause");
 const validate=new Ajv({strict:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Worker"});
 for(const row of rows)expect(validate(JSON.parse(JSON.stringify(row))),JSON.stringify(validate.errors)).toBe(true);
 expect(validate({...JSON.parse(JSON.stringify(rows[0])),lastCause:{stage:"native",endedMs:1,cause:{...stalled,kind:"crash"}}})).toBe(false);
});
