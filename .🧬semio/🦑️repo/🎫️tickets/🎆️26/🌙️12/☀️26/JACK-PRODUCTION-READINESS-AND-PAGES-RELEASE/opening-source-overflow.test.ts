import {expect,test} from "bun:test";
import {createContext,Script} from "node:vm";
import {KernelOriginalBootstrapStock,originalBootstrapStockFromWire} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🟦️.ts";
import {originalOperationWorkerSource} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📦️packages/🟦️typescript/🎟️retained-turn/🟦️.ts";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🏛️bootstrap/🧪️tests/🧫️fixtures/🔣️.json";

test("overflow is refused before Original leaves the worker acquisition",async()=>{
 const stockData=structuredClone(fixture);stockData.stock.maximumElapsedUs=stockData.operation.maximumElapsedUs="18446744073709551615";const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(stockData)),original=stock.admit(),events:any[]=[];let dispatch!:(event:{data:any})=>Promise<void>,offered=false,escaped=false;
 const vm=createContext({URL,AbortController,TextDecoder,TextEncoder,performance:{now:()=>1,timeOrigin:0},console,setInterval:()=>null,clearInterval(){},WebAssembly:{Suspending:class{},promising:(f:unknown)=>f},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(event:any)=>events.push(event),addEventListener:(kind:string,listener:typeof dispatch)=>{if(kind==="message")dispatch=listener}}});
 new Script(originalOperationWorkerSource()).runInContext(vm);const Source=new Script("OriginalOperationSource").runInContext(vm);
 vm.fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,acquire:()=>any,clock:()=>bigint)=>{const offer=acquire();offered=true;const source=offer.source??new Source(offer.admission,clock);escaped=true;return {originalSource:source}}});
 const source=shardWorkerSource(),anchor="await import(/* @vite-ignore */ moduleUrl)";expect(source.split(anchor)).toHaveLength(2);new Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(vm);new Script("armGuestRuntimeDiagnostics=async()=>{};coreModules.release=()=>[];").runInContext(vm);
 await dispatch({data:{kind:"activate",requestId:"overflow",actorId:"alpha",activationGeneration:1n,moduleUrl:"https://site.invalid/bridge",originalAdmission:original}});
 expect(offered).toBe(false);expect(escaped).toBe(false);const unadopted=events.filter(row=>row.kind==="original-activation-unadopted");expect(unadopted).toHaveLength(1);expect(unadopted[0].operation).toBe(original.operation);expect(unadopted[0].generation).toBe(original.generation);expect(stock.liveSources).toBe(1);stock.returnClosed(original,true);expect(stock.liveSources).toBe(0);
});

test("successful handoff retains the exact source when the bridge later throws",async()=>{
 const stock=new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(fixture)),original=stock.admit(),events:any[]=[];let dispatch!:(event:{data:any})=>Promise<void>,held:any;
 const vm=createContext({URL,AbortController,TextDecoder,TextEncoder,performance:{now:()=>1,timeOrigin:0},console,setInterval:()=>null,clearInterval(){},WebAssembly:{Suspending:class{},promising:(f:unknown)=>f},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(event:any)=>events.push(event),addEventListener:(kind:string,listener:typeof dispatch)=>{if(kind==="message")dispatch=listener}}});
 vm.fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,acquire:()=>any)=>{held=acquire().source;throw Error("after-transfer")}});
 const source=shardWorkerSource(),anchor="await import(/* @vite-ignore */ moduleUrl)";expect(source.split(anchor)).toHaveLength(2);new Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(vm);new Script("armGuestRuntimeDiagnostics=async()=>{};coreModules.release=()=>[];").runInContext(vm);
 await dispatch({data:{kind:"activate",requestId:"after",actorId:"alpha",activationGeneration:1n,moduleUrl:"https://site.invalid/bridge",originalAdmission:original}});
 expect(held.operation).toBe(original.operation);expect(held.generation).toBe(original.generation);expect(events.filter(row=>row.kind==="original-activation-unadopted")).toHaveLength(0);
 await dispatch({data:{kind:"dispose",actorId:"alpha",activationGeneration:1n,closeAttempt:1}});expect(events.filter(row=>row.kind==="original-source-close").map(row=>row.sourceClosed)).toEqual([false]);expect(stock.liveSources).toBe(1);
});
