/** ⏱️ Compares complete strict source scans with and without discarded argument trees. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {scanLargeRailSource as baseline} from "./ifc4-rail-large-narrow-scan.ts";
import {buildRailLargeFixture} from "./ifc4-rail-large-fixture.ts";
import {buildRailSiblingFixture} from "./ifc4-rail-large-sibling-fixture.ts";

const directory=import.meta.dirname;
const input=await Bun.file(resolve(directory,"ifc4-rail-large-narrow-scan.ts")).text();
const before="r.at=from;const e=await r.entity();if(e.id!==id||e.name!==name||e.complex?.length)fail();continue;";
assert.equal(input.split(before).length,2);
const virtual=resolve(directory,"🗑️generated/ifc-wall-fast-scan-probe.ts");
const output='import {skipValidatedStepStatement} from "./ifc4-rail-step-statement-tail.ts";\n'+
  input.replace(before,"await skipValidatedStepStatement(r);continue;").replace("const from=r.at,id=await r.id();","const id=await r.id();");
const relocate=/^(import[^\n]*? from )['"]([.][^'"]+)['"];/gmu;
assert.equal([...output.matchAll(relocate)].length,5);
await Bun.write(virtual,output.replace(relocate,(_line,prefix,specifier)=>prefix+JSON.stringify(resolve(directory,specifier))+";"));
const {scanLargeRailSource:fast}=await import(pathToFileURL(virtual).href) as {scanLargeRailSource:typeof baseline};
const variants={baseline,fast};
const report=[];
for(const fixture of [buildRailLargeFixture,buildRailSiblingFixture]){
  const {before,after}=await fixture();
  for(const raw of [before,after]){
    const results=[];
    for(const method of [baseline,fast]){
      const result=await method(raw,219n,{signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
      results.push(result);
    }
    assert.deepEqual(results[0],results[1]);
  }
  const damaged=before.replace("'Unrelated witness'","'Unrelated witness");
  assert.notEqual(damaged,before);
  for(const method of [baseline,fast]){
    const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
    await assert.rejects(method(damaged,219n,control));
  }
  const samples={baseline:[] as number[],fast:[] as number[]};
  const order=["baseline","fast","fast","baseline","baseline","fast","fast","baseline"] as const;
  for(const name of order){
    const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
    const start=performance.now();
    const result=await variants[name](before,219n,control);
    samples[name].push(Math.round((performance.now()-start)*100)/100);
    assert.ok(result.records.has(214n));
  }
  report.push({bytes:new TextEncoder().encode(before).length,samples});
}
console.log(JSON.stringify({exactTopologyAndOffsets:true,malformedSourceRefused:true,report}));
