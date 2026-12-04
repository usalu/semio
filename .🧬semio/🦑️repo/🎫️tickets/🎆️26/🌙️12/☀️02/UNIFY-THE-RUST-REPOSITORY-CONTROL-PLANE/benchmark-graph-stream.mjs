import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const relative="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/🌊️json-stream/🟨️.mjs";
const subject={projects:Object.fromEntries(Array.from({length:1600},(_,i)=>["project-"+i,{root:"packages/"+i,targets:{check:{inputs:["source","dependencies"],outputs:["check.ok"]}}}]))};
const reference=createHash("sha256").update(JSON.stringify(subject)).digest("hex");
const writers=await Promise.all(process.argv.slice(2).map(async root=>(await import(pathToFileURL(join(root,relative)).href)).writeJsonStreamV1));
const samples=writers.map(()=>[]);
for(let i=0;i<9;i++){
 const order=i%2?[1,0]:[0,1];
 for(const index of order){
  const hash=createHash("sha256"),began=performance.now();
  await writers[index](subject,part=>{hash.update(part);},{indent:0,chunkCharacters:65536});
  samples[index].push(performance.now()-began);
  assert.equal(hash.digest("hex"),reference);
 }
}
console.log(JSON.stringify({projects:1600,medianMs:samples.map(times=>times.sort((a,b)=>a-b)[4])}));
