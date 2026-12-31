/** ⏱️ Measures the composed bounded point path and verifies the unchanged STEP admission limit. */
import assert from "node:assert/strict";
import {dirname, resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {updates} from "./ifc-standalone-r347-portable.ts";
import {scanLargeRailSource as baseline} from "./ifc4-rail-large-narrow-scan.ts";
import {buildRailLargeFixture} from "./ifc4-rail-large-fixture.ts";
import {buildRailSiblingFixture} from "./ifc4-rail-large-sibling-fixture.ts";
import cases from "./IFC4-RAIL-POINT-SCAN-CASES.json";

const workspace=process.cwd(),generated=resolve(import.meta.dirname,"🗑️generated");
const reader=resolve(workspace,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any","🚪️io/step-reader.ts");
const scanner=resolve(workspace,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any","🚪️io/wall-large-source.ts");
const emittedReader=resolve(generated,"point-scan-reader.ts"),emittedScan=resolve(generated,"point-scan-scanner.ts");
const imports=/^(import[^\n]*? from )"([.][^"]+)";/gmu;
function relocate(file:string,target:string):Promise<number>{
  const source=updates.get(file);
  assert.ok(source);
  return Bun.write(target,source.replace(imports,(_line,prefix,specifier)=>{
    const resolved=resolve(dirname(file),specifier);
    return prefix+JSON.stringify(resolved===reader?emittedReader:resolved)+";";
  }));
}
await relocate(reader,emittedReader);
await relocate(scanner,emittedScan);
const {scanLargeRailSource:point}=await import(pathToFileURL(emittedScan).href) as {scanLargeRailSource:typeof baseline};
const variants={baseline,point};
const control=()=>({signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
const samples=[];
for(const fixture of [buildRailLargeFixture,buildRailSiblingFixture]){
  const {before,after}=await fixture();
  for(const raw of [before,after]){
    const first=await baseline(raw,219n,control());
    const next=await point(raw,219n,control());
    assert.deepEqual(next,first);
  }
  const compact="#"+cases.unrelatedPoint+"=IFCCARTESIANPOINT((0.,0.,0.));";
  assert.ok(before.includes(compact));
  const noncompact=(zeros:number)=>before.replace(compact,compact.replace("0.","0".repeat(zeros)+"."));
  const fallback=noncompact(cases.admittedLeadingZeroes);
  assert.deepEqual(await point(fallback,219n,control()),await baseline(fallback,219n,control()));
  const refused=noncompact(cases.overlongLeadingZeroes);
  for(const method of [baseline,point])
    await assert.rejects(method(refused,219n,control()),/Numeric token exceeds admitted code units/u);
  const elapsed={baseline:[] as number[],point:[] as number[]};
  const order=["baseline","point","point","baseline","baseline","point","point","baseline"] as const;
  for(const name of order){
    const start=performance.now();
    const result=await variants[name](before,219n,control());
    elapsed[name].push(Math.round((performance.now()-start)*100)/100);
    assert.ok(result.records.has(214n));
  }
  samples.push({bytes:new TextEncoder().encode(before).length,elapsed});
}
console.log(JSON.stringify({topologyAndOffsetsUnchanged:true,noncompactFallback:true,numericLimitRetained:true,samples}));
