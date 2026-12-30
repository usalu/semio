import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🟦️.ts";
const source=readFileSync(file,"utf8"), start=source.indexOf("async function commitPickedFileV1"), end=source.indexOf("\n}",source.indexOf("export async function openPickedFileV1",start));
assert.ok(start>=0&&end>start);
const section=source.slice(start,end+2).replace("export async function openPickedFileV1","async function openPickedFileV1");
const code=new Bun.Transpiler({loader:"ts"}).transformSync(section);
class FileOpenSizeRefusalV1 extends Error {}
const run=new Function("FileOpenSizeRefusalV1","isDocumentArchiveCapacityRefusalV1","isUnreadableFileRefusalV1","DOCUMENT_ARCHIVE_MAXIMUM_BYTES",code+"\nreturn openPickedFileV1;")(FileOpenSizeRefusalV1,()=>false,()=>false,2);
for(const scenario of ["track","finish","normal"]){
 let claimed=false, attempts=0;const notices:string[]=[], reports:string[]=[];
 const port={
  select:async()=>({name:"ordinary.pdf"}),claim:()=>{if(claimed)return false;claimed=true;attempts++;return true;},release:()=>{claimed=false;},
  track:()=>{if(scenario==="track"&&attempts===1)throw Error("task observer failed");return {signal:new AbortController().signal,finish:()=>{if(scenario==="finish"&&attempts===1)throw Error("task observer failed");}};},
  route:async()=>({kind:"refused",reason:"unsupported"}),resolveOwner:async()=>null,importInto:async()=>0,commit:()=>false,destroy:async()=>{},report:(m:string)=>reports.push(m),notify:(x:any)=>notices.push(x.kind)
 };
 await run(port);
 assert.equal(claimed,false,scenario+" release");
 await run(port);
 assert.equal(claimed,false,scenario+" retry release");
 assert.equal(attempts,2,scenario+" retry admitted");
 assert.deepEqual(notices,scenario==="track"?["failed","refused"]:["refused","refused"],scenario+" outcomes");
 if(scenario!=="normal")assert.ok(reports.length>0,scenario+" report");
}
for(const scenario of ["cancelled","commit-failed","opened"]){
 let claimed=false,finished=0,destroyed=0;const notices:string[]=[];const abort=new AbortController();
 const port={
  select:async()=>({name:"ordinary.pdf"}),claim:()=>{claimed=true;return true;},release:()=>{claimed=false;},
  track:()=>({signal:abort.signal,finish:()=>finished++}),
  route:async()=>{if(scenario==="cancelled"){abort.abort();throw abort.signal.reason}return {kind:"routed"};},
  resolveOwner:async()=>({}),importInto:async()=>1,commit:()=>scenario==="opened",
  destroy:async()=>{destroyed++},report:()=>{},notify:(x:any)=>notices.push(x.kind)
 };
 await run(port);
 assert.equal(claimed,false,scenario);
 assert.equal(finished,1,scenario);
 assert.equal(destroyed,Number(scenario==="commit-failed"),scenario);
 assert.deepEqual(notices,[scenario==="commit-failed"?"failed":scenario],scenario);
}
console.log("actual extracted picked-file flow: task exceptions release claim and allow retry");
