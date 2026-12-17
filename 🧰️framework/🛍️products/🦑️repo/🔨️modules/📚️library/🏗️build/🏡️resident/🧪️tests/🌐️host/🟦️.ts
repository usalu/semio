import {afterAll,describe,expect,test} from "bun:test";
import Ajv from "ajv";
import residentSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {copyFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,realpathSync,rmSync,utimesSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {spawnSync} from "node:child_process";
import {HERE,ORACLE,sleep} from "../🟦️.ts";
import {createIndexPoolV1} from "../../🏛️service/🌐️host/🧊️pool/🟨️.mjs";
import {createHostServiceV1,makeRoomV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {planRetentionV1} from "../../🏛️service/🌐️host/🧹️retention/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {spawnHostServiceV1} from "../../🏗️composition/🌐️host/🟨️.mjs";
import {createSlicePoolV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs";
import {createProcessWorkerV1} from "../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
import {READY_SLICE_REPORT_POLICY_V1,ownedSliceReportV1,prepareOwnedSliceReportV1} from "../../../🧠️memory/📋️slice-report/🏷️owner/🟦️.ts";
import {READY_CONTAINMENT_POLICY_V1,readyOwnerTokenV1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🧹️containment/🟦️.ts";
import {GRAPH_MEMORY_POLICY_V1} from "../../../🧠️memory/🟨️.mjs";
import {GRAPH_CUT_POLICY_V1} from "../../../🧠️memory/✂️cut/🟨️.mjs";
import {PlanRefusedErrorV1,connectHostV1,holdHostV1,requestHostStatusV1,requestPlanV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {HOST_POLICY_V1,validatorV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";

test("plan snapshot accepts an optional graph digest",()=>{
 const snapshot={digest:"sha256:"+"a".repeat(64),root:"/snapshot"},request={t:"plan",id:1,workspace:"0123456789ab",root:"/workspace",targets:["a:b"],agent:"a",priority:1,language:"en"};
 const validate=validatorV1("PlanRequest"),oracle=new Ajv({strict:false}).compile({...residentSchema,$ref:"#/definitions/PlanRequest"});
 for(const [graph,valid] of [[undefined,true],["sha256:"+"b".repeat(64),true],["sha256:bad",false],["b".repeat(64),false]] as const){
  const value={...request,snapshot:{...snapshot,...graph===undefined?{}:{graph}}};
  expect(validate(value).length===0).toBe(valid);expect(oracle(value)).toBe(valid);
 }
});
import {writeFileSync} from "node:fs";
import {createCasStoreV1} from "../../../🗄️cas/🗃️store/🟦️.ts";
import {observedFs} from "../../../👁️observation/🟨️.mjs";
import {createDerivedGraphV1} from "../../../🕸️graph/🧮️derived-nodes/🟨️.mjs";
import {KIND_RULES_V1,verifyObservedV1} from "../../../🕸️graph/🧮️derived-nodes/🧩️kinds/🟨️.mjs";
import {createTaskRecorderV1} from "../../../🕸️graph/🧮️derived-nodes/🎯️task-state/🟨️.mjs";
import {createRevisionCaptureHookV1,createRevisionPinHookV1,loadManifestV1,openPinnedWorldV1,releasePinV1} from "../../../🧊️revision/🟦️.ts";

const GRAPH=join(HERE,"🧫️fixtures/🛰️host-graph.json"),MAIN=join(HERE,"🌐️host/🖥️host-main.mjs"),THROWING=join(HERE,"🌐️host/💥️throwing-host-main.mjs");
const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","hs-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const oracle=(targets:string[])=>JSON.parse(spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",ORACLE,"plan",GRAPH,...targets],{encoding:"utf8"}).stdout) as Record<string,string[]>;
const workspace=(name:string,graph=GRAPH)=>{const root=join(base,name);mkdirSync(root,{recursive:true});copyFileSync(graph,join(root,"graph.json"));return realpathSync(root);};
const environment=(name:string)=>{const dir=join(base,"run-"+name);mkdirSync(dir,{recursive:true});return{...process.env,XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir} as Record<string,string>;};
const digestOf=(name:string)=>createHash("sha256").update(name).digest("hex");
const checkPlan=(tasks:readonly Readonly<{id:string;dependsOn:readonly string[]}>[],targets:string[])=>{
 const expected=oracle(targets),position=new Map(tasks.map((task,at)=>[task.id,at]));
 expect(Object.fromEntries(tasks.map(task=>[task.id,task.dependsOn]))).toEqual(expected);
 for(const task of tasks)for(const dependency of task.dependsOn)expect(position.get(dependency)!).toBeLessThan(position.get(task.id)!);
};

describe("index pool",()=>{
 test("single flight, reference counting, least recently used eviction within the bound",async()=>{
  let clock=0,loads=0;const evicted:string[]=[];
  const pool=createIndexPoolV1({maximumBytes:100,maximumEntries:3,now:()=>clock++,onEvict:key=>evicted.push(key)});
  const load=(bytes:number)=>async()=>{loads++;await sleep(5);return{value:{bytes},bytes};};
  const [a1,a2]=await Promise.all([pool.acquire("a",load(60)),pool.acquire("a",load(60))]);
  expect(loads).toBe(1);expect(pool.stats().bytes).toBe(60);
  a1.release();a1.release();a2.release();
  const b=await pool.acquire("b",load(60));
  expect(evicted).toEqual(["a"]);expect(pool.stats().bytes).toBe(60);
  const c=await pool.acquire("c",load(30));
  expect(pool.stats().bytes).toBe(90);b.release();c.release();
  const d=await pool.acquire("d",load(50));
  expect(pool.stats().bytes).toBeLessThanOrEqual(100);d.release();
 });
 test("a referenced index is never evicted and a load nobody waits for is aborted",async()=>{
  const pool=createIndexPoolV1({maximumBytes:10,maximumEntries:1});
  const held=await pool.acquire("x",async()=>({value:1,bytes:50}));
  const other=await pool.acquire("y",async()=>({value:2,bytes:50}));
  expect(pool.keys().sort()).toEqual(["x","y"]);held.release();other.release();
  expect(pool.stats().bytes).toBeLessThanOrEqual(50);
  const controller=new AbortController();let aborted=false;
  const pending=pool.acquire("z",signal=>new Promise((_,reject)=>{signal.addEventListener("abort",()=>{aborted=true;reject(signal.reason);});}),controller.signal);
  controller.abort(new Error("gone"));
  await expect(pending).rejects.toThrow("gone");expect(aborted).toBe(true);expect(pool.keys()).not.toContain("z");
 });
});

describe("planner port against the Python oracle",()=>{
 test("closure and dependency order equal the oracle for every target set",async()=>{
  const graph=JSON.parse(readFileSync(GRAPH,"utf8")),port=createGraphPlannerPortV1({loadGraph:async()=>graph});
  const index=await port.load({root:"/x"});
  for(const targets of[["app:test"],["core:build"],["tool:build","docs:test"],["app:build","util:test","app:test"]]){
   const answer=await port.plan({index,targets,workspace:"0123456789ab"});
   checkPlan(answer.tasks,targets);
  }
  await expect(port.plan({index,targets:["nope:build"]})).rejects.toThrow("Unknown target");
 });
});

function inProcess(name:string,extra:Record<string,unknown>={},loadMs=0,morePorts:Record<string,unknown>={}){
 const env=environment(name),implementation=digestOf("impl-"+name),runtime=hostEndpointsV1(implementation,env);
 const loads={count:0};
 const planner=createGraphPlannerPortV1({identify:async({root}:any)=>createHash("sha256").update(readFileSync(join(root,"graph.json"))).digest("hex"),loadGraph:async({root,signal}:any)=>{loads.count++;if(loadMs)await sleep(loadMs);signal?.throwIfAborted();return JSON.parse(readFileSync(join(root,"graph.json"),"utf8"));}});
 const service=createHostServiceV1({runtime,implementation,ports:{planner,...morePorts},policy:{residentCheckMilliseconds:50,...extra}});
 const spawnService=async()=>{await service.start();};
 return{env,implementation,runtime,service,loads,spawnService};
}

describe("host service pins revisions",()=>{
 test("plan requests carry parent and dirty set, replies return the pinned revision, manifest and pin; edits after the reply never change the pinned content",async()=>{
  const env=environment("rev"),implementation=digestOf("impl-rev"),runtime=hostEndpointsV1(implementation,env),root=workspace("wrev"),cas=createCasStoreV1({root:join(base,"cas-rev")});
  writeFileSync(join(root,"src.txt"),"one\n");
  const pin=createRevisionPinHookV1({cas,inputsOf:async()=>["src.txt","graph.json"]});
  const planner=createGraphPlannerPortV1({identify:async()=>"k".repeat(64),loadGraph:async()=>JSON.parse(readFileSync(GRAPH,"utf8")),pin});
  const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});
  const ask=(extra:Record<string,unknown>)=>requestPlanV1({root,implementation,targets:["app:test"],agent:"agent-1",language:"en",environment:env,spawnService:async()=>{await service.start();},...extra});
  const first=await ask({});
  expect(validatorV1("PlanReply")(first.reply)).toEqual([]);
  expect(first.reply.revision).toMatch(/^[0-9a-f]{64}$/u);expect(first.reply.pin!.revision).toBe(first.reply.revision);
  const world=await openPinnedWorldV1(cas,first.reply.revision);
  expect(Buffer.from((await world.read("src.txt"))!).toString()).toBe("one\n");
  writeFileSync(join(root,"src.txt"),"two\n");
  expect(Buffer.from((await (await openPinnedWorldV1(cas,first.reply.revision)).read("src.txt"))!).toString()).toBe("one\n");
  const second=await ask({parent:first.reply.revision,dirty:{paths:["src.txt"],cursor:"c2"}});
  expect(validatorV1("PlanRequest")({t:"plan",id:1,workspace:"0123456789ab",root,targets:["a:b"],agent:"a",priority:1,language:"en",parent:first.reply.revision,dirty:{paths:["src.txt"],cursor:"c2"}})).toEqual([]);
  expect(second.reply.manifest).not.toBe(first.reply.manifest);
  const loaded=await loadManifestV1(cas,second.reply.revision);
  expect(loaded.revision.parent).toBe(first.reply.revision);expect(loaded.revision.journalCursor).toBe("c2");
  expect(Buffer.from((await (await openPinnedWorldV1(cas,second.reply.revision)).read("src.txt"))!).toString()).toBe("two\n");
  await releasePinV1(cas,first.reply.pin!);await releasePinV1(cas,second.reply.pin!);
  await service.stop("test");
 });
});

describe("slice worker pool",()=>{
 const slow=new URL("./🐌️slow-slice-worker.mjs",import.meta.url),graphText=readFileSync(GRAPH,"utf8");
 test("an owned readiness client joins a preexisting shared host read and receives snapshots only until it cancels",async()=>{
  const root=workspace("ready-report"),env=environment("ready-report"),implementation=digestOf("ready-report"),runtime=hostEndpointsV1(implementation,env);
  const owner=readyOwnerTokenV1(root,"workspace",Date.now()),grant=prepareOwnedSliceReportV1(root,owner)!;
  const identity={[READY_CONTAINMENT_POLICY_V1.ownerEnvironment]:owner},issued={...identity,[READY_SLICE_REPORT_POLICY_V1.grantEnvironment]:grant};
  const reportFile=ownedSliceReportV1(root,owner)!.file,started=join(root,"started"),end=join(root,"end"),requests=join(root,"requests"),worker=join(root,"report.mjs");
  const reportsModule=new URL("../../../🧠️memory/📋️slice-report/🟨️.mjs",import.meta.url).href;
  const processModule=new URL("../../🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs",import.meta.url).href;
  writeFileSync(worker,`import{appendFileSync,existsSync,writeFileSync}from"node:fs";
import{parentPort,workerData}from${JSON.stringify(processModule)};
import{noteSliceReportPhaseV1,startSliceReportV1}from${JSON.stringify(reportsModule)};
const report=startSliceReportV1({root:workerData.root,table:async()=>""});
noteSliceReportPhaseV1({phase:"ready-report",done:1,total:2});report.now("interval");writeFileSync(workerData.started,"");
let asked=0;process.on("message",message=>{if(message?.type==="slice-report"){appendFileSync(workerData.requests,"1");parentPort.postMessage({type:"slice-report",report:++asked===1?"x".repeat(${READY_SLICE_REPORT_POLICY_V1.fileBytes+1}):report.read()});}});
const timer=setInterval(()=>{if(existsSync(workerData.end)){clearInterval(timer);report.stop();parentPort.postMessage({type:"done",graph:JSON.parse(workerData.graphText)});}},20);`);
  const pool=createSlicePoolV1({workerUrl:pathToFileURL(worker),heartbeatMilliseconds:40,now:()=>performance.now()*10000,createWorker:(url,data,workerEnv)=>createProcessWorkerV1(url,data,{...workerEnv,...issued})});
  const graph=JSON.parse(graphText),planner=createGraphPlannerPortV1({identify:async()=>implementation,loadGraph:async()=>graph,loadSlice:request=>pool.run({root:request.root,arguments:request.arguments,graphText,started,end,requests},{signal:request.signal,onProgress:request.onProgress,wantsReport:request.wantsReport})});
  const service=createHostServiceV1({runtime,implementation,ports:{planner}}),controller=new AbortController();
  const ask=(clientEnv:Record<string,string>,signal?:AbortSignal)=>requestPlanV1({root,implementation,targets:["app:test"],arguments:["run","app:test"],agent:"a",language:"en",environment:clientEnv,...signal===undefined?{}:{signal}});
  await service.start();
  const ordinary=ask({...env,...identity}).then(result=>({result}),error=>({error}));
  let readiness:Promise<unknown>|undefined;
  try{
   for(let count=0;count<100&&!existsSync(started);count++)await sleep(20);
   expect(existsSync(started)).toBe(true);await sleep(120);
   expect(existsSync(requests)).toBe(false);expect(existsSync(reportFile)).toBe(false);
   readiness=ask({...env,...issued},controller.signal).catch(error=>error);
   for(let count=0;count<100&&!existsSync(reportFile);count++)await sleep(20);
   const report=JSON.parse(readFileSync(reportFile,"utf8"));
   expect(report.readyOwner).toBe(owner);expect(report.phase.name).toBe("ready-report");
   expect(readFileSync(requests,"utf8").length).toBeGreaterThanOrEqual(2);
   controller.abort(new Error("readiness stopped"));
   expect(await readiness).toBeInstanceOf(Error);
   await sleep(100);
   const taken=readFileSync(requests,"utf8");await sleep(120);
   expect(readFileSync(requests,"utf8")).toBe(taken);
   expect(service.counters.coalesced).toBe(1);expect(pool.stats().started).toBe(1);
   writeFileSync(end,"");
   const answered=await ordinary;expect("result" in answered&&answered.result.reply.t).toBe("plan-reply");
  }finally{controller.abort();writeFileSync(end,"");await Promise.allSettled([ordinary,readiness]);await pool.close();await service.stop("test");}
 });
 test("a slow synchronous slice load on a worker never blocks the service: status answers within a second while the load runs, and its heartbeat reports progress",async()=>{
  let notes=0;const pool=createSlicePoolV1({workerUrl:slow,maximum:2,heartbeatMilliseconds:200,note:()=>{notes++;}}),beats:number[]=[];
  const h=inProcess("pool-latency",{},0),root=workspace("w-pool");await h.service.start();
  const load=pool.run({root,graphText,busyMilliseconds:2500},{onProgress:ms=>beats.push(ms)});
  const latencies:number[]=[];
  for(let at=0;at<6;at++){const started=performance.now();const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});latencies.push(performance.now()-started);expect(status).toBeDefined();await sleep(300);}
  expect(Math.max(...latencies)).toBeLessThan(1000);
  await sleep(100);const samples=pool.memory();expect(samples.length).toBe(1);expect(samples[0]).toMatchObject({index:1,heapMb:12.5,extraMb:3.5,objectCount:1000});expect(samples[0]!.ageMilliseconds).toBeLessThan(3000);expect(validatorV1("MemoryStatus")({rssMb:1,heapMb:1,extraMb:1,objectCount:1,objectTypes:[],caches:[],workers:samples})).toEqual([]);
  const loaded=await load;expect(Object.keys((loaded.graph as any).projects??loaded.graph).length).toBeGreaterThan(0);expect(loaded.generationPin).toBe("pin-"+root.length);
  expect(beats.length).toBeGreaterThan(2);expect(notes).toBeGreaterThanOrEqual(beats.length);expect(pool.stats().completed).toBe(1);expect(pool.memory().every(row=>row.running===false)).toBe(true);
  await h.service.stop("test");
 },30000);
 test("isolated service status identifies its actual active slice worker and progress",async()=>{
  const fixture=JSON.parse(readFileSync(fileURLToPath(new URL("./slice-status.json",import.meta.url)),"utf8"));
  const pool=createSlicePoolV1({workerUrl:slow,maximum:1,heartbeatMilliseconds:100}),root=workspace("w-status-worker");
  const h=inProcess("status-worker",{},0,{workers:{status:()=>pool.workers()}});await h.service.start();
  const before=Date.now(),load=pool.run({root,graphText,busyMilliseconds:2500,reportPhase:fixture.phase});
  try{
   let status:any;for(let i=0;i<100;i++){status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});if(status?.sliceWorkers?.[0]?.phase===fixture.phase)break;await sleep(20);}
   expect(validatorV1("ServiceStatus")(status)).toEqual([]);expect(new Ajv({strict:false}).validate({...residentSchema,"$ref":"#/definitions/ServiceStatus"},status)).toBe(true);expect(status.sliceWorkers).toHaveLength(1);const row=status.sliceWorkers[0];
   expect(row).toMatchObject({phase:fixture.phase,done:fixture.done,total:fixture.total});expect(row.startedAt).toBeGreaterThanOrEqual(before);expect(row.startedAt).toBeLessThanOrEqual(Date.now());expect(row.pid).toBeGreaterThan(0);expect(()=>process.kill(row.pid,0)).not.toThrow();
   await load;const after=await requestHostStatusV1({implementation:h.implementation,environment:h.env});expect(after?.sliceWorkers).toEqual([]);
  }finally{await pool.close();await h.service.stop("test");}
 },30000);
 test("isolated service status identifies its actual active slice worker and progress",async()=>{
  const fixture=JSON.parse(readFileSync(fileURLToPath(new URL("./slice-status.json",import.meta.url)),"utf8"));
  const pool=createSlicePoolV1({workerUrl:slow,maximum:1,heartbeatMilliseconds:100}),root=workspace("w-status-worker");
  const h=inProcess("status-worker",{},0,{workers:{status:()=>pool.workers()}});await h.service.start();
  const before=Date.now(),load=pool.run({root,graphText,busyMilliseconds:2500,reportPhase:fixture.phase});
  try{
   let status:any;for(let i=0;i<100;i++){status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});if(status?.sliceWorkers?.[0]?.phase===fixture.phase)break;await sleep(20);}
   expect(validatorV1("ServiceStatus")(status)).toEqual([]);expect(status.sliceWorkers).toHaveLength(1);const row=status.sliceWorkers[0];
   expect(row).toMatchObject({phase:fixture.phase,done:fixture.done,total:fixture.total});expect(row.startedAt).toBeGreaterThanOrEqual(before);expect(row.startedAt).toBeLessThanOrEqual(Date.now());expect(row.pid).toBeGreaterThan(0);expect(()=>process.kill(row.pid,0)).not.toThrow();
   await load;const after=await requestHostStatusV1({implementation:h.implementation,environment:h.env});expect(after?.sliceWorkers).toEqual([]);
  }finally{await pool.close();await h.service.stop("test");}
 },30000);
 test("the phase counters a worker reports reach the heartbeat of its pool as detail",async()=>{
  const pool=createSlicePoolV1({workerUrl:slow,maximum:1,heartbeatMilliseconds:100}),details:any[]=[],root=workspace("w-detail");
  await pool.run({root,graphText,busyMilliseconds:600,reportPhase:"verification"},{onProgress:(_ms:number,detail:any)=>{if(detail)details.push(detail);}});
  expect(details.length).toBeGreaterThan(0);expect(details[0]).toEqual({phase:"verification",done:7,total:9});
 });
 test("at most the maximum run at once, different loads of one root run one after the other, identical loads of one root share one worker, a queued load can be cancelled and a failing worker rejects",async()=>{
  const pool=createSlicePoolV1({workerUrl:slow,maximum:2,heartbeatMilliseconds:1000}),a=workspace("w-pa"),b=workspace("w-pb"),c=workspace("w-pc");
  const runs=[pool.run({root:a,graphText,busyMilliseconds:600,tool:"first"}),pool.run({root:a,graphText,busyMilliseconds:600,tool:"second"}),pool.run({root:a,graphText,busyMilliseconds:600,tool:"first"}),pool.run({root:b,graphText,busyMilliseconds:600})];
  for(let wait=0;pool.stats().started<2&&wait<1200;wait++)await sleep(50);
  await sleep(100);expect(pool.stats().active).toBeLessThanOrEqual(2);
  expect(pool.stats().started,"the second load of the root waits for the first, the identical twin of the first shares it").toBe(2);
  await Promise.all(runs);
  expect(pool.stats().started,"first, other root, second: the twin never started a worker").toBe(3);
  expect(pool.stats().completed).toBe(3);
  const controller=new AbortController(),slowOne=pool.run({root:c,graphText,busyMilliseconds:5000},{signal:controller.signal});
  await sleep(200);controller.abort(new Error("cancelled by test"));await expect(slowOne).rejects.toThrow("cancelled by test");expect(pool.stats().cancelled).toBe(1);
  await expect(pool.run({root:c,graphText,busyMilliseconds:0,fail:true})).rejects.toThrow("fixture failure");expect(pool.stats().failed).toBeGreaterThanOrEqual(1);
 },30000);
});

