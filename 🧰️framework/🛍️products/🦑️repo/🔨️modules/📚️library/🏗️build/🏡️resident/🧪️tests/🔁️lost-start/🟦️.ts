/** 🔁️ Contract: a graph service that ended while it started (no exit record: its sources moved under a landing) is started again by the request, bounded and with a bilingual notice; only a service lost every time ends the request as `lost`, and a restart that succeeds answers the request.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {createHostServiceV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {requestPlanV1,HostUnavailableErrorV1,HOST_LOST_START_RESTARTS_V1,HOST_STALL_START_RESTARTS_V1,lostCauseV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {appendServiceExitRowV1} from "../../🧾️exit-log/🟨️.mjs";
import {HOST_POLICY_V1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const base=mkdtempSync(join(process.platform==="win32"?process.env.TEMP??"C:\\Temp":"/tmp","ls-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const environment=(name:string)=>{const dir=join(base,"run-"+name);mkdirSync(dir,{recursive:true});return{...process.env,XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir} as Record<string,string>;};
const workspace=(name:string)=>{const root=join(base,name);mkdirSync(root,{recursive:true});writeFileSync(join(root,"graph.json"),"{}");return realpathSync(root);};
const digest=(name:string)=>Buffer.from(name.padEnd(32,"x")).toString("hex").slice(0,64).padEnd(64,"0");

test("the policy is bounded",()=>{expect(HOST_LOST_START_RESTARTS_V1.maximum).toBeGreaterThan(0);expect(HOST_LOST_START_RESTARTS_V1.maximum).toBeLessThanOrEqual(5);});

test("the stall policy is bounded and detects a wedged start within minutes",()=>{expect(HOST_STALL_START_RESTARTS_V1.maximum).toBeGreaterThan(0);expect(HOST_STALL_START_RESTARTS_V1.maximum).toBeLessThanOrEqual(3);expect(HOST_POLICY_V1.startStallMilliseconds).toBeLessThanOrEqual(120000);});

test("a service that lives but makes no progress is stopped and started again, bounded, each restart announced in both languages; a restart that answers ends the wait",async()=>{
  const env=environment("wedged"),implementation=digest("impl-wedged"),runtime=hostEndpointsV1(implementation,env),root=workspace("wedged-w"),notices:Record<string,string>[]=[],planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw new Error("boom");}});
  let spawns=0,abandoned=0,service:ReturnType<typeof createHostServiceV1>|undefined;
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:1,milliseconds:1},stallStarts:{maximum:2,milliseconds:1},hostPolicy:{startStallMilliseconds:150,startCeilingMilliseconds:20000,startTimeoutMilliseconds:20000,startPollMilliseconds:10,startLivenessMilliseconds:10},spawnService:async()=>{spawns++;if(spawns<3){mkdirSync(runtime.directory,{recursive:true});appendFileSync(runtime.log,"[repo] still working after 5 s; last phase started: source.served\n");return{alive:()=>true,abandon:async()=>{abandoned++;}};}service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});await service.start();return{alive:()=>true};},onProgress:frame=>{if(frame.message)notices.push(frame.message);}}).then(()=>undefined,reason=>reason as any);
   expect(spawns).toBe(3);expect(abandoned).toBe(2);expect(error?.name).not.toBe("HostUnavailableErrorV1");
   const restarts=notices.filter(notice=>notice.en.includes("made no progress"));
   expect(restarts.length).toBe(2);expect(restarts[0]!.de).toContain("erneut gestartet");expect(restarts[1]!.en).toContain("2 of 2");
  }finally{await service?.stop("test");}
},30000);

test("a start that stalls every time ends as the timeout after exactly the bounded number of restarts",async()=>{
  const env=environment("wedged-always"),implementation=digest("impl-wedged-always"),runtime=hostEndpointsV1(implementation,env),root=workspace("wedged-always-w");let spawns=0;
  const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,stallStarts:{maximum:1,milliseconds:1},hostPolicy:{startStallMilliseconds:150,startCeilingMilliseconds:20000,startTimeoutMilliseconds:20000,startPollMilliseconds:10,startLivenessMilliseconds:10},spawnService:()=>{spawns++;mkdirSync(runtime.directory,{recursive:true});appendFileSync(runtime.log,"[repo] still working after 5 s; last phase started: source.served\n");return{alive:()=>true};}}).then(()=>undefined,reason=>reason as any);
  expect(error).toBeInstanceOf(HostUnavailableErrorV1);expect(error.reason).toBe("timeout");expect(error.startup.mode).toBe("phase-stall");expect(spawns).toBe(2);
},30000);

test("a service lost at every start ends the request as lost after exactly the bounded number of restarts, each announced in both languages",async()=>{
  const env=environment("always"),implementation=digest("impl-always"),root=workspace("always-w"),notices:Record<string,string>[]=[];let spawns=0;
  const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:2,milliseconds:1},spawnService:()=>{spawns++;return{alive:()=>false};},onProgress:frame=>{if(frame.message)notices.push(frame.message);}}).then(()=>undefined,reason=>reason as any);
  expect(error).toBeInstanceOf(HostUnavailableErrorV1);expect(error.reason).toBe("lost");
  expect(spawns).toBe(3);
  const restarts=notices.filter(notice=>notice.en.includes("starting it again"));
  expect(restarts.length).toBe(2);expect(restarts[0]!.de).toContain("erneut gestartet");expect(restarts[1]!.en).toContain("2 of 2");
});

test("a service that is lost once and starts the second time answers the request",async()=>{
  const env=environment("once"),implementation=digest("impl-once"),runtime=hostEndpointsV1(implementation,env),root=workspace("once-w");
  const planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw new Error("boom");}});
  let spawns=0,service:ReturnType<typeof createHostServiceV1>|undefined;
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:2,milliseconds:1},spawnService:async()=>{spawns++;if(spawns===1)return{alive:()=>false};service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});await service.start();return{alive:()=>true};}}).then(()=>undefined,reason=>reason as any);
   expect(spawns).toBe(2);expect(error?.name).not.toBe("HostUnavailableErrorV1");expect(error?.code).toBe("internal");
  }finally{await service?.stop("test");}
},20000);

test("the notice of a lost start keeps the error the service log ends with, however long the explanation is",async()=>{
  const env=environment("cause"),implementation=digest("impl-cause"),runtime=hostEndpointsV1(implementation,env),root=workspace("cause-w"),notices:Record<string,string>[]=[];
  const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:1,milliseconds:1},spawnService:()=>{mkdirSync(runtime.directory,{recursive:true});appendFileSync(runtime.log,"[script] build:implementation-source · Reading the sources of the build implementation\nInternal error: schema.definitions.ReusePolicy is missing\n");return{alive:()=>false};},onProgress:frame=>{if(frame.message)notices.push(frame.message);}}).then(()=>undefined,reason=>reason as any);
  expect(error.reason).toBe("lost");
  const restart=notices.find(notice=>notice.en.includes("starting it again"))!;
  expect(restart.en).toContain("Internal error: schema.definitions.ReusePolicy is missing");expect(restart.de).toContain("Internal error: schema.definitions.ReusePolicy is missing");
  const long="x".repeat(2000);
  expect(lostCauseV1("Host graph service unavailable (lost): "+long+" [log: Internal error: boom]")).toEndWith("[log: Internal error: boom]");
});

const adoptedRow=()=>({event:"exit",at:Date.now(),pid:process.pid,reason:"adopted",code:0});
const fast={startPollMilliseconds:10,startLivenessMilliseconds:10};

test("a spawned start that exits adopted waits for the service that holds the endpoint and does not count a lost start",async()=>{
  const env=environment("adopted"),implementation=digest("impl-adopted"),runtime=hostEndpointsV1(implementation,env),root=workspace("adopted-w"),planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw new Error("boom");}});
  let spawns=0,service:ReturnType<typeof createHostServiceV1>|undefined;
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:0,milliseconds:1},hostPolicy:{...fast,startCeilingMilliseconds:20000,startTimeoutMilliseconds:20000},spawnService:async()=>{spawns++;mkdirSync(runtime.directory,{recursive:true});appendServiceExitRowV1(runtime.exits,adoptedRow());setTimeout(()=>{service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});void service.start();},300);return{alive:()=>false};}}).then(()=>undefined,reason=>reason as any);
   expect(spawns).toBe(1);expect(error?.name).not.toBe("HostUnavailableErrorV1");
  }finally{await service?.stop("test");}
},30000);

test("a start adopted by a service that never answers ends as the bounded timeout, not as a lost service",async()=>{
  const env=environment("adopted-silent"),implementation=digest("impl-adopted-silent"),runtime=hostEndpointsV1(implementation,env),root=workspace("adopted-silent-w");
  const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:0,milliseconds:1},hostPolicy:{...fast,startCeilingMilliseconds:600,startTimeoutMilliseconds:200,startStallMilliseconds:20000},spawnService:async()=>{mkdirSync(runtime.directory,{recursive:true});appendServiceExitRowV1(runtime.exits,adoptedRow());return{alive:()=>false};}}).then(()=>undefined,reason=>reason as any);
  expect(error).toBeInstanceOf(HostUnavailableErrorV1);expect(error.reason).toBe("timeout");
},30000);

test("a start adopted by a service that boots silently for longer than the log silence limit still gets the cold start budget",async()=>{
  const env=environment("adopted-slow"),implementation=digest("impl-adopted-slow"),runtime=hostEndpointsV1(implementation,env),root=workspace("adopted-slow-w"),planner=createGraphPlannerPortV1({identify:async()=>"id",loadGraph:async()=>{throw new Error("boom");}});
  let service:ReturnType<typeof createHostServiceV1>|undefined;
  try{
   const error=await requestPlanV1({root,implementation,targets:["core:build"],agent:"a",language:"en",environment:env,lostStarts:{maximum:0,milliseconds:1},hostPolicy:{...fast,startCeilingMilliseconds:20000,startTimeoutMilliseconds:200,startStallMilliseconds:20000},spawnService:async()=>{mkdirSync(runtime.directory,{recursive:true});appendServiceExitRowV1(runtime.exits,adoptedRow());setTimeout(()=>{service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50}});void service.start();},1000);return{alive:()=>false};}}).then(()=>undefined,reason=>reason as any);
   expect(error?.name).not.toBe("HostUnavailableErrorV1");
  }finally{await service?.stop("test");}
},30000);
