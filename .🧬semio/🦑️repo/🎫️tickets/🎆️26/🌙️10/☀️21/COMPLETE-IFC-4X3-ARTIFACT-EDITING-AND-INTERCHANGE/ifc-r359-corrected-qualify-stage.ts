/** 📦 Qualifies R359 with a corrected material regression whole-file receipt. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile,rename,writeFile,mkdir,open} from "node:fs/promises";
import {basename,dirname,relative,resolve} from "node:path";
import {browserSuiteFiles,browserSuiteFingerprint} from "./ifc-browser-suite-evidence.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [run,candidateArgument,checkoutArgument]=process.argv.slice(2);
assert.match(run??"",/^[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+$/u);
assert.ok(candidateArgument&&checkoutArgument);
const candidate=resolve(candidateArgument),checkout=resolve(checkoutArgument),root=import.meta.dirname;
const pin="8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const installed="44a74304db46945c39d1c4c8e522adde8ccc5d532da4c80cfff8224c2aacd717";
const hash=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const plan=await readFile(resolve(root,"🗑️generated/ifc-standalone-r359-plan.json"));
assert.equal(hash(plan),"3ba3f6258ea5434f50b175168e4c50b273ca050e6519a6bd784019a0aa21ae31");
const entries=JSON.parse(plan.toString()).files;
assert.equal(entries.length,1);
const [entry]=entries;
const source=resolve(entry.file),build=resolve(dirname(source),"build.ts");
const checkSource=async (digest:string)=>{
  const bytes=await readFile(source);
  assert.equal(hash(bytes),digest,source);
};
await checkSource(entry.before);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);
assert.equal(browserSuiteFiles.length,401);
const fingerprint=await browserSuiteFingerprint();
const result=resolve(".cache/f/runs",run!);
const start=performance.now();
for(;;){
  const status=JSON.parse(await readFile(resolve(result,"run.json"),"utf8"));
  assert.equal(status.id,run);
  if(status.state!=="running"){
    assert.equal(status.state,"failed","The correction applies only to the independently observed failed sweep");
    assert.equal(status.exitCode,1);
    break;
  }
  assert.ok(performance.now()-start<7200000,"The release sweep is still in progress");
  await Bun.sleep(10000);
}
const log=await readFile(resolve(result,"output.log"),"utf8");
const handoff=log.split("\n").findLast(line=>line.startsWith('{"candidate":')&&line.includes('"outcomes":'));
assert.ok(handoff);
const prior=JSON.parse(handoff);
assert.equal(prior.candidate,candidate);
assert.equal(prior.manifestSha256,pin);
assert.equal(prior.caseManifest,fingerprint);
const expectedOutcomes=Array(14).fill(0);
expectedOutcomes[9]=1;
assert.deepEqual(prior.outcomes,expectedOutcomes);
const name="ifc2x3-material-replace-regression.test.ts";
const path=resolve(root,name),heading=relative(process.cwd(),path)+":";
const outdated="material commit preserves an unrelated unapplied earlier property draft";
const after=await readFile(resolve(root,"🗑️generated/ifc2x3-material-replace-regression-r359.test.ts"));
assert.equal(hash(after),"03fd8503e1571980c830bbf082b594096800faca9eda6d2bececd9f9333d062c");
assert.equal(hash(await readFile(path)),"87f856e1beadb2da2efb2c014523da757b98cc315851389b0963f8471e529305");
const correctedNames: string[]=[];
let originalAssertions=0;
const slices=log.split(/(?=^bun test v)/mu).filter(text=>text.startsWith("bun test v"));
assert.equal(slices.length,14);
const qualified={files:0,cases:0,assertions:0};
for(const [index,text] of slices.entries()){
  const slice=index+"/14",first=Math.floor(index*browserSuiteFiles.length/14),last=Math.floor((index+1)*browserSuiteFiles.length/14);
  const files=browserSuiteFiles.slice(first,last);
  if(index===9){
    assert.ok(files.includes(path));
    const evidence=parseFileEvidence(text,files.map(file=>relative(process.cwd(),file)+":"),heading);
    assert.equal(evidence.fail,1);
    const changed=evidence.files.get(heading)!;
    assert.deepEqual(changed.failures,[outdated]);
    assert.match(text,/^TimeoutError: click: Timeout 10000ms exceeded\.$/mu);
    assert.match(text,/locator resolved to <button disabled type="submit" id="property-apply">/u);
    correctedNames.push(...changed.names);
    originalAssertions=evidence.assertions;
    qualified.files+=files.length;
    qualified.cases+=evidence.pass-changed.pass;
    continue;
  }
  const found=text.split("\n").find(line=>line.startsWith('{"slice":"'+slice+'"'));
  assert.ok(found,slice);
  const receipt=JSON.parse(found);
  assert.equal(receipt.candidate,candidate);
  assert.equal(receipt.manifestSha256,pin);
  assert.equal(receipt.caseManifest,fingerprint);
  assert.deepEqual(receipt.cases,files.map(file=>basename(file)));
  const evidence=parseFileEvidence(text,files.map(file=>relative(process.cwd(),file)+":"));
  assert.equal(evidence.fail,0);
  qualified.files+=files.length;qualified.cases+=evidence.pass;qualified.assertions+=evidence.assertions;
}
assert.equal(qualified.files,browserSuiteFiles.length);
assert.equal(await browserSuiteFingerprint(),fingerprint);
await checkSource(entry.before);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);
const baseline=resolve(".cache/f/runs/20261231T161509538Z-3625-eobtpx/run.json");
const previous=JSON.parse(await readFile(baseline,"utf8"));
assert.ok(previous.state==="finished"||previous.state==="failed","Prior ordinary sweep still owns the source cut");
await readPinnedStandaloneIfcSite(checkout,installed);
const evidenceDir=resolve(root,"🗑️generated/r359-corrected-material");
await mkdir(evidenceDir);
const backup=resolve(evidenceDir,"before.ts"),pending=resolve(evidenceDir,"after.ts");
const before=await readFile(path);
assert.equal(hash(before),"87f856e1beadb2da2efb2c014523da757b98cc315851389b0963f8471e529305");
await writeFile(backup,before,{flag:"wx"});
await writeFile(pending,after,{flag:"wx"});
assert.equal(hash(await readFile(path)),hash(before));
await rename(pending,path);
let repairedFingerprint:string;
try{
  repairedFingerprint=await browserSuiteFingerprint();
  assert.notEqual(repairedFingerprint,fingerprint);
  const transcriptFile=resolve(evidenceDir,"focused.log");
  const stream=await open(transcriptFile,"wx");
  let status:number;
  try{
    status=await Bun.spawn(["repo","tools","exec","--light","bun","--","test",path],{
      env:{...process.env,IFC_POC_TEST_DIR:candidate,IFC_POC_TEST_MANIFEST:pin},
      stdin:"inherit",stdout:stream.fd,stderr:stream.fd,
    }).exited;
  }finally{await stream.close();}
  const transcript=await readFile(transcriptFile,"utf8");
  assert.equal(status,0,transcript);
  const fresh=parseFileEvidence(transcript,[heading]);
  assert.equal(fresh.fail,0);
  assert.equal(fresh.assertions,33);
  assert.deepEqual([...fresh.files.get(heading)!.names].sort(),correctedNames.sort());
  assert.equal(await browserSuiteFingerprint(),repairedFingerprint);
  qualified.cases+=fresh.pass;
  qualified.assertions+=fresh.assertions;
}catch(error){
  if(hash(await readFile(path))===hash(after))await rename(backup,path);
  throw error;
}
const invoke=async(...args:string[])=>{
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{stdin:"inherit",stdout:"inherit",stderr:"inherit"});
  assert.equal(await child.exited,0,args[0]);
};
const output=resolve(root,"🗑️generated"),ordinary=resolve(output,"r359-ordinary");
await invoke(resolve(root,"ifc-earlier-property-install.ts"),"ifc-standalone-r359-plan.json",hash(plan),"ifc-standalone-r359-portable.ts","--apply");
await checkSource(entry.after);
await invoke(build,ordinary);
assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256,pin);
await invoke(resolve(root,"ifc-poc-stage.ts"),ordinary,checkout,installed,pin);
const site=await readPinnedStandaloneIfcSite(checkout,pin);
assert.equal(site.size,10);
await invoke(resolve(root,"ifc4-inch-keyboard-webkit-run.ts"),checkout,pin,resolve(output,"ifc-webkit-download-host"),
  resolve(output,"wk-r359-physical-inch-proof.json"),resolve(output,"wk-r359-physical-inch-native.ifc"));
const physical=await readPinnedStandaloneIfcSite(checkout,pin);
assert.equal(physical.size,site.size);
console.log(JSON.stringify({physical:checkout,pin,qualified,files:physical.size,fingerprint:repairedFingerprint,originalFingerprint:fingerprint,withheldAssertions:originalAssertions}));