describe("slice memory guard",()=>{
 test("the host policy declares a finite safety margin and the pool refuses a missing or non-finite margin instead of disabling its guard",()=>{
  expect(Number.isFinite(HOST_POLICY_V1.sliceSafetyMarginMegabytes)&&HOST_POLICY_V1.sliceSafetyMarginMegabytes>0).toBe(true);
  expect(HOST_POLICY_V1.sliceUnlearnedMegabytes>0&&HOST_POLICY_V1.sliceUnlearnedMegabytes<=2048).toBe(true);
  const workerUrl=new URL("./🐌️slow-slice-worker.mjs",import.meta.url);
  for(const marginMegabytes of [Number(undefined),-1,Infinity])expect(()=>createSlicePoolV1({workerUrl,maximum:1,marginMegabytes})).toThrow("finite-memory-margin-and-budget-required");
 });
 const slow=new URL("./🐌️slow-slice-worker.mjs",import.meta.url),graphText=readFileSync(GRAPH,"utf8"),MiB=1048576;
 /** 🧪️ A modelled process: its resident bytes are a fixed base plus the growth of the running slice loads, read by the pool's guard and by the service's own sweep alike, so the outcome never depends on the allocator or on timing. */
 const serve=async(name:string,limitMegabytes:number,margin:number,growthMegabytes:number,residentMegabytes?:number)=>{
  const base=512*MiB;let busy:()=>number=()=>0;const rss=()=>base+(busy()>0?growthMegabytes*MiB:0);
  const pool=createSlicePoolV1({hostMegabytes:0,cutPolicy:{...GRAPH_CUT_POLICY_V1,levels:0},workerUrl:slow,maximum:2,marginMegabytes:margin,sampleMilliseconds:50,headroom:()=>({limitBytes:base+limitMegabytes*MiB,currentBytes:rss()})});busy=()=>pool.memory().filter(row=>row.running).length;
  const env=environment(name),implementation=digestOf("impl-"+name),runtime=hostEndpointsV1(implementation,env),root=workspace("w-"+name);
  const planner=createGraphPlannerPortV1({identify:async()=>digestOf(name+"-key"),loadGraph:async()=>JSON.parse(graphText),loadSlice:async(request:any)=>pool.run({root:request.root,graphText,busyMilliseconds:1500},{signal:request.signal,onProgress:request.onProgress})});
  const service=createHostServiceV1({runtime,implementation,ports:{planner,workers:{memory:()=>pool.memory(),active:()=>pool.busy()},resident:{rss}},policy:{residentCheckMilliseconds:50,...residentMegabytes===undefined?{}:{maximumResidentBytes:residentMegabytes*MiB}}});await service.start();
  return{pool,service,env,implementation,root};
 };
 test("a plan that would cross the memory limit is refused in both languages with the current and limit figures, the worker is gone and the service keeps answering",async()=>{
  const h=await serve("guard",150,20,400);
  const failure=await requestPlanV1({root:h.root,implementation:h.implementation,targets:["app:test"],agent:"a",language:"en",environment:h.env,arguments:["run","app:test"]}).then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(PlanRefusedErrorV1);expect(failure.code).toBe("memory");expect(failure.retry).toBe("later");
  expect(failure.message_.en).toMatch(/holds 912 MB of its 662 MB memory limit \(safety margin 20 MB\)/u);expect(failure.message_.de).toMatch(/belegt 912 MB seines Speicherlimits von 662 MB/u);expect(failure.message_.en).not.toBe(failure.message_.de);
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(status!.plans!.budgetRefusals).toBe(1);expect(validatorV1("ServiceStatus")(status)).toEqual([]);expect(h.pool.stats().overBudget).toBe(1);expect(h.pool.stats().active).toBe(0);
  await h.service.stop("test");
 },30000);
 test("a worker growing past the service's own restart threshold costs only its plan: refused, service alive, status answering, worker samples kept",async()=>{
  const h=await serve("restart",250,20,900,512+60),exits:string[]=[];h.service.closed.then(reason=>exits.push(reason));
  const failure=await requestPlanV1({root:h.root,implementation:h.implementation,targets:["app:test"],agent:"a",language:"en",environment:h.env,arguments:["run","app:test"]}).then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(PlanRefusedErrorV1);expect(failure.code).toBe("memory");
  await sleep(300);expect(exits).toEqual([]);
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(status).toBeDefined();expect(validatorV1("ServiceStatus")(status)).toEqual([]);expect(status!.plans!.budgetRefusals).toBe(1);
  expect(status!.memory!.workers.length).toBe(1);expect(status!.memory!.workers[0]).toMatchObject({running:false,heapMb:12.5});
  await h.service.stop("test");
 },30000);
 test("a plan that fits under the limit is never refused, however large its growth",async()=>{
  const h=await serve("fits",4000,20,400);
  const result=await requestPlanV1({root:h.root,implementation:h.implementation,targets:["app:test"],agent:"a",language:"en",environment:h.env,arguments:["run","app:test"]});
  expect(result.reply.revision).toBeDefined();expect(h.pool.stats().overBudget).toBe(0);expect(h.pool.stats().completed).toBe(1);
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});expect(status!.plans!.budgetRefusals).toBe(0);
  await h.service.stop("test");
 },30000);
});

