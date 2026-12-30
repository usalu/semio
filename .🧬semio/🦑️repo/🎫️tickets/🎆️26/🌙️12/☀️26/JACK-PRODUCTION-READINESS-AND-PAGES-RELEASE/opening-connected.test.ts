import {expect,test} from "bun:test";
import vm from "node:vm";
import fixture from "./opening-dispose.json";
import {adoptedOpeningPrototypeV1} from "./opening-adopted-prototype";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import {ShardRequestTransport} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts";
import {ShardExactActivations} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🪪️exact-activation/🟦️.ts";

test("the retained host owner can retry; actor lookup alone cannot find it",async()=>{
 let dispatch!:(event:unknown)=>Promise<void>,finish!:()=>void,entered!:()=>void,closes=0,returns=0;const sent:any[]=[],received:any[]=[];
 const gate=new Promise<void>(r=>finish=r),started=new Promise<void>(r=>entered=r);
 const fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,adopt:()=>unknown)=>{adopt();entered();await gate;return {originalSource:{operation:7n,generation:1n},closeOriginal:async()=>({operation:7n,generation:1n,sourceClosed:++closes===2})}}});
 const worker:any={onmessage:null,onerror:null,onmessageerror:null,postMessage(v:unknown){sent.push(v);void dispatch({data:v})},terminate(){}};
 const state:any={createWorker:()=>worker,now:()=>0,shards:[],actorActivations:new Map(),actorShard:new Map(),originalClosures:new Map(),originalReturns:new Map(),pending:new Map(),outstandingEffectsByActor:new Map(),coreModules:{release(){}},originalWorkStock:{returnClosed:async()=>{returns++}}};
 const hub:any={state,watchdog:{noteLiveness(){},recordHeartbeat(){}},effects:{abortOutstandingEffects(){}}},transport=new ShardRequestTransport(hub),slot=transport.spawnShard(0);state.shards.push(slot);hub.transport=transport;hub.routing={recycleIdle(){}};
 const source=adoptedOpeningPrototypeV1(shardWorkerSource()),anchor='await import(/* @vite-ignore */ moduleUrl)';expect(source.split(anchor)).toHaveLength(2);
 const context=vm.createContext({URL,AbortController,TextDecoder,performance,console,setInterval:()=>null,clearInterval(){},fakeImport,WebAssembly:{Suspending:class{},promising:(x:unknown)=>x},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(v:any)=>{received.push(v);worker.onmessage({data:v})},addEventListener:(kind:string,fn:typeof dispatch)=>{if(kind==="message")dispatch=fn}}});
 new vm.Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(context);new vm.Script('armGuestRuntimeDiagnostics = async () => {}; coreModules.release = () => [];').runInContext(context);
 const actor=fixture.actor,generation=BigInt(fixture.generation),operation=BigInt(fixture.operation),originalGeneration=BigInt(fixture.originalGeneration),admission={operation,generation:originalGeneration};
 const owner:any={slot,actorId:actor,generation,originalAdmission:admission,teardownPosted:false,instance:null,close:null,returned:null,available:true,activated:false,dead:false,operationsAllowed:true};state.actorActivations.set(actor,owner);state.actorShard.set(actor,slot.index);slot.actorIds.add(actor);
 const active=dispatch({data:{kind:"activate",requestId:"req",actorId:actor,activationGeneration:generation,moduleUrl:"https://site.invalid/bridge.js",originalAdmission:admission}});await started;
 const host=new ShardExactActivations(hub);host.dispose(actor);finish();await active;for(let i=0;i<8;i++)await Promise.resolve();
 expect(closes).toBe(1);expect(state.originalClosures.get(operation)).toBe(owner);expect(received.some(x=>x.kind==="original-source-close"&&x.sourceClosed===false)).toBe(true);expect(returns).toBe(0);expect(new vm.Script(`actors.has(${JSON.stringify(actor)})`).runInContext(context)).toBe(false);
 host.dispose(actor);for(let i=0;i<8;i++)await Promise.resolve();expect(sent.filter(x=>x.kind==="dispose")).toHaveLength(1);expect(returns).toBe(0);
 host.disposeActivation(owner);for(let i=0;i<20;i++)await Promise.resolve();expect(sent.filter(x=>x.kind==="dispose")).toHaveLength(2);expect(closes).toBe(2);expect(returns).toBe(1);expect(state.originalClosures.has(operation)).toBe(false);host.disposeActivation(owner);for(let i=0;i<8;i++)await Promise.resolve();expect(returns).toBe(1);
});
