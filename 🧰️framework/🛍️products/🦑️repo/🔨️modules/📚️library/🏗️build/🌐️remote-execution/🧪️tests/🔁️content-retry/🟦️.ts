/** 🔁️ Contract: a busy answer (503 with Retry-After) of the shared content store is retried within the offload policy instead of sending the unit to the local compiler; a capacity refusal (507) and the exhausted retries are not. */
import {expect,test} from "bun:test";
import {RemoteExecutionContentErrorV1,httpRemoteExecutionContentV1,outageTolerantRemoteExecutionContentV1,retryRemoteExecutionContentOutageV1} from "../../🗄️content/🟦️.ts";
import {readRemoteExecutionPolicyV1} from "../../🟦️.ts";
import offload from "../../🚀️offload/🧬️schema/🔣️.json" with {type:"json"};

const HASH="b".repeat(64);
const scripted=(answers:readonly Response[])=>{let calls=0;return{calls:()=>calls,fetch:(async()=>answers[Math.min(calls++,answers.length-1)]!.clone())as unknown as typeof fetch};};
const busy=()=>new Response("Busy\n",{status:503,headers:{"retry-after":"1"}});

test("the offload policy retries the content store and caps how long it honours Retry-After",()=>{
 expect(offload.policy.limits.contentRetries).toBeGreaterThanOrEqual(1);
 expect(offload.policy.limits.contentRetryAfterCapMilliseconds).toBeLessThanOrEqual(5000);
});

test("a busy store is retried after the time it names and the write then succeeds",async()=>{
 const script=scripted([busy(),new Response("",{status:200})]);
 const store=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:2,retryAfterCapMilliseconds:200,fetch:script.fetch});
 const started=Date.now();
 await store.write("",{hash:HASH,size:1},new Uint8Array([1]));
 expect(script.calls()).toBe(2);
 expect(Date.now()-started).toBeGreaterThanOrEqual(190);
});

test("retries stop at the configured count and a capacity refusal is never retried",async()=>{
 const always=scripted([busy()]);
 const store=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:2,retryAfterCapMilliseconds:1,fetch:always.fetch});
 const error=await store.has("",HASH).catch(caught=>caught as RemoteExecutionContentErrorV1);
 expect(error).toBeInstanceOf(RemoteExecutionContentErrorV1);
 expect((error as RemoteExecutionContentErrorV1).message).toBe(`Content store answered 503 for cas/${HASH}`);
 expect(always.calls()).toBe(3);
 const full=scripted([new Response("Insufficient storage\n",{status:507,headers:{"retry-after":"5"}})]);
 const refused=await httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:2,fetch:full.fetch}).write("",{hash:HASH,size:1},new Uint8Array([1])).catch(caught=>caught as RemoteExecutionContentErrorV1);
 expect((refused as RemoteExecutionContentErrorV1).code).toBe(8);
 expect(full.calls()).toBe(1);
});

const down=()=>new RemoteExecutionContentErrorV1(14,"Content store unreachable: http://store.invalid: Unable to connect");
const clock=()=>{let at=0;return{now:()=>at,sleep:async(milliseconds:number)=>{at+=milliseconds;},slept:[] as number[]};};

test("the authored outage keeps a finished action's outputs for minutes, not for the 350 ms of the ordinary retries",()=>{
 const outage=readRemoteExecutionPolicyV1().worker.outage;
 expect(outage.seconds).toBeGreaterThanOrEqual(300);
 expect(outage.initialMilliseconds).toBeLessThanOrEqual(outage.maximumMilliseconds);
});

test("an unreachable store is waited out with a doubling pause up to the outage and the work then succeeds; the pauses are capped at the maximum",async()=>{
 const time=clock(),slept:number[]=[],outage={seconds:60,initialMilliseconds:1000,maximumMilliseconds:8000};
 let calls=0;
 const value=await retryRemoteExecutionContentOutageV1(async()=>{if(calls++<6)throw down();return "stored";},outage,undefined,async milliseconds=>{slept.push(milliseconds);await time.sleep(milliseconds);},time.now);
 expect(value).toBe("stored");expect(calls).toBe(7);
 expect(slept).toEqual([1000,2000,4000,8000,8000,8000]);
});

