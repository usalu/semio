import assert from "node:assert/strict";
import {mkdtemp} from "node:fs/promises";
import {join,resolve} from "node:path";
import {gzipSync} from "node:zlib";
import {cleanFirefoxHome} from "./clean-firefox-home";
import {KernelOriginalBootstrapStock,originalBootstrapStockFromWire} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import {pluginComponentBridgeSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts";
import {hostShimSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts";
import {nativeSitePublicationV1} from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🏷️publication/🟦️.ts";
import {APP_CHANNEL_VERSION} from "@semio-tech/framework-os";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};

const core=Buffer.from("0061736d010000000105016000017f030201000707010374696300000a06010400412a0b","hex");
assert.equal((new WebAssembly.Instance(new WebAssembly.Module(core)).exports.tic as ()=>number)(),42);
const guest=`export const wasiImports = Object.freeze({});
export async function instantiate(loadCore) {
 const core = new WebAssembly.Instance(await loadCore("guest.core.wasm"));
 let staged;
 const receipt = () => ({ input: staged.input, spent:{ copiedItems:0n, copiedBytes:0n, retainedCapacityBytes:0n, releasedBytes:0n }, workUnitsSpent:0n });
 const reactor = {
   channelVersion: async () => { if(core.exports.tic()!==42) throw Error("wrong wasm export"); return ${APP_CHANNEL_VERSION}; },
   stageActorContextBudget: budget => { staged=budget; },
   closeActorContext: async () => ({...receipt(), complete:true, blocked:false}),
 };
 return {reactor, jobs:{}, checkpoint:{}, describe:{}, codec:{}};
}`;
const workerSource=shardWorkerSource();
const routes=new Map<string,Readonly<{data:string|Uint8Array;type:string}>>([
 ["/",{data:"<!doctype html><title>Jack worker opening</title>",type:"text/html"}],
 ["/shard.js",{data:workerSource,type:"text/javascript"}],
 ["/bridge.mjs",{data:pluginComponentBridgeSource("guest"),type:"text/javascript"}],
 ["/🟨️.js",{data:hostShimSource(),type:"text/javascript"}],
 ["/guest.js",{data:guest,type:"text/javascript"}],
 ["/guest.core.wasm",{data:core,type:"application/wasm"}],
 ["/foreign.mjs",{data:`export async function createActorApi(_actor,_generation,acquire) {
   const {source}=acquire();
   return {originalSource:{operation:source.operation,generation:source.generation}};
 }`,type:"text/javascript"}],
 ["/terminal.mjs",{data:`export async function createActorApi(_actor,_generation,acquire) {
   const {source}=acquire(),failure=Error("fixture terminal turn");
   let closes=0;
   return {
     originalSource:source,
     isTerminalPollError:error=>error===failure,
     poll:async()=>{throw failure},
     closeOriginal:async()=>{
       const sourceClosed=++closes===2;
       if(sourceClosed)source.close();
       return {operation:source.operation,generation:source.generation,sourceClosed};
     },
   };
 }`,type:"text/javascript"}],
]);
const requests:string[]=[];
const server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
 const route=decodeURIComponent(new URL(request.url).pathname);
 const local=route==="/native/shard/shard.js"?"/shard.js":route.startsWith("/native/")?route.slice("/native".length):route;
 const resource=routes.get(local);
 requests.push(route);
 return resource?new Response(resource.data,{headers:{"content-type":resource.type}}):new Response(null,{status:404});
}});

