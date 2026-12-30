import { expect,test } from "bun:test";
import { createContext, Script } from "node:vm";
import { KernelOriginalBootstrapStock, originalBootstrapStockFromWire } from "@semio-tech/framework-actor/retained-turn/bootstrap";
import { turnBootstrapCompositionFixture } from "@semio-tech/framework-actor/testing/fixtures";
import { ShardRequestTransport } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts";
import { ShardExactActivations } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";
import { shardWorkerSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";

test("opening retirement returns actual funded Original stock once through the worker and host",async()=>{
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(turnBootstrapCompositionFixture));
 const opening=Promise.withResolvers<void>(),ready=Promise.withResolvers<void>(),held=Promise.withResolvers<void>(),failed=Promise.withResolvers<void>(),paid=Promise.withResolvers<void>();
 let dispatch!:(event:{data:any})=>Promise<void>,attempts=0,nativeCloses=0,receipts=0,returns=0;
 const posted:any[]=[];
 const worker:any={onmessage:null,onerror:null,onmessageerror:null,postMessage(message:unknown){posted.push(message);queueMicrotask(()=>void dispatch({data:message}));},terminate(){}};
 const state:any={
  createWorker:()=>worker,now:()=>performance.now(),shards:[],pending:new Map(),requestSeq:0,activationGeneration:0n,
  actorActivations:new Map(),actorShard:new Map(),originalClosures:new Map(),originalReturns:new Map(),
  actorsPastFirstTurn:new Set(),outstandingEffectsByActor:new Map(),coreModules:{seeds:()=>[],release:()=>[]},
  originalWorkStock:{
   admit:async()=>stock.admit(),
   receive:async(admission:any,receipt:any)=>{stock.receive(admission,receipt);receipts++;},
   returnClosed:async(admission:any,closed:boolean)=>{
    if(++attempts===1){failed.resolve();throw new Error("test host could not settle the paid return");}
    stock.returnClosed(admission,closed);
    returns++;
    paid.resolve();
   },
  },
 };
 const hub:any={
  state,watchdog:{noteLiveness(){},recordHeartbeat(){}},effects:{abortOutstandingEffects(){}},
  routing:{assignShard(id:string){state.actorShard.set(id,0);state.shards[0].actorIds.add(id);return state.shards[0];},recycleIdle(){}},
 };
 const transport=new ShardRequestTransport(hub),host=new ShardExactActivations(hub);
 hub.transport=transport;hub.activations=host;state.shards.push(transport.spawnShard(0));
 const vm=createContext({
  URL,AbortController,TextDecoder,TextEncoder,structuredClone,performance,console,setInterval:()=>null,clearInterval(){},
  WebAssembly:{Suspending:class{},promising:(f:unknown)=>f},
  self:{
   location:{href:"https://site.invalid/shard.js"},
   postMessage:(data:any)=>queueMicrotask(()=>{
    worker.onmessage({data:structuredClone(data)});
    if(data.kind==="original-source-close"&&data.sourceClosed===false)held.resolve();
   }),
   addEventListener:(kind:string,listener:typeof dispatch)=>{if(kind==="message")dispatch=listener;},
  },
 });
 vm.fakeImport=async()=>({createActorApi:async(_actor:unknown,_generation:unknown,acquire:()=>any,clock:()=>bigint)=>{const {source:originalSource,returned}=acquire();
  opening.resolve();await ready.promise;
  return {originalSource,closeOriginal:async()=>{
   if(++nativeCloses===1)return {operation:originalSource.operation,generation:originalSource.generation,sourceClosed:false};
   const turn=originalSource.issue();
   const receipt={input:turn.input,spent:{copiedItems:1,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},workUnitsSpent:1};
   originalSource.receive(receipt);
   returned.receipt(receipt);
   originalSource.close();
   return {operation:originalSource.operation,generation:originalSource.generation,sourceClosed:true};
  }};
 }});
 const authored=shardWorkerSource(),anchor='await import(/* @vite-ignore */ moduleUrl)';
 expect(authored.split(anchor)).toHaveLength(2);
 new Script(authored.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(vm);
 new Script("armGuestRuntimeDiagnostics=async()=>{};coreModules.release=()=>[];").runInContext(vm);
 const refusal=host.activate("opening","https://site.invalid/bridge",[],{} as never).then(()=>null,error=>error);
 await opening.promise;
 expect(stock.liveSources).toBe(1);
 host.dispose("opening");ready.resolve();
 expect((await refusal)?.message).toContain("disposed");await held.promise;
 expect(stock.liveSources).toBe(1);
 expect(posted.filter(row=>row.kind==="dispose").map(row=>row.closeAttempt)).toEqual([1]);
 host.dispose("opening");
 await failed.promise;
 for(let turn=0;turn<8;turn++)await Promise.resolve();
 expect(receipts).toBe(1);
 expect(stock.liveSources).toBe(1);
 host.dispose("opening");
 await paid.promise;
 for(let turn=0;turn<8;turn++)await Promise.resolve();
 expect(stock.liveSources).toBe(0);
 expect(returns).toBe(1);
 expect(nativeCloses).toBe(2);
 expect(posted.filter(row=>row.kind==="dispose").map(row=>row.closeAttempt)).toEqual([1,2]);
 expect(new Script('actors.has("opening")').runInContext(vm)).toBe(false);
 expect(state.originalClosures.size).toBe(0);
},10000);
