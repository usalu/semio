/** 🫥️ Contract: the silence of one plan is not the silence of the service. A service process that lives but answers nothing (paged out by a swapping host) does not lose the plan of its client, a service that answers a fresh connection while the plan stays quiet has lost the plan and the client asks again, a dead service ends the wait, and a hand-over or a change of the service generation is followed without using up the attempts. The worker of a plan that the host holds is kept audible by the service (a typed notice in the progress line).
 * @see ../../🚪️client/🛰️plan/🟨️.mjs
 * @see ../../🏛️service/🌐️host/🟨️.mjs
 * @see ../💓️keepalive/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import {chmodSync,copyFileSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {createServer,type Socket} from "node:net";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {HostUnavailableErrorV1,probeServiceV1,requestPlanV1} from "../../🚪️client/🛰️plan/🟨️.mjs";
import {createFrameDecoderV1,encodeFrameV1} from "../../📨️protocol/🟨️.mjs";
import {HOST_POLICY_V1,renderBothV1} from "../../📨️protocol/🎚️policy/🟨️.mjs";
import {hostEndpointsV1} from "../../📨️protocol/📍️endpoint/🏠️host/🟨️.mjs";
import * as hostService from "../../🏛️service/🌐️host/🟨️.mjs";
import {createGraphPlannerPortV1} from "../../🔌️ports/🧭️plan/🟨️.mjs";
import {HERE} from "../🟦️.ts";
import staleRefreshCases from "./stale-refresh.json" with {type:"json"};
import {snapshotRefresherSetV1} from "../../../📸️snapshot/📌️read/🟦️.ts";

const base=mkdtempSync(join(process.platform==="win32"?tmpdir():"/tmp","qs-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const REPLY={t:"plan-reply",revision:"r",plan:{tasks:[]},progress:[],cacheHits:false};
const testEnvironment=(dir:string)=>({XDG_RUNTIME_DIR:dir,TMPDIR:dir,LOCALAPPDATA:dir});
const {createHostServiceV1}=hostService;

test("a slow client has bounded progress writes and receives reliable replies in order", async()=>{
 const oracle=new Database(":memory:");
 try{
  oracle.run("CREATE TABLE expected (frame TEXT); INSERT INTO expected VALUES ('progress'), ('plan-reply'), ('pong'), ('progress')");
  const frames:string[]=[],decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onFrame:frame=>frames.push(frame.t),onError:error=>{throw error;}});
  let blocked=true;
  const socket=Object.assign(new EventEmitter(),{destroyed:false,writable:true,write:(bytes:Uint8Array)=>{decoder.push(bytes);return !blocked;}});
  const connection={socket,sentAt:0,waitingForDrain:undefined};
  const send=(frame:object,at=1)=>hostService.sendHostFrameV1(connection,frame,()=>at);
  const firstProgress=send({t:"progress",id:9}).then(()=>true);
  expect(await Promise.race([firstProgress,Promise.resolve().then(()=>false)])).toBe(true);
  await Promise.all(Array.from({length:20},()=>send({t:"progress",id:9},2)));
  const replies=[send({...REPLY,id:9},3),send({t:"pong",n:10},4)];
  expect(connection.sentAt).toBe(1);
  expect(frames).toEqual(["progress"]);
  expect(socket.listenerCount("drain")).toBe(1);
  expect(socket.listenerCount("close")).toBe(1);
  blocked=false;
  socket.emit("drain");
  await Promise.all(replies);
  expect(connection.sentAt).toBe(4);
  await send({t:"progress",id:11},5);
  expect(frames).toEqual(oracle.query("SELECT frame FROM expected ORDER BY rowid").values().flat() as string[]);
  blocked=true;
  const pending=send({t:"pong",n:12});
  const skippedOnClose=send({t:"pong",n:13});
  socket.destroyed=true;
  socket.emit("close");
  await Promise.all([pending,skippedOnClose]);
  expect(frames).toHaveLength(5);
  expect(socket.listenerCount("drain")).toBe(0);
  expect(socket.listenerCount("close")).toBe(0);
 }finally{oracle.close();}
});
const fixture=async(name:string,behave:(plan:{n:number;socket:Socket;id:number;frame:any},connection:{hello:number})=>void,options:{answerHello?:(count:number)=>boolean;pid?:number}={})=>{
 const dir=join(base,name);mkdirSync(dir,{recursive:true});
 const root=join(base,"w-"+name);mkdirSync(root,{recursive:true});
 const env=testEnvironment(dir),implementation=createHash("sha256").update("quiet-"+name).digest("hex"),runtime=hostEndpointsV1(implementation,env,undefined,undefined,root);
 mkdirSync(runtime.directory,{recursive:true,mode:0o700});chmodSync(runtime.directory,0o700);writeFileSync(runtime.key,Buffer.alloc(32,7),{mode:0o600});
 let plans=0,hellos=0;const sockets=new Set<Socket>(),server=createServer(socket=>{
  sockets.add(socket);
  const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onError:()=>undefined,onFrame:(frame:any)=>{
   if(frame.t==="hello"){hellos++;if(options.answerHello?.(hellos)!==false)socket.write(encodeFrameV1({t:"welcome",v:1,features:["plan","host-status"],service:{pid:options.pid??process.pid}}));}
   if(frame.t==="plan"){plans++;behave({n:plans,socket,id:frame.id,frame},{hello:hellos});}
  }});
  socket.on("data",chunk=>decoder.push(chunk));socket.on("error",()=>undefined);
 });
 await new Promise<void>(resolve=>server.listen(runtime.endpoint,resolve));
 const close=async()=>{for(const socket of sockets)socket.destroy();await new Promise<void>(resolve=>server.close(()=>resolve()));};
 const ask=(extra:Record<string,unknown>={})=>requestPlanV1({root,implementation,targets:["app:test"],agent:"a",language:"en",environment:env,arguments:["run","x"],tool:"nx",...extra} as never);
 const stopListening=()=>new Promise<void>(resolve=>server.close(()=>resolve()));
 return {ask,close,stopListening,runtime,implementation,root,counts:()=>({plans,hellos})};
};
const within=<T>(work:Promise<T>,milliseconds:number)=>Promise.race([work,new Promise<never>((_,reject)=>setTimeout(()=>reject(new Error("no answer within "+milliseconds+" ms")),milliseconds))]);
const progress=(socket:Socket,id:number)=>socket.write(encodeFrameV1({t:"progress",id,phase:"load",done:0,total:1,message:{en:"Loading",de:"Lade"}}));

test("a service process that lives but answers nothing does not lose the plan: the client keeps waiting, says so in both languages, and receives the reply when the service wakes",async()=>{
 let starved=true,late!:()=>void;
 const f=await fixture("starved",({socket,id})=>{progress(socket,id);late=()=>socket.write(encodeFrameV1({...REPLY,id}));},{answerHello:count=>count===1||!starved});
 const texts:string[]=[];
 try{
  const asked=f.ask({silenceMilliseconds:150,quietHoldMilliseconds:20000,probe:(input:any)=>probeServiceV1({...input,milliseconds:80}),onProgress:(frame:any)=>{if(frame.phase==="alive")texts.push(frame.message.en+" | "+frame.message.de);}});
  await Bun.sleep(900);
  expect(texts.length).toBeGreaterThan(0);expect(texts[0]).toContain("process lives but answers nothing");expect(texts[0]).toContain("Graphdienst-Prozess lebt");
  expect(f.counts().plans).toBe(1);
  starved=false;late();
  expect((await asked).reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(1);
 }finally{await f.close();}
},20000);

test("a service that answers a fresh connection while the plan stays quiet has lost the plan: silent, and the client asks again",async()=>{
 const f=await fixture("answering",({socket,id,n})=>{progress(socket,id);if(n>=2)socket.write(encodeFrameV1({...REPLY,id}));});
 try{
  const answer=await f.ask({silenceMilliseconds:150,quietHoldMilliseconds:20000,probe:(input:any)=>probeServiceV1({...input,milliseconds:200})});
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(2);
 }finally{await f.close();}
},20000);

test("a service nobody listens to any more ends the wait as silent",async()=>{
 const f=await fixture("dead",({socket,id})=>progress(socket,id));
 const first=f.ask({silenceMilliseconds:150,attempts:1,probe:async()=>"dead"}).then(()=>undefined,error=>error);
 const error:any=await first;
 expect(error).toBeInstanceOf(HostUnavailableErrorV1);expect(error.reason).toBe("silent");
 await f.close();
 expect(await probeServiceV1({runtime:f.runtime,implementation:f.implementation,agent:"a",workspace:f.root})).toBe("dead");
},20000);

test("a plan that is held past the declared hold of a starved service is given up as silent",async()=>{
 const f=await fixture("hold",({socket,id})=>progress(socket,id),{answerHello:count=>count===1});
 try{
  const error:any=await f.ask({silenceMilliseconds:100,attempts:1,quietHoldMilliseconds:500,probe:(input:any)=>probeServiceV1({...input,milliseconds:60})}).then(()=>undefined,reason=>reason);
  expect(error.reason).toBe("silent");
 }finally{await f.close();}
},20000);

test("a hand-over refusal after progress is followed: the client asks the successor again, keeps its attempts and says which follow it is",async()=>{
 const f=await fixture("handover",({socket,id,n})=>{progress(socket,id);if(n===1)socket.write(encodeFrameV1({t:"refused",id,code:"handover",message:renderBothV1("host-service-handover",{reason:"superseded"}),retry:"later"}));else socket.write(encodeFrameV1({...REPLY,id}));});
 const lines:string[]=[];
 try{
  const answer=await f.ask({attempts:1,onProgress:(frame:any)=>{if(frame.phase==="start")lines.push(frame.message.en+" | "+frame.message.de);}});
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(2);
  expect(lines.join("\n")).toContain("follows the successor");expect(lines.join("\n")).toContain("folgt dem Nachfolger");expect(lines.join("\n")).toContain("follow 1 of "+HOST_POLICY_V1.generationFollowMaximum);
 }finally{await f.close();}
},30000);

test("a lost connection after progress while the code of the service changed follows the new generation without using up the attempts",async()=>{
 const f=await fixture("generation",({socket,id,n})=>{progress(socket,id);if(n<=2)setTimeout(()=>socket.destroy(),30);else socket.write(encodeFrameV1({...REPLY,id}));});
 try{
  const answer=await f.ask({attempts:1,identify:()=>"b".repeat(64)});
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(3);
 }finally{await f.close();}
},40000);

test("a plan whose service was replaced and whose worker reports no original work is asked again of the successor although the service keeps sending keepalive progress",async()=>{
 const f=await fixture("replaced-quiet",({socket,id,n})=>{
  if(n>=2){socket.write(encodeFrameV1({...REPLY,id}));return;}
  progress(socket,id);
  const beat=setInterval(()=>{if(socket.destroyed)clearInterval(beat);else socket.write(encodeFrameV1({t:"progress",id,phase:"slice",done:0,total:0,message:{en:"Reading",de:"Lese"}}));},20);
  socket.on("close",()=>clearInterval(beat));
 });
 const lines:string[]=[];
 try{
  const answer=await within(f.ask({attempts:1,silenceMilliseconds:200,replacedQuietMilliseconds:300,identify:()=>"b".repeat(64),onProgress:(frame:any)=>{if(frame.phase==="start")lines.push(frame.message.en);}}),20000);
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(2);
  expect(lines.join("\n")).toContain("follow 1 of ");
 }finally{await f.close();}
},30000);

test("the same keepalive without a replacement keeps the plan: the service is not asked again",async()=>{
 const f=await fixture("unreplaced-quiet",({socket,id})=>{
  progress(socket,id);
  const beat=setInterval(()=>{if(socket.destroyed)clearInterval(beat);else socket.write(encodeFrameV1({t:"progress",id,phase:"slice",done:0,total:0,message:{en:"Reading",de:"Lese"}}));},20);
  setTimeout(()=>{clearInterval(beat);socket.write(encodeFrameV1({...REPLY,id}));},900);
  socket.on("close",()=>clearInterval(beat));
 });
 try{
  const answer=await within(f.ask({attempts:1,silenceMilliseconds:200,replacedQuietMilliseconds:300,identify:()=>undefined}),20000);
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(1);
 }finally{await f.close();}
},30000);

test("the declared policy keeps the follow bound, the probe and the hold finite, and the quiet notices exist in both languages",()=>{
 for(const name of["generationFollowMaximum","generationFollowMilliseconds","quietProbeMilliseconds","quietHoldMilliseconds","replacedQuietMilliseconds","workerQuietNoticeMilliseconds"])expect(Number.isSafeInteger((HOST_POLICY_V1 as any)[name])&&(HOST_POLICY_V1 as any)[name]>0,name).toBe(true);
 expect(HOST_POLICY_V1.quietProbeMilliseconds).toBeLessThan(HOST_POLICY_V1.planSilenceMilliseconds);
 for(const [key,fields] of[["host-slice-owners-worker-quiet",{seconds:5,limit:40,owners:"",used:0,budget:0,kind:"",minimum:0,floor:0,cause:""}],["host-service-quiet",{seconds:130,held:130,limit:1800}],["host-service-handover-follow",{count:1,limit:64}]] as const){
  const text=renderBothV1(key,fields as never) as {en:string;de:string};
  expect(text.en.length,key).toBeGreaterThan(20);expect(text.de.length,key).toBeGreaterThan(20);expect(text.en).not.toContain("{");expect(text.de).not.toContain("{");
 }
});

test("while the worker of a plan reports nothing (held by the host, waiting for capacity) the service keeps sending typed progress with a notice that says so in both languages",async()=>{
 const dir=join(base,"worker-quiet");mkdirSync(dir,{recursive:true});
 const root=join(base,"w-worker");mkdirSync(root,{recursive:true});
 const env=testEnvironment(dir),implementation=createHash("sha256").update("quiet-worker").digest("hex"),runtime=hostEndpointsV1(implementation,env,undefined,undefined,root);
 copyFileSync(join(HERE,"🧫️fixtures/🛰️host-graph.json"),join(root,"graph.json"));
 const graph=JSON.parse(readFileSync(join(HERE,"🧫️fixtures/🛰️host-graph.json"),"utf8"));
 let release!:()=>void;const gate=new Promise<void>(resolve=>{release=resolve;});
 const planner=createGraphPlannerPortV1({identify:async()=>"w".repeat(64),loadGraph:async()=>graph,loadSlice:async({onProgress}:any)=>{
  for(let tick=0;tick<6;tick++){
   onProgress(tick*40,{phase:"queue",done:0,total:0,running:[],decision:{key:"queued-pool",used:1,budget:1,limit:1}},false);
   await Bun.sleep(40);
  }
  for(let tick=0;tick<6;tick++){
   onProgress(tick*40,{phase:"reservation",done:0,total:0,running:[],decision:{key:"predecessor",used:42,budget:1,kind:"42",limit:1}},false);
   await Bun.sleep(40);
  }
  onProgress(10,{phase:"reservation",done:0,total:0,reservation:{requested:2604,wait:{}}},false);
  for(let tick=0;tick<12;tick++){await Bun.sleep(40);onProgress(50+tick*40,{phase:"reservation",done:0,total:0,reservation:{requested:2604,wait:{}}},false);}
  await gate;return {graph};
 }});
 const service=createHostServiceV1({runtime,implementation,ports:{planner},policy:{residentCheckMilliseconds:50,requestKeepaliveMilliseconds:100,workerQuietNoticeMilliseconds:120}});
 const lines:string[]=[];
 await service.start();
 try{
  const asked=requestPlanV1({root:realpathSync(root),implementation,targets:["app:test"],agent:"a",language:"en",environment:env,arguments:["run","x"],tool:"nx",onProgress:(frame:any)=>{if(frame.phase==="slice")lines.push(frame.message.en+" | "+frame.message.de);}});
  for(let i=0;i<200&&!lines.some(line=>!line.includes("free slice worker")&&line.includes("without a report"));i++)await Bun.sleep(20);
  const queued=lines.filter(line=>line.includes("free slice worker"));
  expect(queued.length).toBeGreaterThanOrEqual(4);
  expect(queued.every(line=>line.includes("freien Slice-Worker"))).toBe(true);
  const predecessor=lines.filter(line=>line.includes("previous service generation"));
 expect(predecessor.length).toBeGreaterThanOrEqual(4);
 expect(predecessor.every(line=>line.includes("vorherige Dienstgeneration"))).toBe(true);
 const own=lines.filter(line=>!line.includes("free slice worker")&&!line.includes("previous service generation"));
  expect(own[0]).toBeDefined();
  const elapsed=own.findIndex(line=>line.includes("without a report"));
  expect(elapsed).toBeGreaterThan(0);
  const db=new Database(":memory:");
  try{
   const expected=db.query<{notice:number},[string,number]>("select case when ?1 = 'worker' and ?2 = 1 then 1 else 0 end as notice");
   const notices=(frames:string[])=>frames.map(line=>Number(line.includes("without a report")));
   expect(notices(queued)).toEqual(queued.map(()=>expected.get("queue",1)!.notice));
   expect(notices(predecessor)).toEqual(predecessor.map(()=>expected.get("predecessor",1)!.notice));
   expect(notices([own[0]!,own[elapsed]!])).toEqual([expected.get("worker",0)!.notice,expected.get("worker",1)!.notice]);
  }finally{db.close();}
  const quiet=own[elapsed];
  expect(quiet).toBeDefined();expect(quiet).toContain("keeps this plan");expect(quiet).toContain("behält diesen Plan");
  release();await asked.catch(()=>undefined);
 }finally{release();await service.stop("test");}
},20000);

const successor=async(env:Record<string,string>,implementation:string,root:string)=>{
 const runtime=hostEndpointsV1(implementation,env,undefined,undefined,root);mkdirSync(runtime.directory,{recursive:true,mode:0o700});chmodSync(runtime.directory,0o700);writeFileSync(runtime.key,Buffer.alloc(32,7),{mode:0o600});
 let plans=0;const sockets=new Set<Socket>(),server=createServer(socket=>{
  sockets.add(socket);
  const decoder=createFrameDecoderV1({maximumFrameBytes:HOST_POLICY_V1.maximumFrameBytes,onError:()=>undefined,onFrame:(frame:any)=>{
   if(frame.t==="hello")socket.write(encodeFrameV1({t:"welcome",v:1,features:["plan","host-status"],service:{pid:process.pid}}));
   if(frame.t==="plan"){plans++;socket.write(encodeFrameV1({...REPLY,id:frame.id}));}
  }});
  socket.on("data",chunk=>decoder.push(chunk));socket.on("error",()=>undefined);
 });
 await new Promise<void>(resolve=>server.listen(runtime.endpoint,resolve));
 return{plans:()=>plans,close:async()=>{for(const socket of sockets)socket.destroy();await new Promise<void>(resolve=>server.close(()=>resolve()));}};
};

test("hold, then a second silence, then the service is gone, then follow: the client holds while the process lives and answers nothing, sees the process gone at the next silence and follows the successor with the plan kept",async()=>{
 const doomed=Bun.spawn(["sleep","30"]);let starved=true,old!:Awaited<ReturnType<typeof fixture>>;
 old=await fixture("gone",({socket,id})=>progress(socket,id),{answerHello:count=>count===1||!starved,pid:doomed.pid});
 const next=await successor(testEnvironment(join(base,"gone")),"b".repeat(64),old.root);
 const texts:string[]=[];
 try{
  const asked=old.ask({silenceMilliseconds:150,quietHoldMilliseconds:30000,identify:()=>"b".repeat(64),spawnService:async()=>undefined,probe:(input:any)=>probeServiceV1({...input,milliseconds:80}),onProgress:(frame:any)=>{if(frame.phase==="alive"||frame.phase==="start")texts.push(frame.message.en);}});
  for(let wait=0;wait<100&&!texts.some(text=>text.includes("answers nothing"));wait++)await Bun.sleep(30);
  expect(texts.some(text=>text.includes("answers nothing")),"the first silence is held").toBe(true);
  doomed.kill();await doomed.exited;await old.stopListening();
  const answer=await asked;
  expect(answer.reply.t).toBe("plan-reply");expect(next.plans()).toBe(1);
  expect(texts.some(text=>text.includes("follows the successor"))).toBe(true);
 }finally{doomed.kill();await old.close();await next.close();}
},40000);

test("when no successor can be followed the final verdict names the branch that decided, in both languages, with the pid and the counts",async()=>{
 const doomed=Bun.spawn(["sleep","30"]);
 const f=await fixture("verdict",({socket,id})=>progress(socket,id),{answerHello:count=>count===1,pid:doomed.pid});
 try{
  setTimeout(()=>{doomed.kill();void f.stopListening();},500);
  const error:any=await f.ask({silenceMilliseconds:150,attempts:1,quietHoldMilliseconds:30000,probe:(input:any)=>probeServiceV1({...input,milliseconds:80})}).then(()=>undefined,reason=>reason);
  expect(["silent","down"]).toContain(error.reason);
  expect(error.message).toContain("Decided by: a fresh connection was not answered and the service process is gone");
  expect(error.message).toContain("Entschieden durch: eine frische Verbindung blieb unbeantwortet");
  expect(error.message).toContain("service pid "+doomed.pid);expect(error.message).toContain("process gone");
  expect((error.planSilence??error.afterSilence).decision).toMatchObject({branch:"probe-dead",probe:"dead",servicePid:doomed.pid,pidAlive:false});
 }finally{doomed.kill();await f.close();}
},30000);

test("a client that was itself stalled does not count its own sleep as the silence of the service: data that arrives after a long event loop pause is read before the silence is judged",async()=>{
 const f=await fixture("stall",({socket,id,n})=>{progress(socket,id);setTimeout(()=>socket.write(encodeFrameV1({...REPLY,id})),n===1?400:0);});
 try{
  const sleeper=setInterval(()=>{const until=Date.now()+260;while(Date.now()<until);},100);
  const answer=await f.ask({silenceMilliseconds:200,attempts:1,probe:async()=>"answered"}).finally(()=>clearInterval(sleeper));
  expect(answer.reply.t).toBe("plan-reply");expect(f.counts().plans).toBe(1);
 }finally{await f.close();}
},30000);


test("a single automatic planning cut retries once while batched plans retain their cut",async()=>{
 const seen:string[]=[],fields={importer:"owner/a.ts",missing:"owner/b.ts"};
 const f=await fixture("stale-cut",({socket,id,n,frame})=>{
  seen.push(frame.snapshot?.digest ?? "none");
  if(n===1)socket.write(encodeFrameV1({t:"refused",id,code:"snapshot-stale",message:renderBothV1("host-slice-snapshot-stale",fields),fields,retry:"later"}));
  else socket.write(encodeFrameV1({...REPLY,id}));
 });
 const cut=join(base,"stale-cut-lane"),receipt=join(base,"stale-cut-lane.receipt.json"),first="sha256:"+"a".repeat(64),next="sha256:"+"b".repeat(64);
 mkdirSync(cut,{recursive:true});
 writeFileSync(receipt,JSON.stringify({version:1,digest:first,files:1,copied:1,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:f.root,snapshotRoot:cut,mode:"digest"}));
 const environment={...testEnvironment(join(base,"stale-cut")),SEMIO_SOURCE_SNAPSHOT:first,SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt};
 let refreshes=0;
 try{
  const result=await f.ask({environment,refreshSnapshot:async()=>{refreshes++;return{digest:next,root:cut};},snapshotRefresh:{maximum:3,settleMilliseconds:1}});
  expect(result.reply.t).toBe("plan-reply");expect(seen).toEqual([first,next]);expect(refreshes).toBe(1);
 }finally{await f.close();}
 const g=await fixture("stale-batch",({socket,id})=>socket.write(encodeFrameV1({t:"refused",id,code:"snapshot-stale",message:renderBothV1("host-slice-snapshot-stale",fields),fields,retry:"later"})));
 writeFileSync(receipt,JSON.stringify({version:1,digest:first,files:1,copied:1,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:g.root,snapshotRoot:cut,mode:"digest"}));
 const batchEnvironment={...environment,XDG_RUNTIME_DIR:join(base,"stale-batch"),TMPDIR:join(base,"stale-batch"),LOCALAPPDATA:join(base,"stale-batch")};
 try{
  const error=await g.ask({environment:batchEnvironment,batch:"abcdefgh",refreshSnapshot:async()=>{refreshes++;return{digest:next,root:cut};},snapshotRefresh:{maximum:3,settleMilliseconds:1}}).then(()=>undefined,error=>error);
  expect(error.code).toBe("snapshot-stale");expect(g.counts().plans).toBe(1);expect(refreshes).toBe(1);
 }finally{await g.close();}
 const h=await fixture("stale-again",({socket,id})=>socket.write(encodeFrameV1({t:"refused",id,code:"snapshot-stale",message:renderBothV1("host-slice-snapshot-stale",fields),fields,retry:"later"})));
 writeFileSync(receipt,JSON.stringify({version:1,digest:first,files:1,copied:1,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:h.root,snapshotRoot:cut,mode:"digest"}));
 const repeatEnvironment={...environment,XDG_RUNTIME_DIR:join(base,"stale-again"),TMPDIR:join(base,"stale-again"),LOCALAPPDATA:join(base,"stale-again")};
 try{
  const error=await h.ask({environment:repeatEnvironment,refreshSnapshot:async()=>{refreshes++;return{digest:next,root:cut};},snapshotRefresh:{maximum:3,settleMilliseconds:1}}).then(()=>undefined,error=>error);
  expect(error.code).toBe("snapshot-stale");expect(h.counts().plans).toBe(2);expect(refreshes).toBe(2);
 }finally{await h.close();}
});


test("stale snapshot announces an update only for an actually registered refresher",async()=>{
 const oracle=new Database(":memory:");
 try{for(const row of staleRefreshCases){
  const expected=oracle.query("select ?1 as reports, 1 + ?1 as plans").get(Number(row.registered)) as {reports:number;plans:number};
  expect(expected.plans).toBe(row.plans);
  const fields={importer:"owner/a.ts",missing:"owner/b.ts"};
  const f=await fixture("actual-refresh-"+row.id,({socket,id,n})=>{if(n===1)socket.write(encodeFrameV1({t:"refused",id,code:"snapshot-stale",message:renderBothV1("host-slice-snapshot-stale",fields),fields,retry:"later"}));else socket.write(encodeFrameV1({...REPLY,id}));});
  const cut=join(base,"actual-cut-"+row.id),receipt=cut+".receipt.json",first="sha256:"+"c".repeat(64),next="sha256:"+"d".repeat(64),messages:string[]=[];mkdirSync(cut,{recursive:true});
  writeFileSync(receipt,JSON.stringify({version:1,digest:first,files:1,copied:1,removed:0,rounds:1,consistent:true,seconds:0,liveRoot:f.root,snapshotRoot:cut,mode:row.mode}));
  const environment={...testEnvironment(join(base,"actual-refresh-"+row.id)),SEMIO_SOURCE_SNAPSHOT:first,SEMIO_SOURCE_SNAPSHOT_RECEIPT:receipt};
  if(row.registered)snapshotRefresherSetV1(receipt,async()=>({digest:next,root:cut}));
  try{const result=await within(f.ask({environment,...row.mode==="root"?{root:cut}:{},snapshotRefresh:{maximum:1,settleMilliseconds:row.registered?1:5000},onProgress:(frame:any)=>messages.push(frame.message.en)}),2000).then(value=>({value}),error=>({error}));
   if(row.registered)expect("value" in result).toBe(true);else expect((result as {error:any}).error.code,String((result as {error:any}).error)).toBe("snapshot-stale");
   expect(f.counts().plans).toBe(expected.plans);expect(messages.some(message=>message.includes("Waiting")&&message.includes("updating the snapshot"))).toBe(Boolean(expected.reports));
  }finally{snapshotRefresherSetV1(receipt,undefined);await f.close();}
 }}finally{oracle.close();}
});
