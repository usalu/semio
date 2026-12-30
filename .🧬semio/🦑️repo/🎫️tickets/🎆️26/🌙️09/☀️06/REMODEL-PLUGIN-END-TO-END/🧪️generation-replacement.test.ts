import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";

const processRoot=resolve("🧰️framework/🔨️modules/🏃️process");
const dependencyRoot=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies");
const leases=await import(join(processRoot,"🔒️leases/🟦️.ts"));
const core=await import(join(dependencyRoot,"🚦️concurrent/🟦️.ts"));
const concurrent=await import(join(dependencyRoot,"🚦️concurrent/💾️storage/🟦️.ts"));

test("replacement waits for another actual generation reader",async()=>{
 const base=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"replace-")),store=join(base,"s"),directory=join(base,"l");mkdirSync(store);mkdirSync(directory);
 const generation="a".repeat(64),control={signal:new AbortController().signal},signal=control.signal,identity=concurrent.concurrentStoreIdentityV1(store);
 const source=readFileSync(join(dependencyRoot,"💾️storage/🟦️.ts"),"utf8"),start=source.indexOf("async function replaceJavascriptDependencyGenerationV1("),end=source.indexOf("\n/**",start);expect(start).toBeGreaterThan(0);expect(end).toBeGreaterThan(start);
 const names=["repositoryLeaseDirectoryV1","concurrentPinResourceV1","concurrentStoreIdentityV1","acquirePublishedOrFreshResourceLeaseV1","concurrentProtocolV1","requireJavascriptDependencyStoreFrameV1","requireResourceLeaseCustodyV1","retainedJavascriptDependencyStoreCustodyV1","pinJavascriptDependencyGenerationsV1"];
 const ports=[()=>directory,core.concurrentPinResourceV1,concurrent.concurrentStoreIdentityV1,(options:any)=>leases.acquirePublishedOrFreshResourceLeaseV1({...options,control:undefined}),{wait:{maximumWriterMilliseconds:5000}},()=>{},()=>{},new Set(),async(frame:any,ids:string[])=>{frame.pins.push(...await concurrent.acquireConcurrentPinsV1(directory,identity,ids,undefined,signal));}];
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(start,end)+"\nreturn replaceJavascriptDependencyGenerationV1;");const run=new Function(...names,code)(...ports);
 const reader=await concurrent.acquireConcurrentPinsV1(directory,identity,[generation],undefined,signal),own=await concurrent.acquireConcurrentPinsV1(directory,identity,[generation],undefined,signal),frame={workspace:base,store:{root:store},control,pins:own};
 let replaced=0;const work=run(frame,generation,()=>{replaced++;});
 try{await new Promise(accept=>setTimeout(accept,100));expect(replaced).toBe(0);reader[0].release();await work;expect(replaced).toBe(1);const db=new Database(":memory:");try{expect(db.query("select ?1 = 1 ok").get(replaced)).toEqual({ok:1});}finally{db.close();}expect(frame.pins).toHaveLength(1);}
 finally{for(const pin of frame.pins)pin.release();rmSync(base,{recursive:true,force:true});}
});