test("the outage is bounded: after its seconds the last failure stands, and a refusal, an abort or an outage of zero seconds are never retried",async()=>{
 const time=clock(),outage={seconds:10,initialMilliseconds:1000,maximumMilliseconds:4000};
 let calls=0;
 const error=await retryRemoteExecutionContentOutageV1(async()=>{calls++;throw down();},outage,undefined,time.sleep,time.now).catch(caught=>caught as RemoteExecutionContentErrorV1);
 expect(error.code).toBe(14);expect(time.now()).toBe(10000);expect(calls).toBeGreaterThan(3);
 let refused=0;
 const full=await retryRemoteExecutionContentOutageV1(async()=>{refused++;throw new RemoteExecutionContentErrorV1(8,"Content store answered 507");},outage,undefined,time.sleep,time.now).catch(caught=>caught as RemoteExecutionContentErrorV1);
 expect(full.code).toBe(8);expect(refused).toBe(1);
 const controller=new AbortController();controller.abort();let aborted=0;
 await retryRemoteExecutionContentOutageV1(async()=>{aborted++;throw down();},outage,controller.signal,time.sleep,time.now).catch(()=>undefined);
 expect(aborted).toBe(1);
 let none=0;
 await retryRemoteExecutionContentOutageV1(async()=>{none++;throw down();},{...outage,seconds:0},undefined,time.sleep,time.now).catch(()=>undefined);
 expect(none).toBe(1);
});

test("the requester's reads and byte writes wait out a restart of the store, a stream is handed through once",async()=>{
 let reads=0,streams=0;
 const store=outageTolerantRemoteExecutionContentV1({
  has:async()=>true,missing:async()=>[],stream:async()=>undefined,readActionResult:async()=>undefined,writeActionResult:async()=>undefined,
  read:async()=>{if(reads++<2)throw down();return new Uint8Array([9]);},
  write:async(_i,_d,source)=>{if(!(source instanceof Uint8Array)){streams++;throw down();}},
 },{seconds:30,initialMilliseconds:1,maximumMilliseconds:2});
 expect([...(await store.read("",{hash:HASH,size:1}))!]).toEqual([9]);expect(reads).toBe(3);
 await store.write("",{hash:HASH,size:1},(async function*(){yield new Uint8Array([1]);})()).catch(()=>undefined);
 expect(streams).toBe(1);
});

import preview from "./refusal-preview.json" with {type:"json"};

test("store refusals cancel the body after the bounded diagnostic prefix",async()=>{
 for(const item of preview.cases){
  const bytes=new TextEncoder().encode(item.unit.repeat(item.repeat)+(item.suffix??""));
  let offset=0,cancelled=false;
  const body=new ReadableStream<Uint8Array>({
   pull(controller){if(offset===bytes.length){controller.close();return;}const end=Math.min(offset+64,bytes.length);controller.enqueue(bytes.subarray(offset,end));offset=end;},
   cancel(){cancelled=true;},
  },{highWaterMark:0});
  const transport=Object.assign(async()=>new Response(body,{status:item.status}),{preconnect:fetch.preconnect});
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:transport});
  const error=await content.write("",{hash:HASH,size:1},new Uint8Array([0])).catch(e=>e as RemoteExecutionContentErrorV1);
  expect(error).toBeInstanceOf(RemoteExecutionContentErrorV1);
  expect((error as RemoteExecutionContentErrorV1).refusal?.reason).toBe(item.unit.repeat(item.reasonUnits));
  expect(offset).toBeLessThanOrEqual(preview.byteLimit);
  expect(cancelled).toBe(true);
 }
});

test("short refusal bodies preserve UTF-8 normalization and action-cache diagnostics",async()=>{
 for(const item of preview.short){
  const bytes=Uint8Array.from(item.hex.match(/../gu)!,pair=>parseInt(pair,16));
  const body=new ReadableStream<Uint8Array>({start(controller){for(const byte of bytes)controller.enqueue(Uint8Array.of(byte));controller.close();}});
  const transport=Object.assign(async()=>new Response(body,{status:400}),{preconnect:fetch.preconnect});
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",fetch:transport});
  const error=await content.writeActionResult("",HASH,new Uint8Array()).catch(e=>e as RemoteExecutionContentErrorV1);
  expect((error as RemoteExecutionContentErrorV1).refusal?.reason).toBe(item.text);
  expect((error as RemoteExecutionContentErrorV1).missingOutput??"").toBe(item.missing);
 }
});

