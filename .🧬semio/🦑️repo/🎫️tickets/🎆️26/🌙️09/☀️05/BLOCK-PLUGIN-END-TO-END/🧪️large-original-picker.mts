import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive";
const {pickOriginalMedia}=await import(pathToFileURL(process.cwd()+"/"+base+"/original-media-pick.ts").href);
const pack=await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🧪️tests/🧫️fixtures/🧊️mutate-semio-brep/🎒️.pack.semio");
const claim=Buffer.from("forest"),header=Buffer.alloc(13);header.write("SBRP");header.set([1,1,2],4);header.writeUInt16LE(claim.length,7);header.writeUInt32LE(pack.length,9);
const bytes=Buffer.concat([header,claim,pack]);
const file=new File([bytes],"forest.sbrep",{type:"application/octet-stream"});
const loan={operationId:"0000000000000001",generation:"0000000000000002",instanceId:3,documentId:"doc",baseRevision:"ab".repeat(32)};
const request={loan,kind:1,maximumFileBytes:bytes.length};
async function run(stopAtPage){
 const controller=new AbortController(),received=[],phases=[];let active=true,finish=0,progress=[];
 const exchange={current:()=>active,async cross(frame,page,current){phases.push(frame.kind);assert.deepEqual(frame.loan,loan);if(frame.kind==="page"){assert.ok(current());received.push(Buffer.from(page));if(frame.index===stopAtPage)active=false;}}};
 const result=await pickOriginalMedia(request,exchange,async()=>[file],()=>true,selected=>{assert.equal(selected,file);return{signal:controller.signal,progress:(a,b)=>progress.push([a,b]),finish:()=>finish++}});
 return {result,received,phases,finish,progress};
}
const complete=await run(-1);
assert.equal(complete.result,"complete");assert.deepEqual(Buffer.concat(complete.received),bytes);assert.deepEqual(complete.received.map(p=>p.length),[4096,4096,4096,4096,2785]);assert.deepEqual(complete.phases,["begin","page","page","page","page","page","complete"]);assert.equal(complete.finish,1);assert.deepEqual(complete.progress.at(-2),[bytes.length,bytes.length]);assert.deepEqual(complete.progress.at(-1),[0,null]);
const cancelled=await run(1);assert.equal(cancelled.result,"cancelled");assert.deepEqual(cancelled.phases,["begin","page","page","cancel"]);assert.equal(cancelled.finish,1);
console.log("actual original picker sends exact host-selected large carrier and cancels stale loan");
