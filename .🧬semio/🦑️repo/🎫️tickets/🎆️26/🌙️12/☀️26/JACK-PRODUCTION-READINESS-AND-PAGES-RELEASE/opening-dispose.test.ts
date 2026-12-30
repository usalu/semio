import {expect,test} from "bun:test";
import vm from "node:vm";
import {Database} from "bun:sqlite";
import fixture from "./opening-dispose.json";
import {preAdoptionDisposePrototypeV1} from "./opening-dispose-prototype";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";

test("dispose during a real pending worker activation cannot publish a late actor",async()=>{
 const events:any[]=[],releases:string[]=[];let dispatch!:(event:unknown)=>Promise<void>,finish!:()=>void,entered!:()=>void;
 const gate=new Promise<void>(r=>finish=r),started=new Promise<void>(r=>entered=r);
 const fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,adopt:()=>unknown)=>{entered();await gate;adopt();return {originalSource:{operation:7n,generation:1n},closeOriginal:async()=>({operation:7n,generation:1n,sourceClosed:true})}}});
 const source=preAdoptionDisposePrototypeV1(shardWorkerSource()),anchor='await import(/* @vite-ignore */ moduleUrl)';expect(source.split(anchor)).toHaveLength(2);
 const context=vm.createContext({URL,AbortController,TextDecoder,performance,console,setInterval:()=>null,clearInterval(){},fakeImport,releases,WebAssembly:{Suspending:class{},promising:(x:unknown)=>x},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(v:unknown)=>events.push(v),addEventListener:(kind:string,fn:typeof dispatch)=>{if(kind==="message")dispatch=fn}}});
 new vm.Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(context);
 new vm.Script('armGuestRuntimeDiagnostics = async () => {}; coreModules.release = holder => releases.push(holder);').runInContext(context);
 const actor=fixture.actor,generation=BigInt(fixture.generation),admission={operation:BigInt(fixture.operation),generation:BigInt(fixture.originalGeneration)};
 const active=dispatch({data:{kind:"activate",requestId:"req",actorId:actor,activationGeneration:generation,moduleUrl:"https://site.invalid/bridge.js",originalAdmission:admission}});await started;
 await dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:BigInt(fixture.staleGeneration)}});expect(releases).toEqual([]);
 await dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:generation}});await dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:generation}});const db=new Database(":memory:");try{const oracle=db.query("SELECT ? || '#' || ? AS holder").get(actor,generation.toString()) as {holder:string};expect(releases).toEqual([oracle.holder])}finally{db.close()}finish();await active;
 expect(new vm.Script(`actors.has(${JSON.stringify(actor)})`).runInContext(context)).toBe(false);expect(events.some(x=>x.kind==="original-activation-unadopted")).toBe(true);
});
