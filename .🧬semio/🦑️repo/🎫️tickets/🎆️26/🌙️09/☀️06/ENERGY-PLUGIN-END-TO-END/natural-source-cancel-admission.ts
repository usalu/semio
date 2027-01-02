import {strict as assert} from "node:assert";import {readFileSync} from "node:fs";import {resolve} from "node:path";
const {createNaturalSourceRuntimeV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📚️natural-source/🚪️runtime/🟦️.ts"));
const fixture=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📚️natural-source/🧪️tests/abort-admission.json","utf8"));
const declaration={formatKind:"s.stdio.idf@25.2",extension:".idf",mediaType:"text/plain",binary:true};
let failures=0;
for(const row of fixture){
 const controller=new AbortController(),reason=new DOMException("cancelled before lane admission","AbortError");
 let created=0,lanes=0;const retired:number[]=[];
 const runtime=createNaturalSourceRuntimeV1({openInstance:async()=>{created++;controller.abort(reason);return 41;},destroyInstance:async instance=>{retired.push(instance);},holdLane:async()=>{lanes++;throw Error("cancelled transfer entered the command lane");},yieldTurn:async()=>{},now:()=>0});
 const control={signal:controller.signal,progress:()=>{}},file=new Blob(["Version,25.2;"]);
 if(row.mode==="action")controller.abort(reason);
 const operation=row.mode==="open"?runtime.openNaturalSource("app",declaration,file,control):runtime.sendNaturalSourceAction(41,declaration,{id:"import",args:new Uint8Array()},file,control);
 try {await assert.rejects(operation,error=>error===reason);assert.deepEqual({created,lanes,retired},{created:row.created,lanes:row.lanes,retired:row.retired});}
 catch(error){console.error(row.case, {created,lanes,retired}, String(error));failures++;}
}
assert.equal(failures,0);console.log(fixture.length+" natural source cancellation cases passed");
