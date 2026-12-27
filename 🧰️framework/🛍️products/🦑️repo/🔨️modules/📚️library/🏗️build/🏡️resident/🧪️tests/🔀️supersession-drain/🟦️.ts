/** 🔀️ Contract: a host service that a newer one superseded keeps every load in flight that still progresses until it answers on the code it started with (drain), and ends only once it has no client and no plan; a promotion alone never cuts a load, whatever its stall; every load still running when the service ends for an explicit reason (`stop`, memory), other than missing file access, is handed over: its client receives the refusal `handover` (retry later, both languages) on the wire instead of a dead connection or `shutdown`; the client follows the successor itself, which answers it while its progress keeps reaching the person. The drain decision matches an independent SQLite oracle on the shared case table.
 * @see ../../🏛️service/🌐️host/🟨️.mjs `supersededDrainDueV1`, `drainAndExit`
 * @see ../../../🧭️invocation/🛰️plan/🟦️.ts `requestInvocationPlanV1` */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import table from "./🔣️.json" with {type:"json"};
import {copyFileSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {connect} from "node:net";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HERE} from "../🟦️.ts";
import {createHostServiceV1,descriptorStampDueV1,readCustodiedDescriptorV1,sameCheckoutV1,supersededDrainDueV1} from "../../🏛️service/🌐️host/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {requestHostStatusV1,requestPlanV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {createFrameDecoderV1,encodeFrameV1} from "../../📨️protocol/🟨️.mjs";
import {mintCapabilityV1} from "../../📨️protocol/🔑️capability/🟨️.mjs";
import {canonicalRootV1} from "../../📨️protocol/📍️endpoint/🟨️.mjs";
import {hostEndpointsV1,workspaceIdV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import {HOST_POLICY_V1,renderTextV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {requestInvocationPlanV1} from "../../../🧭️invocation/🛰️plan/🟦️.ts";

const GRAPH=join(HERE,"🧫️fixtures/🛰️host-graph.json");
const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","sd-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const within=<T>(work:Promise<T>,milliseconds=20000)=>Promise.race([work,new Promise<never>((_,reject)=>setTimeout(()=>reject(new Error("no answer within "+milliseconds+" ms")),milliseconds))]);

const host=(name:string,env:Record<string,string>,policy:Record<string,unknown>={},extra:Record<string,unknown>={})=>{
 const implementation=createHash("sha256").update("impl-"+name).digest("hex"),runtime=hostEndpointsV1(implementation,env);
 const inner=createGraphPlannerPortV1({identify:async()=>"k".repeat(64),loadGraph:async()=>JSON.parse(readFileSync(GRAPH,"utf8"))});
 let release!:()=>void,begun!:()=>void,beat:(done:number,semantic?:boolean)=>void=()=>undefined;
 const opened=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{begun=resolve;});
 const state={clock:1_000_000,held:true};
 const planner={...inner,async plan(request:any){
  beat=(done,semantic)=>{void request.progress?.(1000,{phase:name,done,total:7,...semantic?{semantic:true}:{}},semantic);};
  beat(3);begun();
  if(state.held)await new Promise<void>((resolve,reject)=>{void opened.then(resolve);request.signal?.addEventListener("abort",()=>reject(request.signal.reason),{once:true});});
  return inner.plan(request);
 }};
 const service=createHostServiceV1({runtime,implementation,ports:{planner,...extra},now:()=>state.clock,policy:{residentCheckMilliseconds:60000,...policy}} as never);
 return{service,implementation,runtime,state,started,release,beat:(done:number,semantic?:boolean)=>beat(done,semantic),advance:(milliseconds:number)=>{state.clock+=milliseconds;},ask:(root:string,onProgress:(frame:any)=>void=()=>undefined)=>requestPlanV1({root,implementation,targets:["app:test"],agent:"agent-1",language:"en",environment:env,onProgress,spawnService:async()=>{await service.start();}})};
};
const setup=(name:string)=>{
 const dir=join(base,name);mkdirSync(dir,{recursive:true});
 const env={...process.env,XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir} as Record<string,string>,root=join(dir,"w");
 mkdirSync(root,{recursive:true});copyFileSync(GRAPH,join(root,"graph.json"));
 return{env,root:realpathSync(root)};
};
const wire=async(h:ReturnType<typeof host>,root:string)=>{
 await h.service.start();
 const canonical=canonicalRootV1(root),workspace=workspaceIdV1(canonical),agent="agent-1",frames:any[]=[],socket=connect(h.runtime.endpoint);
 const cap=mintCapabilityV1(readFileSync(h.runtime.key),[{k:"scope",v:["query"]},{k:"notAfter",v:Date.now()+HOST_POLICY_V1.capabilityLifetimeMilliseconds},{k:"worktree",v:workspace},{k:"agent",v:agent}]);
 let wake=()=>undefined as void;
 const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onError:()=>undefined,onFrame:(frame:any)=>{frames.push(frame);wake();}});
 socket.on("data",chunk=>decoder.push(chunk));socket.on("error",()=>undefined);
 await new Promise<void>(resolve=>socket.once("connect",()=>resolve()));
 socket.write(encodeFrameV1({t:"hello",v:1,client:{name:"repo",pid:process.pid,lane:agent},languages:["en","de"],cap,implementation:h.implementation})+encodeFrameV1({t:"plan",id:1,workspace,root:canonical,targets:["app:test"],agent,priority:5,language:"en",cap}));
 const refusal=()=>new Promise<any>(resolve=>{const check=()=>{const hit=frames.find(frame=>frame.t==="refused");if(hit!==undefined)resolve(hit);return hit!==undefined;};if(!check())wake=()=>{if(check())wake=()=>undefined;};});
 return{refusal,close:()=>socket.destroy()};
};
const supersede=(runtime:{directory:string;tag:string;identity?:unknown},identity:unknown=runtime.identity)=>writeFileSync(join(runtime.directory,"host-"+(runtime.tag==="0".repeat(12)?"1":"0").repeat(12)+".json"),JSON.stringify({v:1,pid:process.pid,instance:"newer",startedAt:9_000_000_000_000,endpoint:"none",protocol:1,implementation:"f".repeat(64),...identity?{identity}:{}}));

