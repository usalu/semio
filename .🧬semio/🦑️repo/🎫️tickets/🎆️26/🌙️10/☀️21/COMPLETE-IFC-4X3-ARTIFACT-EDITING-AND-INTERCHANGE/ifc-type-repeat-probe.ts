import assert from "node:assert/strict";
import {resolve} from "node:path";
import {sweptDiskFixture} from "./ifc-straight-swept-disk-fixture.ts";

const disk=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io");
const {parseIfc4x3Step}=await import(resolve(disk,"step.ts"));
const {previewIfc4x3Type}=await import(resolve(disk,"type-preview.ts"));
const count=30000;
const additions=Array.from({length:count},(_,index)=>"#"+(50000+index)+"=IFCCARTESIANPOINT((1.,2.,3.));").join("\n");
const snapshot=await parseIfc4x3Step(sweptDiskFixture(true).replace(/ENDSEC;\s*END-ISO-10303-21;/,additions+"\nENDSEC;\nEND-ISO-10303-21;"));
const iterations=[];
for(let i=0;i<6;i++) {
  const started=performance.now();
  const outcome=await previewIfc4x3Type(snapshot,4003n);
  assert.equal(outcome.artifact?.length,1);
  iterations.push(performance.now()-started);
}
console.log(JSON.stringify({entities:snapshot.entities.length,samples:iterations,medianWarmMs:iterations.slice(1).sort((a,b)=>a-b)[2]}));