describe("plan load statistics",()=>{
 test("the statistics a slice load returns reach the status plans block and stay out of the slice document",async()=>{
  const graphText=readFileSync(GRAPH,"utf8"),env=environment("stats"),implementation=digestOf("impl-stats"),runtime=hostEndpointsV1(implementation,env),root=workspace("w-stats");
  const stats={staleFacts:12,closuresVerified:30,ownersReinferred:3,ownersCutOff:7,verifiedMilliseconds:250};
  const planner=createGraphPlannerPortV1({identify:async()=>digestOf("stats-key"),loadGraph:async()=>JSON.parse(graphText),loadSlice:async()=>({graph:JSON.parse(graphText),stats})});
  const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});await service.start();
  const result=await requestPlanV1({root,implementation,targets:["app:test"],agent:"a",language:"en",environment:env,arguments:["run","app:test"]});
  expect(JSON.parse(readFileSync(join(result.runtime.directory,"plans-"+result.runtime.tag,result.reply.slice?.hash+".json"),"utf8")).stats).toBeUndefined();
  const status=await requestHostStatusV1({implementation,environment:env});
  expect(status!.plans!.load).toEqual(stats);expect(status!.plans!.computed).toBe(1);expect(validatorV1("ServiceStatus")(status)).toEqual([]);
  await service.stop("test");
 },30000);
});

