/** 📦 Qualifies the R352 app using the full original file inventory and the two exact corrected files. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {basename,relative,resolve} from "node:path";
import {browserSuiteFiles,browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [candidateDirectory,browserRun,workerRun,checkout,installed]=process.argv.slice(2);
for(const run of [browserRun,workerRun])assert.match(run??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
const root=import.meta.dirname,output=resolve(root,"🗑️generated"),candidate=resolve(candidateDirectory!);
const correction=JSON.parse(await readFile(resolve(output,"ifc-r352-case-correction.json"),"utf8"));
assert.equal(correction.version,1);
assert.deepEqual(correction.slices,["12/14","13/14"]);
assert.deepEqual(correction.files.map((file:{name:string})=>file.name),["ifc-r336-browser.test.ts","ifc2x3-wall-depth-worker.test.ts"]);
assert.equal(browserSuiteFiles.length,393);
assert.equal(await browserSuiteFingerprint(),correction.corrected);
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
for(const file of correction.files){
  assert.equal(hash(await readFile(resolve(root,file.name))),file.after);
  assert.equal(hash(await readFile(resolve(output,"r352-original-"+file.name))),file.before);
}
const ordinaryPlan=await readFile(resolve(output,"ifc-standalone-r352-plan.json"));
assert.equal(hash(ordinaryPlan),"fd501f03ebb310b07915b2862b1d0f892ca73eddd557d20a461bc594a7b98e43");
for(const file of JSON.parse(ordinaryPlan.toString("utf8")).files){
  const bytes=await readFile(resolve(file.file));
  assert.equal(bytes.length,file.bytes,file.file);
  assert.equal(hash(bytes),file.after,file.file);
}
const expected=await inspectStandaloneIfcPages(candidate);
assert.equal(expected.sha256,correction.pin);

const runDirectory=(id:string)=>resolve(".cache/f/runs",id);
const state=async(id:string)=>JSON.parse(await readFile(resolve(runDirectory(id),"run.json"),"utf8"));
const readLog=(id:string)=>readFile(resolve(runDirectory(id),"output.log"),"utf8");
const first=await state(correction.run);
assert.equal(first.state,"failed");
assert.equal(first.exitCode,1);
const old=await readLog(correction.run);
const handoff=old.split("\n").findLast(line=>line.startsWith('{"candidate":')&&line.includes('"outcomes":'));
assert.ok(handoff);
const prior=JSON.parse(handoff);
assert.equal(prior.candidate,candidate);
assert.equal(prior.manifestSha256,correction.pin);
assert.equal(prior.caseManifest,correction.original);
assert.deepEqual(prior.outcomes,[...Array(12).fill(0),1,1]);
const segments=old.split(/(?=^bun test v)/mu).filter(text=>text.startsWith("bun test v"));
assert.equal(segments.length,14);
const focused=[
 {run:browserRun!,assertions:49,diagnostic:"error: expect(received).toBe(expected)",failed:"owner decimal grammar and exact authored lexemes remain available"},
 {run:workerRun!,assertions:11,diagnostic:"error: evaluate: Error: wall inspection",failed:"worker stages exact authored depth and reverses the shared export"},
];
const total={files:0,cases:0,assertions:0,withheldAssertions:0};
for(let index=0;index<segments.length;index++){
  const fresh=index>=12,start=Math.floor(index*browserSuiteFiles.length/14),end=Math.floor((index+1)*browserSuiteFiles.length/14);
  const files=browserSuiteFiles.slice(start,end),headings=files.map(file=>relative(process.cwd(),file)+":");
  const part=segments[index]!,slice=index+"/14";
  if(!fresh){
    const receiptLine=part.split("\n").find(line=>line.startsWith('{"slice":"'+slice+'"'));
    assert.ok(receiptLine);
    const receipt=JSON.parse(receiptLine);
    assert.equal(receipt.candidate,candidate);
    assert.equal(receipt.manifestSha256,correction.pin);
    assert.equal(receipt.caseManifest,correction.original);
    assert.deepEqual(receipt.cases,files.map(file=>basename(file)));
    for(const changed of correction.files)assert.ok(!receipt.cases.includes(changed.name));
    const evidence=parseFileEvidence(part,headings);
    total.cases+=evidence.pass;total.assertions+=evidence.assertions;
  }else{
    const target=correction.files[index-12].name,witness=focused[index-12]!;
    const path=resolve(root,target),heading=relative(process.cwd(),path)+":";
    assert.ok(headings.includes(heading));
    let current="",expectedDiagnostic=0;
    const sanitized=part.split("\n").filter(line=>{
      if(headings.includes(line))current=line;
      if(line!==witness.diagnostic)return true;
      assert.equal(current,heading);
      expectedDiagnostic++;
      return false;
    }).join("\n");
    assert.equal(expectedDiagnostic,1);
    const evidence=parseFileEvidence(sanitized,headings,heading);
    const changed=evidence.files.get(heading)!;
    assert.deepEqual(changed.failures,[witness.failed]);
    assert.equal(evidence.fail,1);
    const status=await state(witness.run);
    assert.equal(status.state,"finished");
    assert.equal(status.exitCode,0);
    assert.ok(status.command.includes("bun -- test"),status.command);
    const next=parseFileEvidence(await readLog(witness.run),[heading]);
    assert.equal(next.fail,0);
    assert.equal(next.assertions,witness.assertions);
    assert.deepEqual([...next.files.get(heading)!.names].sort(),[...changed.names].sort());
    total.cases+=evidence.pass-changed.pass+next.pass;
    total.assertions+=next.assertions;
    total.withheldAssertions+=evidence.assertions;
  }
  total.files+=headings.length;
}
assert.equal(total.files,browserSuiteFiles.length);
assert.equal(await browserSuiteFingerprint(),correction.corrected);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,correction.pin);
const qualification={pin:expected.sha256,candidate,caseManifest:correction.corrected,qualified:total,original:correction.run,changedRuns:[browserRun,workerRun]};
if(!checkout){console.log(JSON.stringify(qualification));}
else{
  assert.match(installed??"",/^[0-9a-f]{64}$/u);
  await readPinnedStandaloneIfcSite(checkout,installed!);
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",resolve(root,"ifc-poc-stage.ts"),candidate,checkout,installed!,expected.sha256],
    {stdin:"inherit",stdout:"inherit",stderr:"inherit"});
  assert.equal(await child.exited,0);
  const physical=await readPinnedStandaloneIfcSite(checkout,expected.sha256);
  assert.equal(physical.size,expected.files.length);
  console.log(JSON.stringify({physical:resolve(checkout),...qualification,bytes:expected.bytes,assets:physical.size}));
}