const engine=process.argv[2]??"chromium";
assert(engine==="chromium"||engine==="firefox"||engine==="webkit");
process.env.PLAYWRIGHT_BROWSERS_PATH??=resolve(".🧬semio","🦑️repo","⚡️cache","tools","ms-playwright");
const {chromium,firefox,webkit}=await import("playwright");
const browserType={chromium,firefox,webkit}[engine];
const home=engine==="firefox"&&process.platform==="darwin"?await mkdtemp(join(import.meta.dirname,"🗑️generated","firefox-home-")):undefined;
try{
 const browser=await browserType.launch(home?{env:{...process.env,CFFIXED_USER_HOME:home}}:undefined);
 try{
  const page=await browser.newPage();
  await page.goto(server.url.href,{waitUntil:"domcontentloaded"});
  const jspi=await page.evaluate(()=>typeof WebAssembly.Suspending==="function"&&typeof WebAssembly.promising==="function");
  assert(jspi,`${engine} browser does not implement the required Worker JSPI API`);
  const stage=process.env.JACK_OPENING_BROWSER_STAGE??"q8";
  const nativeRoute=process.env.JACK_OPENING_NATIVE_ROUTE==="1";
  assert(!nativeRoute||stage==="q11");
  const workerRoute=nativeRoute?"/native/shard/shard.js?"+new URLSearchParams({[nativeSitePublicationV1.revisionMark]:"0123456789abcdef"}):"/shard.js";
  const prefix=nativeRoute?"/native":"",coreRoute=prefix+"/guest.core.wasm";
  const cases=process.env.JACK_OPENING_TRAP_PROBE==="1"?["terminal-close"]:["paid-close","deadline-overflow"];
  if(process.env.JACK_OPENING_TRAP_PROBE!=="1"&&stage!=="q8")cases.push("foreign-source");
  if(process.env.JACK_OPENING_TRAP_PROBE!=="1"&&(stage==="q10"||stage==="q11"))cases.push("terminal-close");
  for(const name of cases){
   const overflow=name==="deadline-overflow",foreign=name==="foreign-source",terminal=name==="terminal-close";
   const data=structuredClone(fixture);
   if(overflow)data.stock.maximumElapsedUs=data.operation.maximumElapsedUs="18446744073709551615";
   const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(data));
   const original=stock.admit(),coreRequests=requests.filter(path=>path===coreRoute).length;
   const events=await page.evaluate(({original,overflow,foreign,terminal,stage,workerRoute,prefix})=>new Promise<any[]>((resolve,reject)=>{
    const worker=new Worker(workerRoute,{type:"module"}),events:any[]=[];
    const timer=setTimeout(()=>finish(new Error(JSON.stringify(events.filter(row=>row.kind!=="heartbeat"),(_key,value)=>typeof value==="bigint"?String(value):value))),terminal?3000:10000);
    const finish=(error?:Error)=>{clearTimeout(timer);worker.terminate();if(error)reject(error);else resolve(events)};
    const dispose=(closeAttempt?:number)=>worker.postMessage({kind:"dispose",actorId:"jack",activationGeneration:1n,closeAttempt});
    let trapped=false;
    worker.addEventListener("message",({data})=>{
     events.push(data);
     if(data.kind==="trap"){
      if(!terminal||data.actorId!=="jack")finish(new Error(data.message));
      else if(!trapped){trapped=true;dispose(1)}
     }
     if(data.kind==="result"&&data.requestId==="opening"&&data.ok===true){
      if(overflow||foreign)finish(new Error("Invalid source escaped"));
      else if(terminal)worker.postMessage({kind:"turn",requestId:"terminal",actorId:"jack",activationGeneration:1n,events:[],budget:{wallMs:50}});
      else dispose(stage==="q10"||stage==="q11"?1:undefined);
     }
     if(data.kind==="result"&&data.requestId==="opening"&&data.ok===false){
      if(foreign)dispose(1);
      else if(!overflow)finish(new Error(String(data.error)));
     }
     if(data.kind===(overflow?"original-activation-unadopted":"original-source-close")){
      if(terminal&&data.closeAttempt===1&&data.sourceClosed===false)dispose(2);
      else finish();
     }
    });
    worker.addEventListener("error",event=>finish(new Error(event.message)));
    const bridge=prefix+(foreign?"/foreign.mjs":terminal?"/terminal.mjs":"/bridge.mjs");
    worker.postMessage({kind:"activate",requestId:"opening",actorId:"jack",activationGeneration:1n,originalAdmission:original,moduleUrl:new URL(bridge,location.href).href});
   }),{original,overflow,foreign,terminal,stage,workerRoute,prefix});
   const result=events.find(row=>row.kind==="result"&&row.requestId==="opening");
   assert.equal(result?.ok,!overflow&&!foreign);
   const closure=events.filter(row=>row.kind===(overflow?"original-activation-unadopted":"original-source-close"));
   const receipts=events.filter(row=>row.kind==="original-turn-receipt");
   assert.equal(closure.length,terminal?2:1);
   for(const event of closure){
    assert.equal(event.operation,original.operation);
    assert.equal(event.generation,original.generation);
   }
   assert.equal(receipts.length,overflow||foreign||terminal?0:2);
   const coreCompiled=requests.filter(path=>path===coreRoute).length>coreRequests;
   assert.equal(coreCompiled,!foreign&&!terminal);
   if(foreign){
    assert.match(String(result.error),/foreign-source/u);
    assert.equal(closure[0].sourceClosed,false);
    assert.equal(closure[0].closeAttempt,1);
   }else if(overflow)assert.match(String(result.error),/deadline-overflow/u);
   else if(terminal){
    assert.equal(events.find(row=>row.kind==="result"&&row.requestId==="terminal")?.ok,false);
    assert.deepEqual(closure.map(row=>[row.closeAttempt,row.sourceClosed]),[[1,false],[2,true]]);
   }
   else{
    assert.equal(closure[0].sourceClosed,true);
    if(stage==="q10"||stage==="q11")assert.equal(closure[0].closeAttempt,1);
   }
   for(const event of receipts)stock.receive(original,event.receipt);
   if(!foreign)stock.returnClosed(original,true);
   assert.equal(stock.liveSources,foreign?1:0);
   console.log(JSON.stringify({engine,case:name,coreCompiled,receipts:receipts.length,liveSources:stock.liveSources}));
  }
  console.log(JSON.stringify({engine,stage,nativeRoute,workerBytes:Buffer.byteLength(workerSource),gzipBytes:gzipSync(workerSource).byteLength}));
 }finally{await browser.close()}
}finally{
 server.stop(true);
 if(home)await cleanFirefoxHome(home);
}
