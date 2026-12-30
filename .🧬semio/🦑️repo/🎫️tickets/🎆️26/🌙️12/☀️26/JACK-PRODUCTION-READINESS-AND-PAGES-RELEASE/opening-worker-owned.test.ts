import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { createContext, Script } from "node:vm";
import { originalBootstrapStockFromWire } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { turnBootstrapCompositionFixture } from "@semio-tech/framework-actor/testing/fixtures";
import { shardWorkerSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import fixture from "./opening-dispose.json";

type Message=Record<string,unknown>;
const actor=fixture.actor,generation=BigInt(fixture.generation),operation=BigInt(fixture.operation),originalGeneration=BigInt(fixture.originalGeneration);
function harness(bridge:(url:string)=>Promise<unknown>){
 const events:Message[]=[],releases:string[]=[];
 let dispatch!:(event:{data:Message})=>Promise<void>;
 const self={location:{href:"https://site.invalid/shard.js"},postMessage:(event:Message)=>events.push(event),addEventListener:(kind:string,listener:typeof dispatch)=>{if(kind==="message")dispatch=listener}};
 const vm=createContext({URL,AbortController,TextDecoder,TextEncoder,performance,console,setInterval:()=>null,clearInterval(){},fakeImport:bridge,releases,WebAssembly:{Suspending:class{},promising:(f:unknown)=>f},self});
 const source=shardWorkerSource(),anchor='await import(/* @vite-ignore */ moduleUrl)';
 expect(source.split(anchor)).toHaveLength(2);
 new Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(vm);
 new Script("armGuestRuntimeDiagnostics=async()=>{};const realRelease=coreModules.release.bind(coreModules);coreModules.release=holder=>{releases.push(holder);return realRelease(holder)};").runInContext(vm);
 return {
  events,releases,
  configureCompile:(compile:(url:string,grant:number|null,signal:AbortSignal)=>Promise<WebAssembly.Module>)=>{vm.fixtureCompile=compile;new Script("coreModules.compile=fixtureCompile").runInContext(vm);},
  holders:(url:string)=>new Script("coreModules.holders("+JSON.stringify(url)+")").runInContext(vm),
  actorGeneration:()=>new Script("actors.get("+JSON.stringify(actor)+")?.activationGeneration").runInContext(vm),
  activate:(g:bigint,op:bigint,name:string,id=actor)=>dispatch({data:{kind:"activate",requestId:name,actorId:id,activationGeneration:g,moduleUrl:"https://site.invalid/"+name,originalAdmission:{...originalBootstrapStockFromWire(turnBootstrapCompositionFixture).operation,operation:op,generation:originalGeneration}}}),
  dispose:(g:bigint,attempt:number)=>dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:g,closeAttempt:attempt}}),
 };
}

test("unadopted opening closes its exact frontier before a late import can publish",async()=>{
 const started=Promise.withResolvers<void>(),permit=Promise.withResolvers<void>();
 const make={createActorApi:async(_actor:unknown,_generation:unknown,acquire:()=>unknown)=>{acquire();return {};}};
 const worker=harness(async url=>{if(url.endsWith("/opening")){started.resolve();await permit.promise;}return make;});
 const opening=worker.activate(generation,operation,"opening");
 try{
  await started.promise;
  await worker.dispose(generation+1n,1);
  expect(worker.releases).toEqual([]);
  await worker.dispose(generation,1);
  expect(worker.events.filter(event=>event.kind==="original-activation-unadopted")).toEqual([{kind:"original-activation-unadopted",requestId:"opening",actorId:actor,activationGeneration:generation,operation,generation:originalGeneration}]);
  await worker.activate(generation+1n,operation+1n,"replacement");
  expect(worker.actorGeneration()).toBe(generation+1n);
 }finally{
  permit.resolve();
  await opening;
 }
 expect(worker.actorGeneration()).toBe(generation+1n);
 expect(worker.releases).toEqual([actor+"#"+generation]);
 expect(worker.events.filter(event=>event.kind==="result"&&event.requestId==="opening")).toHaveLength(1);
});

test("adopted opening reports the matching close attempt and retains the core until true",async()=>{
 const adopted=Promise.withResolvers<void>(),permit=Promise.withResolvers<void>();
 let closes=0;
 const worker=harness(async()=>({createActorApi:async(_actor:unknown,_generation:unknown,acquire:()=>any)=>{const {source:originalSource}=acquire();adopted.resolve();await permit.promise;return {originalSource,closeOriginal:async()=>({operation:originalSource.operation,generation:originalSource.generation,sourceClosed:++closes===2})};}}));
 const opening=worker.activate(generation,operation,"opening");
 await adopted.promise;
 await worker.dispose(generation,1);
 permit.resolve();
 await opening;
 const replies=()=>worker.events.filter(event=>event.kind==="original-source-close").map(({closeAttempt,sourceClosed})=>[closeAttempt,sourceClosed]);
 expect(replies()).toEqual([[1,false]]);
 expect(worker.releases).toEqual([]);
 expect(worker.actorGeneration()).toBeUndefined();
 await worker.dispose(generation,1);
 await worker.dispose(generation+1n,2);
 expect(closes).toBe(1);
 await worker.dispose(generation,2);
 await worker.dispose(generation,2);
 const db=new Database(":memory:");
 try{
  const result=db.query("select group_concat(json_extract(value, '$[0]') || ':' || json_extract(value, '$[1]'), ',') AS outcomes from json_each(?)").get(JSON.stringify(replies()));
  expect(result).toEqual({outcomes:"1:0,2:1"});
 }finally{db.close();}
 expect(worker.releases).toEqual([actor+"#"+generation]);
 expect(worker.events.filter(event=>event.kind==="original-activation-unadopted")).toHaveLength(0);
});

test("opening cancellation releases only its own holder while the sibling compiles",async()=>{
 const both=Promise.withResolvers<void>(),ready=Promise.withResolvers<WebAssembly.Module>();
 let loads=0,compiles=0,signal:AbortSignal|undefined;
 const url="https://site.invalid/shared.wasm";
 const worker=harness(async()=>({createActorApi:async(_actor:unknown,_gen:unknown,acquire:()=>unknown,_clock:unknown,load:(url:string)=>Promise<WebAssembly.Module>)=>{
  const result=load(url);
  if(++loads===2)both.resolve();
  await result;
  acquire();
  return {};
 }}));
 worker.configureCompile((_url,_grant,compileSignal)=>{
  compiles++;signal=compileSignal;return ready.promise;
 });
 const sibling=worker.activate(generation,operation,"sibling","sibling");
 const cancelled=worker.activate(generation+1n,operation+1n,"cancelled");
 await both.promise;
 expect(worker.holders(url)).toBe(2);
 await worker.dispose(generation+1n,1);
 expect(worker.holders(url)).toBe(1);
 expect(signal?.aborted).toBe(false);
 ready.resolve(new WebAssembly.Module(new Uint8Array([0,97,115,109,1,0,0,0])));
 await Promise.all([sibling,cancelled]);
 expect(compiles).toBe(1);
 expect(worker.actorGeneration()).toBeUndefined();
 expect(worker.events.filter(event=>event.kind==="core-module").map(event=>event.actorId)).toEqual(["sibling"]);
 expect(worker.releases).toEqual([actor+"#"+(generation+1n)]);
});
