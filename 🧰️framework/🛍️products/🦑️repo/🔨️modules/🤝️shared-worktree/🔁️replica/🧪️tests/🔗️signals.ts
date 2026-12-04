import {expect,test} from "bun:test";
import {heapStats} from "bun:jsc";
import {Glob} from "bun";
import {join,posix} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import {followAbort} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {awaitHealthyTreeV1,foldEditHealthV1} from "../🚒️edit-health/🟦️.ts";
import {advertiseFleetServiceV1} from "../../🗺️topology/🧭️addresses/🟦️.ts";
import {fleetHttpProbeV1} from "../../🗺️topology/⌨️command/🟦️.ts";

const moduleRoot=join(import.meta.dirname,"..",".."),onceAllowed=["signal=AbortSignal.any([outer,restartSignal.signal])","attestSignal=AbortSignal.any([signal,attestController.signal])"];

/** 👂️ A controller whose signal counts the abort listeners registered on it now. */
function counted():{controller:AbortController;listening:()=>number}{
 const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
 return {controller,listening:()=>live.size};
}

const liveSignals=():number=>{Bun.gc(true);return heapStats().objectTypeCounts.AbortSignal??0;};

test("N edit-health checks on one long-lived signal leave no abort listener on it and no signal alive, healthy or after a wait whose sleep keeps its listener (a composite AbortSignal.any per check kept one signal alive per wait)",async()=>{
 const {controller,listening}=counted(),turns=20_000,before=liveSignals();
 let clock=0;
 const base={now:()=>clock,sleep:async(milliseconds:number,signal?:AbortSignal)=>{signal?.addEventListener("abort",()=>{},{once:true});clock+=milliseconds;},say:()=>{},signal:controller.signal};
 for(let turn=0;turn<turns;turn++)expect(await awaitHealthyTreeV1({...base,read:async()=>[]})).toBe("healthy");
 let reads=0;
 const broken=async()=>reads++%2===0?[foldEditHealthV1(undefined,"m1","typescript",{status:"broken",files:["a.ts"],diagnostics:[{file:"a.ts",line:3,code:"TS2322",message:"broken"}]},"H1",clock)]:[];
 for(let turn=0;turn<5000;turn++)expect(await awaitHealthyTreeV1({...base,read:broken})).toBe("healthy");
 expect(reads).toBe(10_000);
 expect(listening()).toBe(0);
 expect(liveSignals()-before).toBeLessThan(100);
 controller.abort();
 expect(await awaitHealthyTreeV1({...base,read:async()=>[]})).toBe("cancelled");
},120_000);

test("N large-file publish jobs on one long-lived daemon signal leave no abort listener on it and keep no job signal alive, though each job's own signal still holds a listener when it ends",async()=>{
 const {controller,listening}=counted(),bytes=1<<20,turns=5000,inode={dev:1n,ino:2n,mode:33188n,nlink:1n,size:BigInt(bytes),mtimeNs:1n,ctimeNs:1n,isFile:()=>true};
 const job=(path:string)=>({entry:{path,bytes,kind:"file",executable:false},current:{operation:"put",hlc:"held"}});
 let waiting:ReturnType<typeof Promise.withResolvers<void>>|undefined;
 const background=(await loadProductFunctionsV1(new URL("../🟦️.ts",import.meta.url),["largePublishV1"],{
  schema,largeBlobBytesV1:bytes,absolute:posix.join,lstat:async()=>inode,sharedV1:()=>true,ancestryOf:async()=>"ok",followAbort,
  prepare:async(_replica:unknown,item:ReturnType<typeof job>,signal:AbortSignal)=>{signal.addEventListener("abort",()=>{},{once:true});return {job:item,touch:true};},
 })).largePublishV1;
 const publisher=background({settings:{worktree:"/fixture",now:()=>0},queue:{has:()=>false}},controller.signal,()=>waiting?.resolve()),before=liveSignals();
 for(let turn=0;turn<turns;turn++){
  const item=job(`large/${turn}.bin`);
  waiting=Promise.withResolvers<void>();
  expect(await publisher.prepare(item)).toBeUndefined();
  await waiting.promise;
  expect((await publisher.prepare(item))?.job).toBe(item);
 }
 expect(listening()).toBe(0);
 expect(liveSignals()-before).toBeLessThan(100);
},120_000);

test("N mDNS advertising runs on one long-lived signal leave at most the running tool's listener on it and keep no ended run's signal alive",async()=>{
 const {controller,listening}=counted(),runs=5000,record={instance:"m1",type:"_semio._tcp",port:1,txt:[] as string[]};
 let started=0,before=0,during=-1,grown=-1;
 await advertiseFleetServiceV1({record,signal:controller.signal,language:"en",report:()=>{},enabled:async()=>true,platform:"linux",wait:async()=>{await Promise.resolve();},
  run:async(_command,_args,signal,onStart)=>{
   signal.addEventListener("abort",()=>{},{once:true});onStart();
   if(++started===1)before=liveSignals();
   if(started===runs){during=listening();grown=liveSignals()-before;controller.abort();}
   return 0;
  }});
 expect(started).toBe(runs);
 expect(during).toBeLessThanOrEqual(1);
 expect(grown).toBeLessThan(100);
 expect(listening()).toBe(0);
},120_000);

test("N preflight health fetches on one long-lived signal leave no abort listener on it and keep no signal per call alive (fetch itself holds a few hundred signals of its pooled requests for a while, a composite per call kept one each), and a slow server still ends at the deadline",async()=>{
 const {controller,listening}=counted(),calls=2000;
 using server=Bun.serve({port:0,fetch:async request=>new URL(request.url).pathname==="/slow"?await new Promise<Response>(()=>{}):new Response("ok",{headers:{date:"Thu, 04 Dec 2026 00:00:00 GMT"}})});
 const url=`http://127.0.0.1:${server.port}`,before=liveSignals();
 for(let call=0;call<calls;call++)expect((await fleetHttpProbeV1(`${url}/healthz`,10_000,controller.signal)).body).toBe("ok");
 expect(listening()).toBe(0);
 expect(liveSignals()-before).toBeLessThan(calls/4);
 const started=Date.now(),slow=await fleetHttpProbeV1(`${url}/slow`,200,controller.signal).then(()=>"answered",(error:unknown)=>(error as Error).name);
 expect([slow,Date.now()-started<5000,listening()]).toEqual(["TimeoutError",true,0]);
},120_000);

test("no replica or worktree loop builds a composite AbortSignal.any per job or per check: only the two composites made once per daemon run remain",async()=>{
 const found:string[]=[];
 for await(const file of new Glob("{🔁️replica,🗺️topology}/**/*.ts").scan(moduleRoot)){
  if(file.includes("🧪️tests"))continue;
  const text=await Bun.file(join(moduleRoot,file)).text();
  for(const match of text.matchAll(/[\w.]*=?AbortSignal\.any\([^;]*?\)/gu))if(!onceAllowed.some(allowed=>match[0].includes(allowed)))found.push(`${file}: ${match[0]}`);
 }
 expect(found).toEqual([]);
});