describe("host service in process",()=>{
 test("status answers with the memory report while a plan is still loading, never queued behind it",async()=>{
  const h=inProcess("status-lane",{},1500),root=workspace("w-lane");await h.service.start();
  const pending=requestPlanV1({root,implementation:h.implementation,targets:["app:test"],agent:"agent-1",language:"en",environment:h.env,spawnService:h.spawnService});
  await sleep(300);
  const started=performance.now(),status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(performance.now()-started).toBeLessThan(700);
  expect(status!.inFlight).toBeGreaterThanOrEqual(1);expect(validatorV1("ServiceStatus")(status)).toEqual([]);expect(status!.memory!.rssMb).toBeGreaterThan(0);
  checkPlan((await pending).plan.tasks,["app:test"]);
  await h.service.stop("test");
 });
 test("auto start, plan equals oracle, second client and second workspace share one index, status counts it once",async()=>{
  const h=inProcess("a"),first=workspace("w1"),second=workspace("w2"),phases:string[]=[];
  const run=(root:string,agent:string,targets:string[])=>requestPlanV1({root,implementation:h.implementation,targets,agent,language:"de",environment:h.env,spawnService:h.spawnService,onProgress:frame=>phases.push(frame.phase)});
  const one=await run(first,"agent-1",["app:test"]);
  expect(one.reply.cacheHits).toBe(0);checkPlan(one.plan.tasks,["app:test"]);
  expect(phases).toContain("start");
  const again=await run(first,"agent-2",["app:test"]);
  expect(again.reply.cacheHits).toBe(1);expect(again.reply.revision).toBe(one.reply.revision);
  const other=await run(second,"agent-3",["tool:build"]);checkPlan(other.plan.tasks,["tool:build"]);
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(status!.workspaces.length).toBe(2);expect(status!.indexes).toBe(1);expect(h.loads.count).toBe(1);
  expect(validatorV1("ServiceStatus")(status)).toEqual([]);
  expect(validatorV1("PlanReply")(one.reply)).toEqual([]);
  expect(status!.memory!.rssMb).toBeGreaterThan(0);expect(status!.memory!.workers).toEqual([]);expect(status!.memory!.heapMb).toBeGreaterThan(0);expect(status!.memory!.objectTypes.length).toBeGreaterThan(0);expect(Array.isArray(status!.memory!.caches)).toBe(true);
  expect(status!.workspaces.every((row:any)=>row.indexBytes>0)).toBe(true);
  await h.service.stop("test");
  expect(readFileSync(GRAPH).length).toBeGreaterThan(0);
 });
 test("workspace identity, capability and target errors are refusals, not crashes",async()=>{
  const h=inProcess("b"),root=workspace("w3");await h.service.start();
  await expect(requestPlanV1({root,implementation:h.implementation,targets:["zzz:build"],agent:"a",language:"en",environment:h.env})).rejects.toBeInstanceOf(PlanRefusedErrorV1);
  const{connectHostV1:_}=await import("../../🚪️client/🛰️plan/🟨️.mjs");
  const{socket}=await connectHostV1({implementation:h.implementation,environment:h.env});
  const replies:any[]=[];
  await new Promise<void>(resolve=>{
   socket.on("data",chunk=>{for(const line of String(chunk).split("\n"))if(line)replies.push(JSON.parse(line));if(replies.some(r=>r.t==="refused"))resolve();});
   socket.write(JSON.stringify({t:"hello",v:1,client:{name:"x",pid:1,lane:"l"},languages:["en"]})+"\n"+JSON.stringify({t:"plan",id:1,workspace:"0123456789ab",root,targets:["app:build"],agent:"a",priority:1,language:"en",cap:"v1.abcd."+"A".repeat(43)})+"\n");
  });
  socket.destroy();
  expect(replies.find(r=>r.t==="refused").code).toBe("capability");
  await h.service.stop("test");
 });
 test("cancelling the request aborts the load nobody waits for and frees the slot",async()=>{
  const h=inProcess("c",{},2000),root=workspace("w4"),controller=new AbortController();
  const pending=requestPlanV1({root,implementation:h.implementation,targets:["app:build"],agent:"a",language:"en",environment:h.env,spawnService:h.spawnService,signal:controller.signal,onProgress:frame=>{if(frame.phase==="load")controller.abort(new Error("cancelled"));}});
  await expect(pending).rejects.toThrow("cancelled");
  await sleep(200);
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(status!.inFlight).toBe(0);expect(status!.indexes).toBe(0);
  await h.service.stop("test");
 });
 test("large plans spill to a content addressed reference that verifies",async()=>{
  const h=inProcess("d",{maximumInlinePlanTasks:2}),root=workspace("w5");
  const result=await requestPlanV1({root,implementation:h.implementation,targets:["app:test"],agent:"a",language:"en",environment:h.env,spawnService:h.spawnService});
  expect("ref" in result.reply.plan).toBe(true);checkPlan(result.plan.tasks,["app:test"]);
  await h.service.stop("test");
 });
 test("a spill directory out of room evicts the oldest slices first, never the one being written, and drops failed temporary writes",()=>{
  const directory=mkdtempSync(join(tmpdir(),"spill-room-"));
  try{
   for(const [name,age] of [["old.json",30],["mid.json",20],["keep.json",40],["new.json",10]] as const){writeFileSync(join(directory,name),"x");utimesSync(join(directory,name),new Date(Date.now()-age*1000),new Date(Date.now()-age*1000));}
   writeFileSync(join(directory,"half.json.ab12cd34.tmp"),"partial");
   makeRoomV1(directory,"keep.json",Number.MAX_SAFE_INTEGER);
   expect(readdirSync(directory).sort()).toEqual(["keep.json"]);
   writeFileSync(join(directory,"stay.json"),"x");
   makeRoomV1(directory,"keep.json",0);
   expect(readdirSync(directory).sort()).toEqual(["keep.json","stay.json"]);
  }finally{rmSync(directory,{recursive:true,force:true});}
 });
 test("plan retention decisions match the language-agnostic fixture",()=>{
  const fixture=JSON.parse(readFileSync(join(HERE,"🧫️fixtures/🧹️plan-retention.json"),"utf8"));
  for(const entry of fixture.cases)expect([entry.name,planRetentionV1({files:entry.files,live:entry.live,policy:fixture.policy}).sort()]).toEqual([entry.name,[...entry.remove].sort()]);
 });
 test("the service sweeps plans past the bounds on its timer, keeps young ones and still plans",async()=>{
  const h=inProcess("s",{planMaximumAgeMilliseconds:1000,planRetainMilliseconds:5000,planSweepMilliseconds:50}),root=workspace("sw");
  const directory=join(h.runtime.directory,"plans-"+h.runtime.tag);await h.service.start();mkdirSync(directory,{recursive:true,mode:0o700});
  const old=join(directory,"a".repeat(64)+".json"),young=join(directory,"b".repeat(64)+".json");
  writeFileSync(old,"x");writeFileSync(young,"x");utimesSync(old,new Date(Date.now()-60000),new Date(Date.now()-60000));
  await sleep(300);
  expect(readdirSync(directory).sort()).toEqual(["b".repeat(64)+".json"]);
  const result=await requestPlanV1({root,implementation:h.implementation,targets:["app:test"],agent:"a",language:"en",environment:h.env,spawnService:h.spawnService});
  checkPlan(result.plan.tasks,["app:test"]);
  await h.service.stop("test");
 });
 test("bounded: more workspaces than the bound close the least recently used one",async()=>{
  const h=inProcess("e",{maximumWorkspaces:2}),roots=["x1","x2","x3"].map(n=>workspace(n));
  for(const root of roots)await requestPlanV1({root,implementation:h.implementation,targets:["core:build"],agent:"a",language:"en",environment:h.env,spawnService:h.spawnService});
  const status=await requestHostStatusV1({implementation:h.implementation,environment:h.env});
  expect(status!.workspaces.length).toBe(2);expect(status!.workspaces.map((w:any)=>w.root)).not.toContain(roots[0]);
  await h.service.stop("test");
 });
});

