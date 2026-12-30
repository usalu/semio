/** ⏰️ Contract: the fleet client keeps nothing per request on the long-lived signal of the upload worker. A thousand HEAD, PUT and renew calls on one signal leave no abort listener and no retained objects (each call has one deadline timer and one listener, both gone when it returns, instead of an `AbortSignal.any` composite the runtime keeps); a request that never answers still ends by its deadline, and an abort of the worker's signal ends a pending request at once.
 * @see ../../🟦️.ts
 * @see ../../../../../../../../../../🔨️modules/⏳️async/🔔️event-wait/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {heapStats} from "bun:jsc";
import {createFleetClientV1,readFleetSettingsV1} from "../../🟦️.ts";

const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||realpathSync(tmpdir()),"fleet-deadline-")));
afterAll(()=>{rmSync(root,{recursive:true,force:true});});

/** 👂️ An abort controller whose signal counts the abort listeners registered on it now. */
const countedController=():{controller:AbortController;listening:()=>number}=>{
 const controller=new AbortController(),signal=controller.signal,live=new Set<unknown>(),add=signal.addEventListener.bind(signal),remove=signal.removeEventListener.bind(signal);
 signal.addEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:AddEventListenerOptions|boolean)=>{if(type==="abort")live.add(listener);add(type,listener,options);}) as typeof signal.addEventListener;
 signal.removeEventListener=((type:string,listener:EventListenerOrEventListenerObject,options?:EventListenerOptions|boolean)=>{if(type==="abort")live.delete(listener);remove(type,listener,options);}) as typeof signal.removeEventListener;
 return {controller,listening:()=>live.size};
};
const settingsOf=(timeoutSeconds?:string)=>readFleetSettingsV1(root,{SEMIO_REMOTE_CACHE_ENDPOINT:"http://fleet.invalid",SEMIO_REMOTE_CACHE_ACCESS:"read-write",SEMIO_REMOTE_CACHE_RETRIES:"0",...timeoutSeconds===undefined?{}:{SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS:timeoutSeconds}})!;

test("a thousand HEAD, PUT and renew calls on one long-lived signal leave no listener, and thirty thousand more retain no abort signal and no objects",async()=>{
 const client=createFleetClientV1(settingsOf(),{fetch:(async(_url:RequestInfo|URL,init?:RequestInit)=>{await new Response(init?.body).arrayBuffer();return new Response(init?.method==="HEAD"?null:"ok",{status:200});}) as typeof fetch});
 const {listening,controller}=countedController(),signal=controller.signal,bytes=new Uint8Array(64);
 const turn=async()=>{expect(await client.hasBlob("a".repeat(64),signal)).toBe(true);expect(await client.storeBlob("b".repeat(64),bytes,signal)).toBe("stored");expect(await client.renew("c".repeat(64),"o",1000,signal)).toBe("granted");};
 for(let round=0;round<1000;round++)await turn();
 expect(listening()).toBe(0);
 Bun.gc(true);const before=heapStats();
 for(let round=0;round<10000;round++)await turn();
 Bun.gc(true);const after=heapStats();
 expect(listening()).toBe(0);
 expect((after.objectTypeCounts.AbortSignal??0)-(before.objectTypeCounts.AbortSignal??0),"abort signals still alive after 30 000 calls").toBeLessThan(50);
 expect(after.objectCount-before.objectCount,"objects retained by 30 000 calls").toBeLessThan(500);
},120000);

test("a request that never answers ends by its deadline, an abort of the worker's signal ends one at once; neither leaves a listener",async()=>{
 const hung=createFleetClientV1(settingsOf("1"),{fetch:((_url:RequestInfo|URL,init?:RequestInit)=>new Promise<Response>((_done,fail)=>{init!.signal!.addEventListener("abort",()=>fail(init!.signal!.reason),{once:true});})) as typeof fetch});
 const {listening,controller}=countedController();
 let started=Date.now();
 expect(await hung.hasBlob("d".repeat(64),controller.signal)).toBeUndefined();
 expect(Date.now()-started,"ended by the one-second deadline").toBeGreaterThanOrEqual(900);
 expect(listening()).toBe(0);
 started=Date.now();const pending=hung.storeBlob("e".repeat(64),new Uint8Array(8),controller.signal);
 setTimeout(()=>controller.abort(new Error("cancelled")),20);
 expect(await pending).toBe("down");
 expect(Date.now()-started,"ended by the abort, not the deadline").toBeLessThan(900);
 expect(listening()).toBe(0);
},30000);

