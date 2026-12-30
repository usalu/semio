/** 🧪 Runs immutable browser regression slices in separate processes under one managed reservation. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {browserSuiteFingerprint,browserSuiteFiles} from "./ifc-browser-suite-evidence.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const [candidateArgument,expected,countArgument]=process.argv.slice(2);
assert.ok(candidateArgument&&/^[a-f0-9]{64}$/u.test(expected??""));
const count=Number(countArgument);
assert.ok(Number.isInteger(count)&&count>0&&count<=browserSuiteFiles.length);
const candidate=resolve(candidateArgument);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,expected);
const caseManifest=await browserSuiteFingerprint();
const sweep=resolve(import.meta.dirname,"ifc-browser-release-sweep.ts");
const outcomes:number[]=[];
for(let index=0;index<count;index++){
  assert.equal(await browserSuiteFingerprint(),caseManifest);
  const result=Bun.spawn(["repo","tools","exec","--light","bun","--",sweep,candidate,index+"/"+count,expected!],
    {stdin:"inherit",stdout:"inherit",stderr:"inherit",env:process.env});
  const exit=await result.exited;
  outcomes.push(exit);
  if(exit===130||exit===137||exit===143)process.exit(exit);
}
assert.equal(await browserSuiteFingerprint(),caseManifest);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,expected);
console.log(JSON.stringify({candidate,manifestSha256:expected,caseManifest,outcomes}));
process.exitCode=outcomes.some(exit=>exit!==0)?1:0;
