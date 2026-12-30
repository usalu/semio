import {expect,test} from "bun:test";
import vm from "node:vm";
import fixture from "./opening-dispose.json";
import {adoptedOpeningPrototypeV1} from "./opening-adopted-prototype";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";

test("dispose after Original adoption cannot publish a late actor",async()=>{
 const events:any[]=[],releases:string[]=[];let dispatch!:(event:unknown)=>Promise<void>,finish!:()=>void,entered!:()=>void,closes=0;
 const gate=new Promise<void>(r=>finish=r),started=new Promise<void>(r=>entered=r);
 const fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,adopt:()=>unknown)=>{adopt();entered();await gate;return {originalSource:{operation:7n,generation:1n},closeOriginal:async()=>{closes++;return {operation:7n,generation:1n,sourceClosed:true}}}}});
 const source=adoptedOpeningPrototypeV1(shardWorkerSource()),anchor='await import(/* @vite-ignore */ moduleUrl)';expect(source.split(anchor)).toHaveLength(2);
 const context=vm.createContext({URL,AbortController,TextDecoder,performance,console,setInterval:()=>null,clearInterval(){},fakeImport,releases,WebAssembly:{Suspending:class{},promising:(x:unknown)=>x},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(v:unknown)=>events.push(v),addEventListener:(kind:string,fn:typeof dispatch)=>{if(kind==="message")dispatch=fn}}});
 new vm.Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(context);new vm.Script('armGuestRuntimeDiagnostics = async () => {}; coreModules.release = holder => releases.push(holder);').runInContext(context);
 const actor=fixture.actor,generation=BigInt(fixture.generation),admission={operation:BigInt(fixture.operation),generation:BigInt(fixture.originalGeneration)};
 const active=dispatch({data:{kind:"activate",requestId:"req",actorId:actor,activationGeneration:generation,moduleUrl:"https://site.invalid/bridge.js",originalAdmission:admission}});await started;
 await dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:BigInt(fixture.staleGeneration)}});await dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:generation}});finish();await active;
 expect(closes).toBe(1);expect(events.filter(x=>x.kind==="original-source-close"&&x.sourceClosed).length).toBe(1);expect(releases).toEqual([`${actor}#${generation}`]);expect(new vm.Script(`actors.has(${JSON.stringify(actor)})`).runInContext(context)).toBe(false);
});