test("the live descriptor advances only for semantic worker evidence",async()=>{
 const {env,root}=setup("semantic-descriptor"),h=host("semantic",env,{residentCheckMilliseconds:50},{workers:{active:()=>1}}),run=h.ask(root).catch(()=>undefined);
 try{
  await h.started;h.advance(6000);h.beat(3,false);await new Promise(resolve=>setTimeout(resolve,150));
  const first=JSON.parse(readFileSync(h.runtime.descriptor,"utf8"));expect(first.workSequence).toBe(0);
  h.advance(6000);h.beat(4,true);await new Promise(resolve=>setTimeout(resolve,150));
  const second=JSON.parse(readFileSync(h.runtime.descriptor,"utf8"));expect(second.workSequence).toBe(1);expect(second.instance).toBe(first.instance);expect(second.startMs).toBe(first.startMs);
  if(process.platform!=="win32")expect(readCustodiedDescriptorV1({directory:h.runtime.directory,name:"host-"+h.runtime.tag+".json",read:()=>second})).toEqual(second);
 }finally{h.release();await run;await h.service.stop("test");}
});

test("the drain decision of every case of the table equals the table and the SQLite oracle",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query<{due:number},[number|null,number,number,number,number]>("SELECT ?1 IS NOT NULL AND ?2-?1>=?3 AND ?4=0 AND ?5=0 AS due");
  for(const row of table.cases){
   const due=supersededDrainDueV1({supersededSinceMs:row.supersededSinceMs??undefined,nowMs:row.nowMs,connections:row.connections,inFlight:row.inFlight,graceMilliseconds:table.graceMilliseconds});
   expect(due,row.name).toBe(row.due);
   expect(due,row.name).toBe(Boolean(oracle.get(row.supersededSinceMs,row.nowMs,table.graceMilliseconds,row.connections,row.inFlight)!.due));
  }
 }finally{db.close();}
 expect(HOST_POLICY_V1.handoverFlushMilliseconds).toBeGreaterThan(0);
 const text=renderTextV1("host-service-handover",{reason:"superseded"},["en","de"])!;
 for(const language of["en","de"] as const){expect(text[language]).toContain("superseded");expect(text[language]).not.toMatch(/\{[a-z]+\}/u);}
});

