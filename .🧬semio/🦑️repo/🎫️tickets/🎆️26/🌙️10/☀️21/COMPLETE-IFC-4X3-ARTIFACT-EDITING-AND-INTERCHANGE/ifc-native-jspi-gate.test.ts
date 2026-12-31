import { expect,test } from "bun:test";
import { shardWorkerBootstrapSource } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🥾️worker-bootstrap-and-faults/🟦️.ts";

test("actual shard bootstrap fails closed when either JSPI capability is absent",()=>{
 const source=shardWorkerBootstrapSource(),start=source.indexOf('if (typeof WebAssembly === "undefined"'),end=source.indexOf('// 🩺️ Nothing inside a Worker',start);
 expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);
 const gate=new Function("self","WebAssembly",source.slice(start,end));
 for(const wasm of [{},{Suspending:()=>{}},{promising:()=>{}}]){
  const sent:any[]=[];
  expect(()=>gate({postMessage:(x:any)=>sent.push(x)},wasm)).toThrow("JSPI");
  expect(sent).toHaveLength(1);
  expect(sent[0]).toMatchObject({kind:"trap",actorId:"*",activationGeneration:null});
 }
 const sent:any[]=[];gate({postMessage:(x:any)=>sent.push(x)},{Suspending:()=>{},promising:()=>{}});
 expect(sent).toEqual([]);
});
