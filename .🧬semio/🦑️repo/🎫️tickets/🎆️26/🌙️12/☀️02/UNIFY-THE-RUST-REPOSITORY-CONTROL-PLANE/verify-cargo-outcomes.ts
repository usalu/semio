import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const base=resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const read=(p:string)=>JSON.parse(readFileSync(p,"utf8"));
const {recordHostOutcomeV1,learnableHostRunV1}=await import(pathToFileURL(resolve(base,"📐️estimates/🟦️.ts")).href);
const policy=read(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).hostCapacity;
const rows=read(resolve(base,"📐️estimates/✍️outcome/🧪️tests/🔣️.json")).filter((r:any)=>r.event.lineage);
for(const {event:e,samples} of rows){
 const valid=e.lineage.every((key:string,i:number)=>i===0?key===e.operation:key.startsWith(e.lineage[i-1]+":"));
 const shouldWrite=e.status==="ok" && learnableHostRunV1(e.status,e) && valid;
 const history=shouldWrite?recordHostOutcomeV1(policy,{version:1,classes:{}},e.lineage,{...e,keepPeak:true}):{classes:{}};
 assert.deepEqual(Object.fromEntries(Object.entries(history.classes).map(([k,v]:[string,any])=>[k,v.samples])),samples);
}
console.log(JSON.stringify({cargoLineageOutcomes:rows.length}));
