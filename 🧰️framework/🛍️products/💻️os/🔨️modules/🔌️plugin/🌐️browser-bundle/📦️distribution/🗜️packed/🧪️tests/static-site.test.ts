import {test,expect} from "bun:test";
import Ajv from "ajv";
import {createStaticSiteCoreLoaderV1} from "../🔁️deferred/static-site.ts";
import {loadDeferredPackedCoreV1} from "../🔁️deferred/🟦️.ts";
import fixture from "./static-site-vectors.json" with {type:"json"};
import schema from "./static-site-vectors.schema.json" with {type:"json"};

test("static route retries its exact bytes while a separate operation cancels",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const bytes=Uint8Array.from(fixture.wasm);expect(WebAssembly.validate(bytes)).toBe(true);
 const reference=await WebAssembly.instantiate(bytes);expect((reference.instance.exports.answer as ()=>number)()).toBe(fixture.answer);
 const opened:string[]=[],cancelled:string[]=[],signals=new Map<string,AbortSignal>(),routes={open(url:URL,options:{recovery:string;signal:AbortSignal}){
  expect(options.recovery).toBe("deferred");const key=url.href;opened.push(key);signals.set(key,options.signal);const attempt=opened.filter(item=>item===key).length;
  const failure=Object.assign(new Error("fixture network"),{code:"network"});
  const body=attempt===1?new ReadableStream<Uint8Array>({start(controller){controller.error(failure);}}):new ReadableStream<Uint8Array>({start(controller){controller.enqueue(bytes.slice());controller.close();}});
  return {response:new Response(body,{headers:{"content-type":"application/wasm"}}),failure:()=>attempt===1?failure:undefined,cancel:()=>cancelled.push(key)};
 }};
 const loader=createStaticSiteCoreLoaderV1(routes),channelName=`static-fixture:${crypto.randomUUID()}`,observer=new BroadcastChannel(channelName),events:any[]=[];
 observer.onmessage=event=>events.push(event.data);
 const wait=async(predicate:()=>boolean)=>{const end=Date.now()+3000;while(!predicate()){if(Date.now()>end)throw new Error("fixture event timeout");await new Promise(resolve=>setTimeout(resolve,5));}};
 const compile=async(response:Response)=>WebAssembly.compile(await response.arrayBuffer());
 const owners=[new AbortController(),new AbortController()];
 const first=loadDeferredPackedCoreV1(loader,channelName,fixture.cores[0]!.url,compile,undefined,owners[0]!.signal),second=loadDeferredPackedCoreV1(loader,channelName,fixture.cores[1]!.url,compile,undefined,owners[1]!.signal);void first.catch(()=>{});
 const secondResult=second.then(()=>"unexpected",error=>error.code);
 try {
  await wait(()=>events.filter(e=>e.stage==="paused").length===2);
  const a=events.find(e=>e.stage==="paused"&&e.file==="a.wasm"),b=events.find(e=>e.stage==="paused"&&e.file==="b.wasm");expect(a.operationId).not.toBe(b.operationId);
  observer.postMessage({kind:"deferred-load-command",operationId:a.operationId,attempt:a.attempt,action:"retry"});
  observer.postMessage({kind:"deferred-load-command",operationId:b.operationId,attempt:b.attempt,action:"cancel"});
  const module=await first;expect(module).not.toBeNull();expect(((await WebAssembly.instantiate(module!)).exports.answer as ()=>number)()).toBe(fixture.answer);
  expect(await secondResult).toBe("cancelled");expect(signals.get(fixture.cores[0]!.url)?.aborted).toBe(false);expect(signals.get(fixture.cores[1]!.url)?.aborted).toBe(true);await wait(()=>events.some(e=>e.operationId===a.operationId&&e.stage==="ready")&&events.some(e=>e.operationId===b.operationId&&e.stage==="cancelled"));
  for(const row of fixture.cores)expect(opened.filter(url=>url===row.url)).toHaveLength(row.opens);
  expect(cancelled.sort()).toEqual(fixture.cores.map(row=>row.url).sort());
 } finally {for(const owner of owners)owner.abort();await Promise.allSettled([first,second]);observer.close();}
});


test.each(fixture.published)("installed static-site $name route retries its attested part",async row=>{
 const {installStaticRoutesV1}=await import("../../../../../🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts"),{compilePublishedCoreModuleV1}=await import("../../../../../🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts"),{createHash}=await import("node:crypto"),{gzipSync}=await import("node:zlib");
 const wasm=Uint8Array.from(fixture.wasm),encoded=row.gzip?Uint8Array.from(gzipSync(wasm)):wasm,digest=createHash("sha256").update(encoded).digest("hex"),part=`/semio-parts/${digest}.gzpart`,url=`https://site.test${row.path}`,requests:string[]=[];
 const scope={location:new URL("https://site.test/index.html"),crypto,fetch:async(input:RequestInfo|URL)=>{const path=String(input);requests.push(path);return requests.length===1?new Response(null,{status:503}):new Response(encoded.slice());}};
 installStaticRoutesV1({version:1,entries:[],files:[{path:row.path,type:row.type,encoding:"identity",load:"on-demand",bytes:encoded.length,sha256:digest,parts:[{path:part,bytes:encoded.length}]}]},scope as never);
 const routes=(scope as typeof scope & {__semioCore:{has(url:URL):boolean;open:Parameters<typeof createStaticSiteCoreLoaderV1>[0]["open"]}}).__semioCore;
 expect(routes).toBeDefined();expect(routes.has(new URL(url))).toBe(true);expect(routes.has(new URL("https://site.test/unrelated.wasm"))).toBe(false);expect(routes.has(new URL(`https://other.test${row.path}`))).toBe(false);
 const channelName=`installed-static:${crypto.randomUUID()}`,observer=new BroadcastChannel(channelName),events:any[]=[];observer.onmessage=event=>events.push(event.data);const owner=new AbortController(),decoded=Promise.withResolvers<void>(),publish=Promise.withResolvers<void>();
 const run=loadDeferredPackedCoreV1(createStaticSiteCoreLoaderV1(routes),channelName,url,async response=>{const module=await compilePublishedCoreModuleV1(response,url,undefined,body=>body);decoded.resolve();await publish.promise;return module;},undefined,owner.signal);void run.catch(()=>{});
 const wait=async(predicate:()=>boolean)=>{const end=Date.now()+3000;while(!predicate()){if(Date.now()>end)throw new Error("fixture event timeout");await new Promise(resolve=>setTimeout(resolve,5));}};
 try {
  await wait(()=>events.some(event=>event.stage==="paused"));const paused=events.find(event=>event.stage==="paused");expect(paused.code).toBe("network");
  observer.postMessage({kind:"deferred-load-command",operationId:paused.operationId,attempt:paused.attempt,action:"retry"});
  await Promise.race([decoded.promise,run.then(()=>{throw new Error("compiled without gate");})]);expect(events.some(event=>event.stage==="ready")).toBe(false);publish.resolve();
  const module=await run,reference=await WebAssembly.instantiate(wasm);expect(((await WebAssembly.instantiate(module!)).exports.answer as ()=>number)()).toBe((reference.instance.exports.answer as ()=>number)());expect(requests).toEqual([part,part]);
  await wait(()=>events.some(event=>event.stage==="ready"));
 } finally {publish.resolve();owner.abort();await Promise.allSettled([run]);observer.close();}
});