test("a superseded service keeps a progressing load until it answers on its own code, and retires once idle",async()=>{
 const{env,root}=setup("drain"),h=host("drain",env,{supersededGraceMilliseconds:1000,reload:{drainStallMilliseconds:30000}});
 const answer=h.ask(root);
 await within(h.started);
 supersede(h.runtime);h.service.sweep();
 for(const step of[20000,20000,20000]){h.advance(step);h.beat(4);h.service.sweep();}
 expect((await requestHostStatusV1({implementation:h.implementation,environment:env} as never))?.inFlight,"60 s after the supersession the progressing load still runs").toBe(1);
 h.release();
 expect((await within(answer)).reply.t).toBe("plan-reply");
 let reason:string|undefined;void h.service.closed.then(value=>{reason=value;});
 for(let turn=0;turn<200&&reason===undefined;turn++){h.advance(2000);h.service.sweep();await Bun.sleep(20);}
 expect(reason).toBe("superseded");
},60000);

test("a superseded service never hands over a read that is queued or waits quietly inside the stall bound: it answers on the code it pinned",async()=>{
 const{env,root}=setup("quiet"),h=host("quiet",env,{supersededGraceMilliseconds:1000,reload:{drainStallMilliseconds:600000}});
 const answer=h.ask(root);
 await within(h.started);
 supersede(h.runtime);h.service.sweep();
 for(let step=0;step<8;step++){h.advance(60000);h.service.sweep();await Bun.sleep(10);}
 expect((await requestHostStatusV1({implementation:h.implementation,environment:env} as never))?.inFlight,"eight quiet minutes after the supersession the read still runs").toBe(1);
 h.release();
 expect((await within(answer)).reply.t).toBe("plan-reply");
},60000);

test("a burst of newer generations supersedes once and the service of another checkout never supersedes it",async()=>{
 const{env}=setup("burst"),h=host("burst",env,{supersededGraceMilliseconds:1000});
 await h.service.start();
 try{
  supersede(h.runtime,{root:"/another/checkout",state:""});h.service.sweep();h.advance(5000);h.service.sweep();
  expect(sameCheckoutV1(h.runtime.identity,{root:"/another/checkout",state:""})).toBe(false);
  expect(sameCheckoutV1(h.runtime.identity,h.runtime.identity)).toBe(true);
  expect(sameCheckoutV1(undefined,undefined)).toBe(false);
  let reason:string|undefined;void h.service.closed.then(value=>{reason=value;});
  await Bun.sleep(100);expect(reason,"an unrelated service keeps it running").toBeUndefined();
  for(const copy of[1,2,3])writeFileSync(join(h.runtime.directory,"host-"+String(copy).repeat(12)+".json"),JSON.stringify({v:1,pid:process.pid,instance:"newer"+copy,startedAt:9_000_000_000_000+copy,endpoint:"none",protocol:1,implementation:"f".repeat(63)+copy,identity:h.runtime.identity}));
  h.service.sweep();h.advance(5000);h.service.sweep();
  expect(await within(h.service.closed),"three newer generations of one checkout end it once").toBe("superseded");
 }finally{await h.service.stop("test");}
},60000);

test("a superseded load without original progress for the stall bound is not cut: it keeps its client and answers on the code it pinned",async()=>{
 const{env,root}=setup("stall"),h=host("stall",env,{supersededGraceMilliseconds:1000,reload:{drainStallMilliseconds:30000}}),answer=h.ask(root);
 await within(h.started);
 supersede(h.runtime);h.service.sweep();h.advance(10*3_600_000);h.service.sweep();
 let reason:string|undefined;void h.service.closed.then(value=>{reason=value;});
 await Bun.sleep(100);
 expect(reason,"ten silent hours after the supersession").toBeUndefined();
 expect((await requestHostStatusV1({implementation:h.implementation,environment:env} as never))?.inFlight).toBe(1);
 h.release();
 expect((await within(answer)).reply.t).toBe("plan-reply");
},60000);