test("result lookup and existence checks inherit turn cancellation",async()=>{
 const rows=(await import("./🔣️cancel.json",{with:{type:"json"}})).default;
 for(const row of rows){let observed=false;const client=createFleetClientV1(settingsOf(),{fetch:((_url:RequestInfo|URL,init?:RequestInit)=>new Promise<Response>((done,fail)=>{let answered=false;const timer=setTimeout(()=>{answered=true;done(new Response(null,{status:404}));},100);init!.signal!.addEventListener("abort",()=>{observed=!answered;clearTimeout(timer);fail(init!.signal!.reason);},{once:true});})) as typeof fetch});
  const stop=new AbortController(),pending=row.operation==="getResult"?client.getResult("a".repeat(64),stop.signal):row.operation==="hasResult"?client.hasResult("a".repeat(64),stop.signal):client.release("a".repeat(64),"test",stop.signal);stop.abort();const result=await pending;expect(observed,row.operation).toBe(row.aborted);expect(result===undefined?"undefined":result,row.operation).toBe(row.result);
 }
});

test("a response after cancellation does not mark the fleet reachable",async()=>{
 const vector=(await import("./🔣️late.json",{with:{type:"json"}})).default,stop=new AbortController(),settings=settingsOf(),client=createFleetClientV1(settings,{fetch:(async()=>{stop.abort();return new Response(null,{status:vector.status});}) as typeof fetch});
 expect(await client.hasResult("a".repeat(64),stop.signal)).toBeUndefined();expect(existsSync(join(settings.stateDirectory,vector.marker))).toBe(false);
});

test("fleet HTTP bounds stalled and late bodies even when transport ignores abort", async()=>{
 const rows=(await import("./🔣️http-bound.json",{with:{type:"json"}})).default;
 const hash=createHash("sha256").update("ok").digest("hex");
 for(const [index,row] of rows.entries()){
  let cancelled=0,answered=false,receivedAbort=false,turns=0,timer:ReturnType<typeof setTimeout>|undefined;
  const settings={...settingsOf("1"),stateDirectory:join(root,String(index))}, {controller,listening}=countedController();
  const client=createFleetClientV1(settings,{fetch:(async(url:RequestInfo|URL,init?:RequestInit)=>{
   if(String(url).endsWith("/healthz"))return new Response(null,{status:200});
   turns++;
   init!.signal!.addEventListener("abort",()=>{receivedAbort=true;},{once:true});
   const body=new ReadableStream<Uint8Array>({
    start(stream){if(row.transport==="complete"){stream.enqueue(new TextEncoder().encode("ok"));stream.close();}},
    cancel(){cancelled++;return Promise.reject(Error("late cancellation diagnostic"));},
   });
   if(row.transport==="late"||row.transport==="late-fault")await new Promise<void>(done=>setTimeout(done,150));
   answered=true;
   if(row.transport==="late-fault")throw Error("late transport diagnostic");
   return new Response(body,{status:200});
  }) as typeof fetch});
  if(row.stop==="parent")timer=setTimeout(()=>controller.abort(Error("parent cancelled")),20);
  try{
   const pending=client.getBlob(hash,2,controller.signal);
   const answer=await Promise.race([pending,new Promise<"watchdog">(done=>{const guard=setTimeout(()=>done("watchdog"),1600);void pending.then(()=>clearTimeout(guard),()=>clearTimeout(guard));})]);
   expect(answer,row.transport).not.toBe("watchdog");
   expect(answer instanceof Uint8Array?new TextDecoder().decode(answer):null,row.transport).toBe(row.result);
   expect(listening(),row.transport).toBe(0);
   if(row.transport.startsWith("late")){expect(answered,row.transport).toBe(false);await new Promise(done=>setTimeout(done,170));}
   expect(cancelled,row.transport).toBe(row.cancelledBodies);
   expect(receivedAbort,row.transport).toBe(true);
   expect(turns,row.transport).toBe(1);
  }finally{if(timer!==undefined)clearTimeout(timer);}
 }
},10000);