describe("bounded memory",()=>{
 test("exceeding the resident bound drops indexes and finally retires the service for a restart",async()=>{
  const h=inProcess("m",{maximumResidentBytes:1}),root=workspace("mw");
  await h.service.start();
  const exits:string[]=[];h.service.closed.then(reason=>exits.push(reason));
  await requestPlanV1({root,implementation:h.implementation,targets:["core:build"],agent:"a",language:"en",environment:h.env});
  for(let at=0;at<100&&exits.length===0;at++)await sleep(50);
  expect(exits).toEqual(["memory"]);expect(h.service.pool.stats().bytes).toBe(0);
 });
 test("a service over its resident bound is never retired while a plan is in flight: a read longer than the drain cut is answered, and the service retires only after it",async()=>{
  const h=inProcess("m-busy",{maximumResidentBytes:1},6200),root=workspace("mw-busy");
  await h.service.start();
  const exits:string[]=[];h.service.closed.then(reason=>exits.push(reason));
  const answer=await requestPlanV1({root,implementation:h.implementation,targets:["core:build"],agent:"a",language:"en",environment:h.env});
  checkPlan((answer as any).plan.tasks,["core:build"]);
  for(let at=0;at<100&&exits.length===0;at++)await sleep(50);
  expect(exits).toEqual(["memory"]);
 },30000);
 test("a stalled slice load reaches the client as the typed refusal: code stalled, retry later, rendered in both languages, never internal",async()=>{
  const env=environment("stalled"),implementation=digestOf("impl-stalled"),runtime=hostEndpointsV1(implementation,env),root=workspace("stalled-w");
  const stalled=Object.assign(new Error("stalled process.routing.stalled-worker"),{name:"RepoError",code:"stalled",key:"process.routing.stalled-worker",values:{minutes:10,retry:"later"}});
  const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw stalled;}});
  const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});
  await service.start();
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env}).then(()=>undefined,reason=>reason as any);
   expect(error?.name).toBe("PlanRefusedErrorV1");expect(error.code).toBe("stalled");expect(error.retry).toBe("later");
   expect(error.message_.en).toContain("10 minutes");expect(error.message_.de).toContain("10 Minuten");expect(error.message_.en).not.toContain("process.routing");
  }finally{await service.stop("test");}
 });
 test("a graph read the fleet did not serve reaches the client as the typed refusal: code unserved, retry later (exit 75), the numbers in both languages, never internal",async()=>{
  const values={wanted:703,arrived:0,seconds:902,missing:703,local:192};
  const typed=Object.assign(new Error("unserved build.graph.wanted-expired "+JSON.stringify(values)),{name:"RepoError",code:"unserved",key:"build.graph.wanted-expired",values});
  const textOnly=Object.assign(new Error("unserved build.graph.wanted-expired "+JSON.stringify(values)),{name:"RepoError"});
  for(const [label,thrown] of [["typed",typed],["text only",textOnly],["wrapped",Object.assign(new Error("slice worker failed"),{cause:typed})]] as const){
   const env=environment("unserved-"+label.replace(" ","-")),implementation=digestOf("impl-unserved-"+label),runtime=hostEndpointsV1(implementation,env),root=workspace("unserved-w-"+label.replace(" ","-"));
   const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw thrown;}});
   const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});
   await service.start();
   try{
    const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env}).then(()=>undefined,reason=>reason as any);
    expect(error?.name,label).toBe("PlanRefusedErrorV1");expect(error.code,label).toBe("unserved");expect(error.retry,label).toBe("later");
    for(const text of [error.message_.en,error.message_.de])for(const number of ["703","192","902"])expect(text,label).toContain(number);
    expect(error.message_.en).toContain("delivered 0");expect(error.message_.de).toContain("lieferte innerhalb von 902 s 0");
    expect(JSON.stringify(error.message_)).not.toContain("wanted-expired");expect(JSON.stringify(error.message_)).not.toContain("reference");
   }finally{await service.stop("test");}
  }
 });
 test("an unexpected failure reaches the client localized and retryable, never as the raw error text",async()=>{
  const env=environment("internal"),implementation=digestOf("impl-internal"),runtime=hostEndpointsV1(implementation,env),root=workspace("internal-w");
  const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw new Error("secret implementation detail");}});
  const logged:string[]=[],service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50},log:(event:string,detail?:string)=>{logged.push(event+" "+detail);}});
  await service.start();
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"de",environment:env}).then(()=>undefined,reason=>reason as any);
   expect(error?.name).toBe("PlanRefusedErrorV1");expect(error.code).toBe("internal");expect(error.retry).toBe("later");
   expect(error.message_.en).toContain("Error: secret implementation detail");expect(error.message_.de).toContain("Error: secret implementation detail");expect(error.message_.de).toContain("unerwarteten");expect(error.message_.en).toContain("unexpected");expect(error.message_.en).toMatch(/reference [0-9a-f]{8}/u);
   const reference=/reference ([0-9a-f]{8})/u.exec(error.message_.en)![1]!;
   expect(error.message_.en).toContain(runtime.log);expect(error.message_.de).toContain(runtime.log);
   expect(logged.some(line=>line.startsWith("request-failed "+reference+" ")&&line.includes("secret implementation detail"))).toBe(true);
  }finally{await service.stop("test");}
 });
 test("a full disk reaches the client as the typed disk refusal that names the partition, the free bytes and the gc command, never as an internal failure",async()=>{
  const env=environment("disk"),implementation=digestOf("impl-disk"),runtime=hostEndpointsV1(implementation,env),root=workspace("disk-w"),logged:string[]=[];
  const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC",path:join(root,"x")});}});
  const service=createHostServiceV1({runtime,implementation,ports:{planner},access:{root},policy:{residentCheckMilliseconds:50},relieveGraphImage:async()=>({ran:true,beforeBytes:0,afterBytes:0,relieved:false}),log:(event:string,detail?:string)=>{logged.push(event+" "+detail);}});
  await service.start();
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"de",environment:env}).then(()=>undefined,reason=>reason as any);
   expect(error?.name).toBe("PlanRefusedErrorV1");expect(error.code).toBe("disk");expect(error.retry).toBe("later");
   for(const language of ["en","de"])expect(error.message_[language]).toContain("repo cache cas gc");
   expect(error.message_.en).toContain("The disk is full");expect(error.message_.de).toContain("Datenträger ist voll");expect(error.message_.en).toMatch(/free/u);
   expect(error.message_.en).not.toContain("unexpected failure");expect(logged.some(line=>line.startsWith("disk-full "))).toBe(true);
  }finally{await service.stop("test");}
 });
 test("a request that meets a full disk collects the graph image once and runs again when bytes came free, and refuses with the typed disk refusal when nothing did",async()=>{
  for(const freed of[true,false]){
   const env=environment("relief"+freed),implementation=digestOf("impl-relief"+freed),runtime=hostEndpointsV1(implementation,env),root=workspace("relief-w"+freed),logged:string[]=[];let loads=0,relief=0;
   const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{if(++loads===1||!freed)throw Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC",path:join(root,"x")});throw new Error("second attempt reached the graph load");}});
   const service=createHostServiceV1({runtime,implementation,ports:{planner},access:{root},policy:{residentCheckMilliseconds:50},relieveGraphImage:async()=>{relief++;return{ran:true,beforeBytes:0,afterBytes:freed?1:0,relieved:freed};},log:(event:string,detail?:string)=>{logged.push(event+" "+detail);}});
   await service.start();
   try{
    const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env}).then(()=>undefined,reason=>reason as any);
    expect(relief).toBe(1);expect(logged.some(line=>line.startsWith("graph-image-relief "))).toBe(true);
    if(freed){expect(loads).toBe(2);expect(error.code).not.toBe("disk");}
    else{expect(loads).toBe(1);expect(error.code).toBe("disk");}
   }finally{await service.stop("test");}
  }
 });
 test("a full cache image is named with its size, fill, largest subtrees and the gc command that frees it, in English and German; the host partition is named only when no image is full",async()=>{
  const{failureRefusalV1}=await import("../../🏛️service/🧯️failure/🟨️.mjs"),GiB=2**30,error=Object.assign(new Error("ENOSPC: no space left on device, write"),{code:"ENOSPC"}),logged:string[]=[];
  const image={id:"graph",directory:".cache/b/g",sizeBytes:12*GiB,usedBytes:12*GiB-40*2**20,freeBytes:40*2**20,hostFreeBytes:92*GiB,filledBy:"inference/selections (10.7 GiB)"};
  const refusal=failureRefusalV1(error,{log:(event:string)=>logged.push(event),logPath:"/log",root:"/w",fullImage:()=>image});
  expect(refusal.code).toBe("disk");expect(refusal.key).toBe("image-full");expect(refusal.fields).toMatchObject({image:"graph",size:"12 GiB",host:"92 GiB",filledBy:"inference/selections (10.7 GiB)",command:"repo cache gc"});
  const messages=(await import("../../🧬️schema/🔣️.json")).default.definitions.Policy.const.messages as Record<string,Record<string,string>>;
  for(const language of["en","de"]){const text=Object.entries(refusal.fields).reduce((line,[key,value])=>line.replaceAll("{"+key+"}",String(value)),messages[language]!["image-full"]!);expect(text).toContain("graph");expect(text).toContain("12 GiB");expect(text).toContain("repo cache gc");expect(text).toContain("inference/selections");expect(text).not.toContain("{");}
  expect(failureRefusalV1(error,{log:()=>undefined,logPath:"/log",root:"/w",fullImage:()=>undefined}).key).not.toBe("image-full");
 });
 test("the host service ticks the cache upkeep at start and every interval, once at a time, logs a failing tick and cancels a running one when it stops",async()=>{
  const env=environment("tick"),implementation=digestOf("impl-tick"),runtime=hostEndpointsV1(implementation,env),logged:string[]=[],signals:AbortSignal[]=[];let ticks=0,release:()=>void=()=>undefined;
  const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>({})});
  const cache={tick:async(signal:AbortSignal)=>{ticks++;signals.push(signal);if(ticks===1)throw new Error("tick exploded");if(ticks===3)await new Promise<void>(done=>{release=done;signal.addEventListener("abort",()=>done(),{once:true});});}};
  const service=createHostServiceV1({runtime,implementation,ports:{planner,cache},policy:{residentCheckMilliseconds:50,cacheTickMilliseconds:60},log:(event:string,detail?:string)=>{logged.push(event+" "+detail);}});
  await service.start();
  try{
   await sleep(400);
   expect(ticks).toBe(3);expect(logged.some(line=>line.startsWith("cache-tick-failed ")&&line.includes("tick exploded"))).toBe(true);
   expect(signals[2]!.aborted).toBe(false);
  }finally{await service.stop("test");release();}
  expect(signals[2]!.aborted).toBe(true);
  await sleep(150);expect(ticks).toBe(3);
 });
 test("a second service on a live endpoint adopts it: it exits quietly, leaves no crash row and the first keeps serving",async()=>{
  const h=inProcess("adopt"),root=workspace("adopt-w");
  await h.service.start();
  const{runHostForegroundV1}=await import("../../🏗️composition/🌐️host/🟨️.mjs"),{readServiceExitRowsV1}=await import("../../🧾️exit-log/🟨️.mjs");
  const code=await runHostForegroundV1({implementation:h.implementation,loadGraph:async()=>({}),identify:async()=>"x",environment:h.env});
  expect(code).toBe(0);
  const rows=readServiceExitRowsV1(h.runtime.exits);
  expect(rows.some((row:any)=>row.reason==="adopted")).toBe(true);expect(rows.some((row:any)=>row.reason==="crash")).toBe(false);
  const plan=await requestPlanV1({root,implementation:h.implementation,targets:["core:build"],agent:"a",language:"en",environment:h.env});
  expect(plan).toBeDefined();
  await h.service.stop("test");
 });
});

