import cacheCase from "./core-cache-worker.json" with {type:"json"};
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createServer} from "node:http";
import {createRequire} from "node:module";
import {mkdtemp,readFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import cases from "./core-fetch-caller.json" with {type:"json"};
import {cleanFirefoxHome} from "./clean-firefox-home.ts";
import {fetchPublishedCoreResponseV1} from "./🗑️generated/core-fetch-post-r/fetch.ts";

const helper=await readFile(join(import.meta.dirname,"🗑️generated","core-fetch-post-r","fetch.ts"));
assert.equal(createHash("sha256").update(helper).digest("hex"),"203fb51fdcaaae4193de18d37966eae20179ecaeadad9007995b95cf4427eb8b");
const cacheBase="🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧊️core-modules/🟦️.ts";
const useBaseline=process.env.JACK_CORE_CACHE_BASELINE==="1";
const immediateReacquire=process.env.JACK_CORE_IMMEDIATE_REACQUIRE==="1";
const waitCompileSettlement=process.env.JACK_CORE_WAIT_COMPILE_SETTLEMENT==="1";
const browserFilter=process.env.JACK_CORE_WORKER_BROWSER;
assert(browserFilter===undefined||["chromium","firefox","webkit"].includes(browserFilter));
const useRetirement=process.env.JACK_CORE_CACHE_RETIRED==="1";
assert(!(useBaseline&&useRetirement));
const cachePath=useBaseline?resolve(cacheBase):join(import.meta.dirname,"🗑️generated",useRetirement?"core-cache-retire":"core-short","cache.ts");
const exactCacheHash=useBaseline?"f99cd5abf6f116dfc1484f148c8c18006bc4441b591ebbdffca1e5517ffdc3a0":useRetirement?"d45e62ef2fc8f3d00afb7d94b99d594e0fbea48fc61cfe29abbce658bc931bdb":"cfdac05d1b9ca4d013acfe77fda62436b1ea0dfd51e5b51a0a74440418152be0";
assert.equal(createHash("sha256").update(await readFile(cachePath)).digest("hex"),exactCacheHash);
const {ShardCoreModules}=await import(cachePath) as {ShardCoreModules:Function};
process.env.PLAYWRIGHT_BROWSERS_PATH??=resolve(".🧬semio","🦑️repo","⚡️cache","tools","ms-playwright");
const require=createRequire(resolve("package.json"));
const {chromium,firefox,webkit}=require("playwright") as typeof import("playwright");
const workerSource=`
const fetchCore = (${fetchPublishedCoreResponseV1.toString()});
const CoreModules = (${ShardCoreModules.toString()});
const cacheCase = ${JSON.stringify(cacheCase)};
let resume;
const require=(condition,message)=>{if(!condition)throw Error(message);};
async function releaseCache(path){
 const firstHeaders=Promise.withResolvers();
 const firstCompileDone=Promise.withResolvers();
 const remaining=Promise.withResolvers();
 resume=()=>remaining.resolve();
 let starts=0,firstSignal;
 const cache=new CoreModules(async(url,grant,signal)=>{
  require(grant===cacheCase.grant,"Compile used a different memory grant");
  const ordinal=++starts;
  const response=await fetchCore(url,signal);
  const work=WebAssembly.compileStreaming(response);
  if(ordinal===1){firstSignal=signal;firstHeaders.resolve();void work.then(firstCompileDone.resolve,firstCompileDone.resolve);}
  return work;
 });
 const url=location.origin+path,grant=cacheCase.grant;
 const first=cache.acquire(cacheCase.firstHolder,url,undefined,grant),second=cache.acquire(cacheCase.secondHolder,url,undefined,grant);
 const settled=Promise.allSettled([first,second]);
 require(first===second,"Holders did not share the in-flight compilation");
 require(cache.holders(url,grant)===cacheCase.initialHolders,"Incorrect initial holder count");
 await firstHeaders.promise;
 require(cache.release(cacheCase.firstHolder).length===0,"First holder released its sibling's transfer");
 require(cache.holders(url,grant)===cacheCase.afterFirstRelease,"Incorrect remaining holder count");
 require(firstSignal?.aborted!==true,"First holder aborted the shared transfer");
 self.postMessage({outcome:"sibling-held"});
 await remaining.promise;
 require(cache.release(cacheCase.secondHolder)[0]===url,"Last holder did not retire the expected URL");
 require(firstSignal?.aborted===true,"Last holder did not abort acquisition");
 const cancelled=(await settled).filter(row=>row.status==="rejected"&&row.reason?.name==="AbortError").length;
 require(cancelled===cacheCase.cancelled,"Shared callers did not receive cancellation");
 if(!${JSON.stringify(immediateReacquire)}){
 const retired=Promise.withResolvers();
 resume=()=>retired.resolve();
 self.postMessage({outcome:"first-aborted"});
 await retired.promise;
 }
 if(${JSON.stringify(waitCompileSettlement)})await firstCompileDone.promise;
 const fresh=await cache.acquire(cacheCase.replacement,url,undefined,grant);
 require(fresh instanceof WebAssembly.Module,"Reacquisition did not compile a valid module");
 require(cache.seeds(grant)[0]?.[1]===fresh,"Reacquired module was not retained for that grant");
 require(cache.release(cacheCase.replacement)[0]===url&&cache.seeds(grant).length===0,"Replacement holder leaked a module");
 self.postMessage({outcome:"cache-passed",starts,compilations:cache.compilations,cancelled});
}
self.onmessage = async ({data:{path,caller,mode}}) => {
 if(mode==="continue"){resume?.();return;}
 if(mode==="cache"){try{await releaseCache(path);}catch(error){self.postMessage({outcome:"error",message:String(error)});}return;}
 const controller=new AbortController();
 try {
  if(caller==="before")controller.abort(new Error("Owner revoked"));
  const response=await fetchCore(location.origin+path,controller.signal);
  if(caller==="body"){
   const reader=response.body.getReader(),first=await reader.read();
   if(new TextDecoder().decode(first.value)!=="first chunk")throw Error("Wrong first chunk");
   controller.abort();
   await reader.read();
  }
  self.postMessage({outcome:"body",text:await response.text()});
 }catch(error){
  if(controller.signal.aborted&&(error.name==="AbortError"||error.message==="Owner revoked"))self.postMessage({outcome:"abort"});
  else if(error.message.startsWith("Component core fetch failed (503): "))self.postMessage({outcome:"status"});
  else self.postMessage({outcome:"error",message:String(error)});
 }
};`;
const requests=new Map<string,number>(),disconnections=new Map<string,PromiseWithResolvers<void>>();
const traces=new Map<string,string[]>();
const server=createServer((request,response)=>{
 if(request.url==="/"){response.writeHead(200,{"content-type":"text/html"});response.end("<!doctype html><title>Core transport test</title>");return;}
 if(request.url==="/worker.js"){response.writeHead(200,{"content-type":"text/javascript"});response.end(workerSource);return;}
 const path=request.url??"";
 if(/^\/core-cache\/(?:chromium|firefox|webkit)$/u.test(path)){
  const next=(requests.get(path)??0)+1;
  requests.set(path,next);
  const trace=traces.get(path)??[];traces.set(path,trace);
  trace.push("request "+next+" on "+request.socket.remotePort+" "+request.method);
  response.once("close",()=>trace.push("close "+next+" on "+request.socket.remotePort+" ended "+response.writableEnded));
  response.writeHead(200,{"content-type":"application/wasm"});
  const bytes=Uint8Array.from(cacheCase.wasmHeader);
  if(next===1){response.once("close",()=>disconnections.get(path)?.resolve());response.write(bytes);}
  else response.end(bytes);
  return;
 }
 const key=/^\/core\/(?:chromium|firefox|webkit)\/(\d+)$/u.exec(path);
 const row=key&&cases[Number(key[1])];
 if(!row){response.writeHead(404);response.end();return;}
 requests.set(path,(requests.get(path)??0)+1);
 if(row.expectedDisconnect)response.once("close",()=>disconnections.get(path)?.resolve());
 response.writeHead(row.status,{"content-type":"application/octet-stream"});
 if(row.expectedDisconnect)response.write("first chunk");else response.end("core");
});
await new Promise<void>((ready,fail)=>{server.once("error",fail);server.listen(0,"127.0.0.1",ready);});
const address=server.address();assert(address&&typeof address!=="string");
const published:Record<string,string[]>={};
async function disconnect(path:string){
 let timer:ReturnType<typeof setTimeout>|undefined;
 try{await Promise.race([disconnections.get(path)!.promise,new Promise<never>((_,reject)=>{timer=setTimeout(()=>reject(new Error("Live transfer stayed open: "+path)),3500);})]);}
 finally{clearTimeout(timer);}
}
try{
 for(const [name,engine] of [["chromium",chromium],["firefox",firefox],["webkit",webkit]] as const){
  if(browserFilter!==undefined&&browserFilter!==name)continue;
  const home=name==="firefox"&&process.platform==="darwin"?await mkdtemp(join(import.meta.dirname,"🗑️generated","firefox-home-")):undefined;
  let browser;
  try{
   browser=await engine.launch({headless:true,timeout:15000,...home?{env:{...process.env,CFFIXED_USER_HOME:home}}:{}});
   const page=await browser.newPage();
   await page.goto(`http://127.0.0.1:${address.port}/`,{timeout:8000});
   for(const [index,row] of cases.entries()){
    const path=`/core/${name}/${index}`;
    if(row.expectedDisconnect)disconnections.set(path,Promise.withResolvers());
    const result=await page.evaluate(({path,caller})=>new Promise<{outcome:string;text?:string;message?:string}>((done,fail)=>{
     const worker=new Worker("/worker.js");
     const scope=globalThis as typeof globalThis & {probeWorker?:Worker};
     scope.probeWorker=worker;
     const timer=setTimeout(()=>{worker.terminate();fail(Error("Worker transport test did not settle"));},7000);
     worker.onmessage=({data})=>{clearTimeout(timer);done(data);};
     worker.onerror=event=>{clearTimeout(timer);worker.terminate();fail(Error(event.message));};
     worker.postMessage({path,caller});
    }),{path,caller:row.caller});
    assert.equal(result.outcome,row.outcome,`${name} ${row.name}: ${result.message??""}`);
    if(row.outcome==="body")assert.equal(result.text,"core");
    if(row.expectedDisconnect)await disconnect(path);
    assert.equal(requests.get(path)??0,row.expectedRequests,`${name} ${row.name}`);
    await page.evaluate(()=>{(globalThis as typeof globalThis & {probeWorker?:Worker}).probeWorker?.terminate();});
    (published[name]??=[]).push(row.name);
   }
   const path="/core-cache/"+name;disconnections.set(path,Promise.withResolvers());
   await page.exposeFunction("confirmCoreDisconnect",async(observed:string)=>{assert.equal(observed,path);await disconnect(path);});
   const result=await page.evaluate(path=>new Promise<{outcome:string;starts?:number;compilations?:number;cancelled?:number;message?:string}>((done,fail)=>{
    const worker=new Worker("/worker.js");
    const scope=globalThis as typeof globalThis & {probeWorker?:Worker};
    scope.probeWorker=worker;
    const timer=setTimeout(()=>{worker.terminate();fail(Error("Core holder test did not settle"));},7000);
    worker.onmessage=({data})=>{
     if(data.outcome==="sibling-held"){worker.postMessage({mode:"continue"});return;}
     if(data.outcome==="first-aborted"){
      const marker=globalThis as typeof globalThis & {confirmCoreDisconnect:(path:string)=>Promise<void>};
      void marker.confirmCoreDisconnect(path).then(()=>worker.postMessage({mode:"continue"}),fail);return;
     }
     clearTimeout(timer);done(data);
    };
    worker.onerror=event=>{clearTimeout(timer);worker.terminate();fail(Error(event.message));};
    worker.postMessage({mode:"cache",path});
   }),path);
   assert.equal(result.outcome,"cache-passed",result.message);
   assert.equal(result.starts,cacheCase.requests);
   assert.equal(result.compilations,cacheCase.compilations);
   assert.equal(result.cancelled,cacheCase.cancelled);
   await disconnect(path);
   assert.equal(requests.get(path),cacheCase.requests,JSON.stringify({name,trace:traces.get(path)}));
   await page.evaluate(()=>{(globalThis as typeof globalThis & {probeWorker?:Worker}).probeWorker?.terminate();});
   (published[name]??=[]).push("last holder cancels one shared compile and reacquires once");
   console.log(JSON.stringify({browser:name,passed:published[name]?.length??0}));
  }finally{
   await browser?.close();
   if(home)await cleanFirefoxHome(home);
  }
 }
}finally{
 server.closeAllConnections();
 await new Promise<void>(done=>server.close(()=>done()));
}
console.log(JSON.stringify({passed:published}));