test("cancelling a pending diagnostic read releases the producer",async()=>{
 const controller=new AbortController();
 let cancelled=false;
 let reading!:()=>void;
 const started=new Promise<void>(resolve=>{reading=resolve;});
 const body=new ReadableStream<Uint8Array>({pull(){reading();},cancel(){cancelled=true;}},{highWaterMark:0});
 const transport=Object.assign(async()=>new Response(body,{status:507}),{preconnect:fetch.preconnect});
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",fetch:transport});
 const result=content.writeActionResult("",HASH,new Uint8Array(),controller.signal).catch(e=>e);
 await started;
 const reason=new Error("stop");
 controller.abort(reason);
 expect(await result).toBe(reason);
 expect(cancelled).toBe(true);
 expect(body.locked).toBe(false);
});

test("refused downloads release the body across repeated worker requests",async()=>{
 for(const method of ["read","stream","readActionResult"] as const){
  let cancelled=0;
  const transport=Object.assign(async()=>new Response(new ReadableStream({
   cancel(){cancelled++;},
  }),{status:403}),{preconnect:fetch.preconnect});
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",fetch:transport});
  const worker=new AbortController();
  for(let i=0;i<64;i++){
   const error=await (method==="readActionResult"?content[method]("",HASH,worker.signal):content[method]("",{hash:HASH,size:1},worker.signal)).catch(e=>e);
   expect(error).toMatchObject({status:403});
  }
  expect(cancelled).toBe(64);
 }
});

test("completed requests release deadline links even when the worker keeps running",async()=>{
 const worker=new AbortController();
 const transport=Object.assign(async(_input:RequestInfo|URL,init?:RequestInit)=>{
  expect(init?.signal?.aborted).toBe(false);
  signals.push(init!.signal!);
  return new Response(null);
 },{preconnect:fetch.preconnect});
 const signals:AbortSignal[]=[];
 const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",fetch:transport});
 for(let i=0;i<256;i++)expect(await content.has("",HASH,worker.signal)).toBe(true);
 worker.abort();
 expect(signals.filter(signal=>signal.aborted)).toHaveLength(0);
});

test("stream custody ends on discard before the first read, or on owner cancellation during a read",async()=>{
 for(const discard of [true,false]){
  let cancelled=0;
  const body=new ReadableStream<Uint8Array>({cancel(){cancelled++;}},{highWaterMark:0});
  const transport=Object.assign(async()=>new Response(body),{preconnect:fetch.preconnect});
  const worker=new AbortController();
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",fetch:transport});
  const stream=(await content.stream("",{hash:HASH,size:1},worker.signal))!;
  if(discard)await stream.return(undefined);
  else{
   const next=stream.next();
   const reason=new Error("worker stopping");
   worker.abort(reason);
   await expect(next).rejects.toBe(reason);
  }
  expect(cancelled).toBe(1);
  expect(body.locked).toBe(false);
 }
});

import interruption from "./stream-interruption.json" with {type:"json"};

test("interrupted response streams expose retryable content errors",async()=>{
 for(const row of interruption.cases){
  const body=new ReadableStream<Uint8Array>({start(controller){controller.error(new Error(row.message));}});
  const transport=Object.assign(async()=>new Response(body,{status:200}),{preconnect:fetch.preconnect});
  const content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:transport});
  const stream=await content.stream("",{hash:HASH,size:1});expect(stream,row.name).toBeDefined();
  const error=await stream!.next().catch(caught=>caught);expect(error,row.name).toBeInstanceOf(RemoteExecutionContentErrorV1);expect(error.code,row.name).toBe(row.code);expect(error.message,row.name).toContain(row.message);
 }
});

test("caller cancellation of an active content stream preserves its reason",async()=>{
 const caller=new AbortController(),reason=new Error("caller stopped");let started!:()=>void;const reading=new Promise<void>(resolve=>{started=resolve;}),body=new ReadableStream<Uint8Array>({pull(){started();}}),transport=Object.assign(async()=>new Response(body,{status:200}),{preconnect:fetch.preconnect}),content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,fetch:transport}),stream=await content.stream("",{hash:HASH,size:1},caller.signal);
 const pending=stream!.next().catch(error=>error);await reading;caller.abort(reason);expect(await pending).toBe(reason);expect(body.locked).toBe(false);
});

test("a content stream deadline is retryable",async()=>{
 const body=new ReadableStream<Uint8Array>({pull(){}}),transport=Object.assign(async()=>new Response(body,{status:200}),{preconnect:fetch.preconnect}),content=httpRemoteExecutionContentV1({endpoint:"http://store.invalid",retries:0,timeoutSeconds:0.02,fetch:transport}),stream=await content.stream("",{hash:HASH,size:1});
 const error=await stream!.next().catch(caught=>caught);expect(error).toBeInstanceOf(RemoteExecutionContentErrorV1);expect(error.code).toBe(14);expect(body.locked).toBe(false);
});