describe("host service as a separate process",()=>{
 test("a service started by a client does not inherit the client's capacity grant or plan child and gets the declared collector target",async()=>{
  const{mkdtempSync,readFileSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join}=await import("node:path"),directory=mkdtempSync(join(tmpdir(),"host-env-")),out=join(directory,"env.json");
  try{
   const start=spawnHostServiceV1({command:[process.execPath,"-e","require('node:fs').writeFileSync(process.argv[1],JSON.stringify(process.env))",out],environment:{PATH:process.env.PATH??"",SEMIO_SERVICE_LAUNCHD:"off",SEMIO_HOST_CAPACITY_GRANT:"grant",SEMIO_HOST_CAPACITY_PLAN:"{}",SEMIO_BUILD_GRAPH_PLAN_OUT:"/x",SEMIO_LANGUAGE:"en"}});
   start({runtime:{directory,exits:directory,log:join(directory,"log")}});
   for(let at=0;at<400&&!require("node:fs").existsSync(out);at++)await sleep(50);
   const seen=JSON.parse(readFileSync(out,"utf8"));
   expect(seen.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();expect(seen.SEMIO_HOST_CAPACITY_PLAN).toBeUndefined();expect(seen.SEMIO_BUILD_GRAPH_PLAN_OUT).toBeUndefined();
   expect(seen.SEMIO_LANGUAGE).toBe("en");expect(seen.BUN_JSC_forceRAMSize).toBe(String(GRAPH_MEMORY_POLICY_V1.serviceHeapMegabytes*1048576));
  }finally{rmSync(directory,{recursive:true,force:true});}
 },30000);
 const launch=(implementation:string,env:Record<string,string>,policy:Record<string,unknown>={})=>spawnHostServiceV1({command:[process.execPath,MAIN,implementation,GRAPH,JSON.stringify({residentCheckMilliseconds:50,...policy})],environment:env});
 const ask=(root:string,implementation:string,env:Record<string,string>,agent:string,targets=["app:test"])=>requestPlanV1({root,implementation,targets,agent,language:"en",environment:env,spawnService:launch(implementation,env)});
 test("16 concurrent clients start exactly one daemon; kill -9 mid-life is recovered by the next request",async()=>{
  const env=environment("p"),implementation=digestOf("proc-1"),roots=Array.from({length:4},(_,at)=>workspace("pw"+at));
  const results=await Promise.all(Array.from({length:16},(_,at)=>ask(roots[at%4],implementation,env,"agent-"+at)));
  for(const result of results)checkPlan(result.plan.tasks,["app:test"]);
  const status=await requestHostStatusV1({implementation,environment:env});
  expect(new Set(results.map(r=>r.welcome.service.pid)).size).toBe(1);
  expect(status!.pid).toBe(results[0].welcome.service.pid);expect(status!.indexes).toBe(1);expect(status!.workspaces.length).toBe(4);
  expect(status!.rssMb).toBeLessThan(HOST_POLICY_V1.maximumResidentBytes/1048576);
  process.kill(status!.pid,"SIGKILL");
  await sleep(100);
  const after=await ask(roots[0],implementation,env,"agent-after");
  checkPlan(after.plan.tasks,["app:test"]);expect(after.welcome.service.pid).not.toBe(status!.pid);
  const stopped=await requestHostStatusV1({implementation,environment:env});
  process.kill(stopped!.pid,"SIGTERM");
  for(let at=0;at<100&&await requestHostStatusV1({implementation,environment:env});at++)await sleep(50);
  expect(await requestHostStatusV1({implementation,environment:env})).toBeUndefined();
 },60000);
 test("real process: a resident service that throws refuses with its message in both languages and writes the whole block into the origin folder of the store within seconds",async()=>{
  const store=mkdtempSync(join(base,"store-")),env={...environment("t"),SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"g1-real",SEMIO_HOST_FIXTURE_MESSAGE_PAD:"90000"},implementation=digestOf("proc-throw"),root=workspace("tw");
  const spawnService=spawnHostServiceV1({command:[process.execPath,THROWING,implementation],environment:env});
  const started=Date.now(),error=await requestPlanV1({root,implementation,targets:["app:test"],agent:"a",language:"en",environment:env,spawnService}).then(()=>undefined,reason=>reason as any);
  try{
   expect(error?.name).toBe("PlanRefusedErrorV1");expect(error.code).toBe("internal");
   const reference=/reference ([0-9a-f]{8})/u.exec(error.message_.en)![1]!;
   expect(error.message_.en).toContain("): TypeError [E_FIXTURE]: fixture graph is not iterable");expect(error.message_.de).toContain("): TypeError [E_FIXTURE]: fixture graph is not iterable");
   expect(error.message_.en.length).toBeLessThan(2400);
   const file=join(store,"v1","origins","g1-real","service-failure.txt"),text=readFileSync(file,"utf8");
   expect(Date.now()-started).toBeLessThan(10000);
   expect(text.startsWith("request-failed "+reference+" ")).toBe(true);expect(text).toContain("code: E_FIXTURE");expect(text).toContain("name: TypeError");
   expect(text).toContain("en: The resident service met an unexpected failure (reference "+reference+")");expect(text).toContain("de: Der residente Dienst ist auf einen unerwarteten Fehler");
   expect(text).toContain("\n    at ");expect(Buffer.byteLength(text)).toBeLessThanOrEqual(65536);expect(Buffer.byteLength(text)).toBeGreaterThan(60000);
   expect(existsSync(join(store,"v1","origins","g1-real","service-failure-"+reference+".txt"))).toBe(true);
  }finally{const status=await requestHostStatusV1({implementation,environment:env});if(status)process.kill(status.pid,"SIGTERM");rmSync(store,{recursive:true,force:true});}
 },60000);
 test("a client of another implementation digest starts a new daemon and the old one retires",async()=>{
  const env=environment("q"),root=workspace("qw"),old=digestOf("proc-old"),fresh=digestOf("proc-new"),policy={supersededGraceMilliseconds:100};
  const first=await requestPlanV1({root,implementation:old,targets:["core:build"],agent:"a",language:"en",environment:env,spawnService:launch(old,env,policy)});
  await sleep(20);
  const second=await requestPlanV1({root,implementation:fresh,targets:["core:build"],agent:"a",language:"en",environment:env,spawnService:launch(fresh,env,policy)});
  expect(second.welcome.service.pid).not.toBe(first.welcome.service.pid);
  let gone=false;
  for(let at=0;at<100&&!gone;at++){gone=(await requestHostStatusV1({implementation:old,environment:env}))===undefined;if(!gone)await sleep(50);}
  expect(gone).toBe(true);
  const left=await requestHostStatusV1({implementation:fresh,environment:env});process.kill(left!.pid,"SIGTERM");
 },60000);
});

describe("host service captures each plan",()=>{
 test("a slice plan reads one snapshot while the file changes, and its reply pins exactly the files the plan read",async()=>{
  const root=workspace("wcapture"),cas=createCasStoreV1({root:join(base,"cas-capture")});
  writeFileSync(join(root,"src.txt"),"one\n");writeFileSync(join(root,"other.txt"),"never read\n");
  const seen:string[]=[];
  const loadSlice=async()=>{
   seen.push(String(observedFs.readFileSync(join(root,"src.txt"),"utf8")));
   writeFileSync(join(root,"src.txt"),"two\n");
   seen.push(String(observedFs.readFileSync(join(root,"src.txt"),"utf8")));
   return{graph:JSON.parse(readFileSync(GRAPH,"utf8")),generationPin:"g1"};
  };
  const planner=createGraphPlannerPortV1({loadSlice,identify:async()=>"k".repeat(64),capture:createRevisionCaptureHookV1({cas})});
  const index=await planner.load({root,workspace:"wcapture"});
  const reply=await planner.plan({index:index as never,targets:["*:*"],root,workspace:"wcapture",agent:"agent-1",arguments:["run"],cursor:"c1"} as never);
  expect(seen).toEqual(["one\n","one\n"]);
  const world=await openPinnedWorldV1(cas,reply.revision);
  expect(world.manifest.entries.map(entry=>entry.path)).toEqual(["src.txt"]);
  expect(Buffer.from((await world.read("src.txt"))!).toString()).toBe("one\n");
  expect(reply.manifest).toBe(world.manifest.digest);expect(reply.pin!.revision).toBe(reply.revision);
 });
});

describe("host service reports recorded tasks up to date",()=>{
 test("a plan keys every task, a recorded key makes the task not stale, an edit of its inputs makes it and the tasks above it stale again",async()=>{
  const root=workspace("wkeys"),cas=createCasStoreV1({root:join(base,"cas-keys")}),recorder=createTaskRecorderV1({directory:join(base,"task-keys"),cas});
  const graph=JSON.parse(readFileSync(GRAPH,"utf8"));
  const files=new Map<string,string>();
  const derived=createDerivedGraphV1({rules:KIND_RULES_V1,world:{read:async(path:string)=>files.has(path)?Buffer.from(files.get(path)!):undefined,files:async()=>[...files.keys()]},environment:{},verifyObserved:verifyObservedV1});
  const planner=createGraphPlannerPortV1({identify:async()=>"k".repeat(64),loadGraph:async()=>graph,taskState:async()=>({graph:derived,recorder})});
  const index=await planner.load({root,workspace:"wkeys"}),ask=()=>planner.plan({index:index as never,targets:[...(index as {value:{tasks:Map<string,unknown>}}).value.tasks.keys()],root,workspace:"wkeys",agent:"a",revision:"r"} as never);
  const planned=await ask();
  expect(planned.tasks.length).toBeGreaterThan(0);expect(planned.tasks.every(task=>task.stale)).toBe(true);expect(planned.tasks.every(task=>/^[0-9a-f]{64}$/u.test(task.key??""))).toBe(true);
  for(const task of planned.tasks)for(const output of task.outputs){mkdirSync(dirname(join(root,output)),{recursive:true});writeFileSync(join(root,output),"built\n");}
  const missing=await ask();expect(missing.tasks.every(task=>task.stale),"nothing is recorded yet").toBe(true);
  await recorder.record("wkeys",planned.tasks.map(task=>({id:task.id,key:task.key!})));
  const again=await ask();expect(again.tasks.filter(task=>task.stale).map(task=>task.id)).toEqual([]);expect(again.tasks.map(task=>task.key)).toEqual(planned.tasks.map(task=>task.key));
  const lost=planned.tasks.find(task=>task.outputs.length>0);
  if(lost){rmSync(join(root,lost.outputs[0]!),{recursive:true,force:true});expect((await ask()).tasks.find(task=>task.id===lost.id)!.stale,"a task whose output is gone is stale although its key is recorded").toBe(true);}
 });
});

describe("host service held by a long run",()=>{
 test("a run the machine reports in flight keeps an otherwise idle service alive: the probe is asked again and again and the service never retires",async()=>{
  let asked=0;const h=inProcess("inflight",{idleShutdownMilliseconds:200},0,{runInFlight:async()=>{asked++;return true;}});await h.service.start();
  const exits:string[]=[];h.service.closed.then(reason=>exits.push(reason));
  for(let at=0;at<200&&asked<3;at++)await sleep(25);
  expect(asked).toBeGreaterThanOrEqual(3);expect(exits).toEqual([]);
  await h.service.stop("test");
 });
 test("a held connection keeps the idle rule from retiring the service for as long as it is held, and the service retires after it is released",async()=>{
  const h=inProcess("hold",{idleShutdownMilliseconds:200},0,{runInFlight:async()=>false});await h.service.start();
  const exits:string[]=[];h.service.closed.then(reason=>exits.push(reason));
  const release=await holdHostV1({implementation:h.implementation,environment:h.env});
  await sleep(1200);expect(exits).toEqual([]);
  expect(await requestHostStatusV1({implementation:h.implementation,environment:h.env})).toBeDefined();
  await release();
  for(let at=0;at<100&&exits.length===0;at++)await sleep(50);
  expect(exits).toEqual(["idle"]);
  expect(await holdHostV1({implementation:h.implementation,environment:h.env})).toBeInstanceOf(Function);
 },30000);
});

describe("a service whose runtime folder is wiped",()=>{
 test("recreates the folder, its socket, key and descriptor and answers again (2026-12-07: two services kept their descriptor but lost their socket to a wipe)",async()=>{
  const h=inProcess("wiped-runtime",{},0);await h.service.start();
  try{
   expect((await requestHostStatusV1({implementation:h.implementation,environment:h.env}))?.implementation).toBeDefined();
   rmSync(h.runtime.directory,{recursive:true,force:true});expect(existsSync(h.runtime.endpoint)).toBe(false);
   for(let tries=0;tries<80&&!(existsSync(h.runtime.endpoint)&&existsSync(h.runtime.descriptor));tries++)await sleep(50);
   expect(existsSync(h.runtime.endpoint)).toBe(true);expect(existsSync(h.runtime.descriptor)).toBe(true);expect(existsSync(h.runtime.key)).toBe(true);
   expect((await requestHostStatusV1({implementation:h.implementation,environment:h.env}))?.implementation).toBeDefined();
  }finally{await h.service.stop("test");}
 },20000);
});