test("a service that stops while a load runs hands it over on the wire instead of ending it with shutdown",async()=>{
 const{env,root}=setup("stop"),h=host("stop",env),client=await wire(h,root),answer=client.refusal();
 await within(h.started);
 const ticking=setInterval(()=>h.advance(1000),5);
 try{void h.service.stop("stop");const refused=await within(answer);
  expect(refused.code).toBe("handover");expect(refused.retry).toBe("later");expect(refused.message.en).toContain("(stop)");
 }finally{clearInterval(ticking);client.close();}
},60000);

test("after a hand-over the client itself follows the successor, which answers, and progress of both reaches the person",async()=>{
 const{env,root}=setup("reattach"),first=host("first",env,{reload:{drainStallMilliseconds:30000}}),second=host("second",env);
 second.state.held=false;await second.service.start();
 const written:string[]=[],answered:{instance?:string}[]=[];let asked=0,begun=false;
 const ticking=setInterval(()=>first.advance(1000),5);
 const handOver=first.started.then(()=>first.service.stop("stop"));
 try{
  const outcome=await within(requestInvocationPlanV1({root:process.cwd(),request:{arguments:["run","app:test"],tool:"nx",targets:["app:test"]} as never,environment:{SEMIO_BUILD_TOOL:"nx"},agent:"agent-1",write:(line:string)=>written.push(line),ports:{
   requestPlanV1:async(options:any)=>{asked++;const result=await requestPlanV1({...options,root,implementation:first.implementation,identify:()=>second.implementation,environment:env,spawnService:async()=>{if(!begun){begun=true;await first.service.start();}}});answered.push({instance:result.welcome?.service?.instance});return result;},
   spawnHostServiceV1:()=>undefined,probeConsentV1:async()=>({state:"unprotected",folder:"Documents"}),
  }} as never).then(()=>undefined,(error:unknown)=>error));
  await handOver;
  expect(asked,"one request: the client follows the hand-over itself").toBe(1);expect(answered.map(row=>row.instance)).toEqual([second.service.instance]);
  expect((outcome as {key?:string})?.key).toBe("build.invocation.the-host-service-answered-without-a-graph");
  const followed=written.findIndex(line=>line.includes("follows the successor"));
  expect(followed).toBeGreaterThan(-1);
  expect(written.slice(0,followed).some(line=>/first 3 of 7/u.test(line)),"progress of the first service before the hand-over").toBe(true);
  expect(written.slice(followed+1).some(line=>/second 3 of 7/u.test(line)),"progress of the following service after it").toBe(true);
 }finally{clearInterval(ticking);await second.service.stop("test");}
},60000);

test("the descriptor stamp decision of every case of the table equals the table and the SQLite oracle",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query<{due:number},[number,number,number,number,number]>("SELECT ?1<>?2 OR (?1>0 AND ?3>?4+?5) AS due");
  for(const row of table.stamps){
   const due=descriptorStampDueV1({busy:row.busy,lastBusy:row.lastBusy,lastTickAt:row.lastTickAt,stampedAt:row.stampedAt,heartbeatMilliseconds:table.heartbeatMilliseconds});
   expect(due,row.name).toBe(row.due);
   expect(due,row.name).toBe(oracle.get(row.busy,row.lastBusy,row.lastTickAt,row.stampedAt,table.heartbeatMilliseconds)!.due===1);
  }
 }finally{db.close();}
});

test("a draining service keeps stamping the progress of its descriptor, so a younger generation never ends it as stuck while its plan works",async()=>{
 const{env,root}=setup("beat"),h=host("beat",env,{residentCheckMilliseconds:50,reload:{drainStallMilliseconds:600000}},{workers:{active:()=>1}});
 const stamp=()=>JSON.parse(readFileSync(join(h.runtime.directory,"host-"+h.runtime.tag+".json"),"utf8")) as {progressAt:number;stopping?:boolean};
 const answer=h.ask(root);
 await within(h.started);
 await Bun.sleep(150);
 const stopping=h.service.stop("reload");
 try{
  await Bun.sleep(150);
  const before=stamp().progressAt;
  expect(stamp().stopping,"the descriptor says draining").toBe(true);
  h.advance(120000);h.beat(5);
  for(let turn=0;turn<100&&stamp().progressAt===before;turn++)await Bun.sleep(20);
  expect(stamp().progressAt-before,"progress made after the drain began reaches the descriptor").toBe(120000);
 }finally{h.release();await within(answer).catch(()=>undefined);await within(stopping);}
},60000);
