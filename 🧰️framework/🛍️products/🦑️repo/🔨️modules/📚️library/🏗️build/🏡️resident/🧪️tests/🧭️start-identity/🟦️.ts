/** 🧭️ Contract: a client that starts the graph service and waits for it listens on every implementation it saw while waiting (the service names itself by the code it reads at boot, so under constant edits it can come up as another implementation than the client computed), connects to the one that answers and says which, announces the move in both languages, and ends a wait that reached the start ceiling with a typed error carrying both languages instead of waiting on silently.
 * @see ../../🚪️client/🛰️plan/🟨️.mjs */
import {expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {createServer} from "node:net";
import {tmpdir} from "node:os";
const startPlatform=process.platform==="win32"?"win32":"linux",shortBase=startPlatform==="win32"?tmpdir():"/tmp";
const privateEnvironment=(base:string):Record<string,string>=>startPlatform==="win32"?{LOCALAPPDATA:base}:{XDG_RUNTIME_DIR:base};
import {basename,join} from "node:path";
import {Database} from "bun:sqlite";
import {refusalOfPlanV1} from "../../../🧭️invocation/🛰️plan/🟦️.ts";
import {PlanRefusedErrorV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import waitSchema from "../../🚪️client/🛰️plan/🧬️schema/🔣️.json" with {type:"json"};
import {HostUnavailableErrorV1,connectHostV1,createStartProgressV1,waitMessagesV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";

const listen=(endpoint:string)=>new Promise<import("node:net").Server>(resolve=>{const server=createServer(socket=>socket.destroy());server.listen(endpoint,()=>resolve(server));});

test("the client switches to the implementation the tree moved to and connects to the service that came up on it",async()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base),firstCode=basename(base)+"-first",movedCode=basename(base)+"-moved";
 const moved=hostEndpointsV1(movedCode,environment,startPlatform),first=hostEndpointsV1(firstCode,environment,startPlatform);
 expect(moved.endpoint).not.toBe(first.endpoint);
 const progress:any[]=[];let asked=0;
 try{
  const connecting=connectHostV1({implementation:firstCode,environment,platform:startPlatform,languages:["en","de"],spawnService:async()=>({alive:()=>true}),identify:()=>{asked++;return asked<2?firstCode:movedCode;},onProgress:(frame:any)=>progress.push(frame),policy:{startCeilingMilliseconds:20000,startTimeoutMilliseconds:20000,startPollMilliseconds:20,startLivenessMilliseconds:20} as never});
  await new Promise(done=>setTimeout(done,50));
  const server=await listen(moved.endpoint);
  const answer=await connecting;answer.socket.destroy();server.close();
  expect(answer.implementation).toBe(movedCode);expect(answer.runtime.endpoint).toBe(moved.endpoint);expect(answer.started).toBe(true);
  const said=progress.find(frame=>frame.message?.en?.includes("changed while the graph service started"));
  expect(said?.message?.de).toContain("geändert");
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a wait that reaches the start ceiling ends with a typed error in both languages, and the wait texts name their fields",async()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base);
 try{
  const failure:any=await connectHostV1({implementation:basename(base)+"-nobody-listens",environment,platform:startPlatform,languages:["en"],spawnService:async()=>({alive:()=>true}),policy:{startCeilingMilliseconds:300,startTimeoutMilliseconds:300,startPollMilliseconds:20,startLivenessMilliseconds:20} as never}).then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(HostUnavailableErrorV1);expect(failure.reason).toBe("timeout");
  expect(failure.message).toContain("did not answer");expect(failure.message).toContain("antwortet");
  for(const language of["en","de"])expect(waitMessagesV1("ceiling",{seconds:1,seen:1},[language])[language]).not.toMatch(/\{\w+\}/u);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("startup refusal keeps the live ceiling, unknown PID, and bounded logs for both candidate endpoints",async()=>{
 const db=new Database(":memory:");
 try{
  for(const row of waitSchema.definitions.TimeoutCases.const){
   const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base),implementation=basename(base)+"-first",next=basename(base)+"-moved",first=hostEndpointsV1(implementation,environment,startPlatform),moved=hostEndpointsV1(next,environment,startPlatform),alive=row.pid!==null;
   try{
    mkdirSync(first.directory,{recursive:true,mode:0o700});mkdirSync(moved.directory,{recursive:true,mode:0o700});
    writeFileSync(first.log,"expired résumé 🙂 line\n".repeat(1200));
    let calls=0;
    const failure:any=await connectHostV1({implementation,environment,platform:startPlatform,languages:["en","de"],identify:()=>++calls>1&&alive?next:implementation,spawnService:()=>{
     appendFileSync(first.log,"first startup marker\n");
     if(alive){writeFileSync(moved.log,"ignored large moved line with résumé 🙂\n".repeat(1200));appendFileSync(moved.log,"moved startup marker\n");}
     return alive?{pid:row.pid,alive:()=>true}:undefined;
    },policy:{startCeilingMilliseconds:row.mode==="phase-stall"?20000:2350,startTimeoutMilliseconds:250,startStallMilliseconds:row.mode==="phase-stall"?2300:3600000,startPollMilliseconds:20,startLivenessMilliseconds:20}}).then(()=>undefined,error=>error);
    expect(failure,String(failure?.stack)).toBeInstanceOf(HostUnavailableErrorV1);
    expect(failure.reason).toBe("timeout");
    expect(failure.startup.mode).toBe(row.mode);expect(failure.startup.pid).toBe(row.pid);expect(failure.startup.seen).toBe(row.implementationCount);
    const oracle=db.query("select 1+(?1 is not null) seen, ?1 pid").get(row.pid);
    expect<unknown>({seen:failure.startup.seen,pid:failure.startup.pid}).toEqual(oracle);
    expect(failure.startup.candidates.map((candidate:{tag:string})=>candidate.tag)).toEqual(alive?[first.tag,moved.tag]:[first.tag]);
    expect(failure.startup.candidates[0].log).toBe("first startup marker");
    if(alive)expect(failure.startup.candidates[1].log).toContain("moved startup marker");
    const rendered:any=refusalOfPlanV1(failure,"de",{HostUnavailableErrorV1,PlanRefusedErrorV1});
    expect(rendered.values.reason).toContain(alive?"PID 4242":"kein laufender Prozess");
    expect(rendered.values.reason).toContain(first.tag);expect(rendered.values.reason).toContain("first startup marker");expect(rendered.values.reason).not.toContain("expired résumé");
    expect(rendered.values.reason.length).toBeLessThan(760);
   }finally{rmSync(base,{recursive:true,force:true});}
  }
 }finally{db.close();}
},20000);

test("a service that refused to start leaves its typed refusal in both languages and the waiting client fails with it at once, while the service still lives",async()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base),code=basename(base)+"-refused",runtime=hostEndpointsV1(code,environment,startPlatform),{appendStartupRefusalRowV1}=await import("../../🧾️exit-log/🟨️.mjs");
 const message={en:"Not enough storage to publish the publication of the nx SDK",de:"Zu wenig Speicher, um das Veröffentlichung des nx-SDK zu veröffentlichen"};
 try{
  const began=Date.now(),failure:any=await connectHostV1({implementation:code,environment,platform:startPlatform,languages:["en","de"],spawnService:async({runtime:started}:any)=>{appendStartupRefusalRowV1(started.exits,{tag:started.tag,pid:4242,refusal:{code:"disk",retry:"never",message}});return{alive:()=>true};},policy:{startCeilingMilliseconds:60000,startTimeoutMilliseconds:60000,startPollMilliseconds:20,startLivenessMilliseconds:20}}).catch((error:unknown)=>error);
  expect(failure).toBeInstanceOf(PlanRefusedErrorV1);expect(failure.code).toBe("disk");expect(failure.retry).toBe("never");expect(failure.message_).toEqual(message);
  expect(Date.now()-began).toBeLessThan(5000);
  expect(appendStartupRefusalRowV1(runtime.exits,{tag:runtime.tag,pid:4242,refusal:{code:"disk",retry:"never",message}})).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("the start ceiling counts from the last move of the implementation, so edits during the start cannot use up the wait of the service that is coming up",async()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base),first=basename(base)+"-first",next=basename(base)+"-moved",began=Date.now();
 try{
  const failure:any=await connectHostV1({implementation:first,environment,platform:startPlatform,languages:["en"],identify:()=>Date.now()-began>1500?next:first,spawnService:()=>({alive:()=>true}),policy:{startCeilingMilliseconds:2600,startTimeoutMilliseconds:2600,startPollMilliseconds:50,startLivenessMilliseconds:50}}).then(()=>undefined,error=>error);
  expect(failure).toBeInstanceOf(HostUnavailableErrorV1);expect(failure.reason).toBe("timeout");
  expect(Date.now()-began).toBeGreaterThanOrEqual(4400);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a service that lives but reports no new phase or line for the stall limit ends the wait with a typed error that names the phase, while a service that keeps reporting is left alone",async()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),environment=privateEnvironment(base),stuck=basename(base)+"-stuck",busy=basename(base)+"-busy",policy={startCeilingMilliseconds:1500,startTimeoutMilliseconds:60000,startStallMilliseconds:400,startPollMilliseconds:20,startLivenessMilliseconds:20};
 try{
  const idle=hostEndpointsV1(stuck,environment,startPlatform),beat=(path:string,seconds:number)=>appendFileSync(path,"[repo] still working after "+seconds+" s; last phase started: source.served\n[repository:command] still running after "+seconds+" s\n[script] {\"owner\":\"repository:build\",\"command\":\"repo\",\"stage\":\"running\"}\n");
  let seconds=0,timer:ReturnType<typeof setInterval>|undefined;
  const failure:any=await connectHostV1({implementation:stuck,environment,platform:startPlatform,languages:["en","de"],spawnService:({runtime}:any)=>{appendFileSync(runtime.log,"access-proof version=3 root=/r\n");timer=setInterval(()=>beat(runtime.log,seconds+=5),30);return{pid:4242,alive:()=>true};},policy,loadPerCore:()=>0,treeCpu:async()=>null}).then(()=>undefined,error=>error);
  clearInterval(timer);
  expect(failure).toBeInstanceOf(HostUnavailableErrorV1);expect(failure.reason).toBe("timeout");expect(failure.startup.mode).toBe("phase-stall");expect(failure.startup.phase).toBe("source.served");
  const rendered:any=refusalOfPlanV1(failure,"en",{HostUnavailableErrorV1,PlanRefusedErrorV1}),german:any=refusalOfPlanV1(failure,"de",{HostUnavailableErrorV1,PlanRefusedErrorV1});
  expect(rendered.values.reason).toContain("no progress in phase source.served");expect(german.values.reason).toContain("keinen Fortschritt in der Phase source.served");
  expect(idle.tag).toBe(failure.startup.candidates[0].tag);
  let step=0,ticker:ReturnType<typeof setInterval>|undefined;
  const alive:any=await connectHostV1({implementation:busy,environment,platform:startPlatform,languages:["en"],spawnService:({runtime}:any)=>{ticker=setInterval(()=>appendFileSync(runtime.log,"[script] {\"stage\":\"running\",\"activity\":{\"resource\":\"build:graph-phase:"+step+++"\"}}\n"),60);return{alive:()=>true};},policy,loadPerCore:()=>0,treeCpu:async()=>null}).then(()=>undefined,error=>error);
  clearInterval(ticker);
  expect(alive.startup.mode).toBe("live-ceiling");
 }finally{rmSync(base,{recursive:true,force:true});}
},20000);

test("the start progress watch counts a new line or a new phase and never a heartbeat of an unchanged phase",()=>{
 const base=mkdtempSync(join(shortBase,"start-identity-")),path=join(base,"host.log");
 try{
  writeFileSync(path,"old line\n");
  const moved=createStartProgressV1(path,Buffer.byteLength("old line\n"));
  expect(moved()).toBe(false);
  appendFileSync(path,"[repo] still working after 5 s; last phase started: source.served\n");expect(moved()).toBe(true);
  appendFileSync(path,"[repo] still working after 35 s; last phase started: source.served\n[repository:command] still running after 40 s\n");expect(moved()).toBe(false);
  appendFileSync(path,"[repo] still working after 65 s; last phase started: source.capture (walked 12 files, now a)\n");expect(moved()).toBe(true);
  appendFileSync(path,"[repo] still working after 95 s; last phase started: source.capture (walked 12 files, now b)\n[repo] still wor");expect(moved()).toBe(false);
  appendFileSync(path,"king after 125 s; last phase started: source.capture (walked 40 files, now c)\n");expect(moved()).toBe(true);
  appendFileSync(path,"graph-snapshot {}\n");expect(moved()).toBe(true);
  expect(moved()).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
