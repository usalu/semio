/** 📦 Qualifies and stages R352 after two exact replacement slices pass. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {basename,relative,resolve} from "node:path";
import {browserSuiteFiles,browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [replacement,candidateDirectory,checkout,installed]=process.argv.slice(2);
assert.match(replacement??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
assert.match(installed??"",/^[0-9a-f]{64}$/u);
const root=import.meta.dirname,output=resolve(root,"🗑️generated"),candidate=resolve(candidateDirectory!);
const correction=JSON.parse(await readFile(resolve(output,"ifc-r352-case-correction.json"),"utf8"));
assert.equal(correction.version,1);
assert.deepEqual(correction.slices,["12/14","13/14"]);
assert.deepEqual(correction.files.map((file:{name:string})=>file.name),["ifc-r336-browser.test.ts","ifc2x3-wall-depth-worker.test.ts"]);
assert.equal(browserSuiteFiles.length,393);
assert.equal(await browserSuiteFingerprint(),correction.corrected);
const digest=(bytes:Buffer)=>createHash("sha256").update(bytes).digest("hex");
for(const file of correction.files){
  assert.equal(digest(await readFile(resolve(root,file.name))),file.after);
  assert.equal(digest(await readFile(resolve(output,"r352-original-"+file.name))),file.before);
}
const runs=(id:string)=>resolve(".cache/f/runs",id);
const state=async(id:string)=>JSON.parse(await readFile(resolve(runs(id),"run.json"),"utf8"));
const readLog=(id:string)=>readFile(resolve(runs(id),"output.log"),"utf8");
const first=await state(correction.run);
assert.equal(first.state,"failed");
assert.equal(first.exitCode,1);

const started=performance.now();
for(;;){
  const next=await state(replacement!);
  assert.equal(next.id,replacement);
  if(next.state!=="running"){
    assert.equal(next.state,"finished");
    assert.equal(next.exitCode,0);
    break;
  }
  assert.ok(performance.now()-started<1800000,"The replacement slices are still in progress");
  await Bun.sleep(8000);
}

const old=await readLog(correction.run),fixed=await readLog(replacement!);
const segments=(log:string)=>log.split(/(?=^bun test v)/mu).filter(text=>text.startsWith("bun test v"));
const original=segments(old),repaired=segments(fixed);
assert.equal(original.length,14);
assert.equal(repaired.length,2);
const total={files:0,cases:0,assertions:0};
for(let index=0;index<14;index++){
  const fresh=index>=12,part=fresh?repaired[index-12]!:original[index]!,slice=index+"/14";
  const receiptLine=part.split("\n").find(line=>line.startsWith('{"slice":"'+slice+'"'));
  assert.ok(receiptLine,"Missing passing slice "+slice);
  const receipt=JSON.parse(receiptLine),start=Math.floor(index*browserSuiteFiles.length/14),end=Math.floor((index+1)*browserSuiteFiles.length/14);
  const files=browserSuiteFiles.slice(start,end);
  assert.equal(receipt.candidate,candidate);
  assert.equal(receipt.manifestSha256,correction.pin);
  assert.equal(receipt.caseManifest,fresh?correction.corrected:correction.original);
  assert.deepEqual(receipt.cases,files.map(file=>basename(file)));
  if(!fresh)for(const changed of correction.files)assert.ok(!receipt.cases.includes(changed.name));
  const evidence=parseFileEvidence(part,files.map(file=>relative(process.cwd(),file)+":"));
  assert.equal(evidence.fail,0);
  total.files+=files.length;total.cases+=evidence.pass;total.assertions+=evidence.assertions;
}
assert.equal(total.files,browserSuiteFiles.length);
assert.equal(await browserSuiteFingerprint(),correction.corrected);
const expected=await inspectStandaloneIfcPages(candidate);
assert.equal(expected.sha256,correction.pin);
await readPinnedStandaloneIfcSite(checkout!,installed!);
const child=Bun.spawn(["repo","tools","exec","--light","bun","--",resolve(root,"ifc-poc-stage.ts"),candidate,checkout!,installed!,correction.pin],
  {stdin:"inherit",stdout:"inherit",stderr:"inherit"});
assert.equal(await child.exited,0);
const physical=await readPinnedStandaloneIfcSite(checkout!,correction.pin);
assert.equal(physical.size,expected.files.length);
console.log(JSON.stringify({physical:resolve(checkout!),pin:correction.pin,bytes:expected.bytes,assets:physical.size,qualified:total}));
