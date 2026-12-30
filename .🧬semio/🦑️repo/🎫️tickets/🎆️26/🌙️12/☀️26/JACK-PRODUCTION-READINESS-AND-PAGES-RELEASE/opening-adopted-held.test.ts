import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import vm from "node:vm";
import fixture from "./opening-dispose.json";
import {adoptedOpeningPrototypeV1} from "./opening-adopted-prototype";
import {shardWorkerSource} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts";

test("an unclosed adopted Original stays privately owned until the matching retry",async()=>{
 const events:any[]=[],releases:string[]=[];let dispatch!:(event:unknown)=>Promise<void>,finish!:()=>void,entered!:()=>void,closes=0;
 const gate=new Promise<void>(r=>finish=r),started=new Promise<void>(r=>entered=r);
 const fakeImport=async()=>({createActorApi:async(_a:unknown,_g:unknown,adopt:()=>unknown)=>{adopt();entered();await gate;return {originalSource:{operation:7n,generation:1n},closeOriginal:async()=>({operation:7n,generation:1n,sourceClosed:++closes===2})}}});
 const source=adoptedOpeningPrototypeV1(shardWorkerSource()),anchor='await import(/* @vite-ignore */ moduleUrl)';expect(source.split(anchor)).toHaveLength(2);
 const context=vm.createContext({URL,AbortController,TextDecoder,performance,console,setInterval:()=>null,clearInterval(){},fakeImport,releases,WebAssembly:{Suspending:class{},promising:(x:unknown)=>x},self:{location:{href:"https://site.invalid/shard.js"},postMessage:(v:unknown)=>events.push(v),addEventListener:(kind:string,fn:typeof dispatch)=>{if(kind==="message")dispatch=fn}}});
 new vm.Script(source.replace(anchor,"await fakeImport(moduleUrl)")).runInContext(context);new vm.Script('armGuestRuntimeDiagnostics = async () => {}; coreModules.release = holder => releases.push(holder);').runInContext(context);
 const actor=fixture.actor,generation=BigInt(fixture.generation),dispose=(g:bigint)=>dispatch({data:{kind:"dispose",actorId:actor,activationGeneration:g}}),active=dispatch({data:{kind:"activate",requestId:"req",actorId:actor,activationGeneration:generation,moduleUrl:"https://site.invalid/bridge.js",originalAdmission:{operation:7n,generation:1n}}});await started;await dispose(generation);finish();await active;
 expect(closes).toBe(1);expect(releases).toEqual([]);expect(new vm.Script(`actors.has(${JSON.stringify(actor)})`).runInContext(context)).toBe(false);await expect(new vm.Script('loadActor("a", 2n, "unused", null, null, [], false, null, {open:true})').runInContext(context)).rejects.toThrow("activation-already-owned");await dispose(BigInt(fixture.staleGeneration));expect(closes).toBe(1);await dispose(generation);await dispose(generation);
 const db=new Database(":memory:");try{const expected=db.query("SELECT sum(CASE WHEN value THEN 1 ELSE 0 END) AS closed FROM json_each(?)").get(JSON.stringify([false,true])) as {closed:number};expect(events.filter(x=>x.kind==="original-source-close"&&x.sourceClosed).length).toBe(expected.closed)}finally{db.close()}expect(closes).toBe(2);expect(releases).toEqual([`${actor}#${generation}`]);
});
