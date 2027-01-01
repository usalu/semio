/** 📦 Publishes R369 only with authenticated ordinary source and complete regression evidence. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename,dirname,relative,resolve } from "node:path";
import { parseFileEvidence } from "./ifc-file-evidence-parser.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";
import { appPath } from "./ifc-keyboard-snapshot-overlay.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),checkout="/Users/ueli/Documents/ifc.semio-tech.com";
const pin="8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8";
const prior="9b6e2640b1c7fe54c64576928e11d4ead07e86f42af3a5303275331736694dfc";
const planPin="b861c1e7d5c121ae27a3a7964aa36e3b44eda1d19a10824a7b13a945e35e38b1";
const planName="ifc-standalone-r369-plan.json",recipe="ifc-standalone-r369-portable.ts";
const candidate=resolve(generated,"r369-a"),authenticated=resolve(generated,"r369-auth");
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const receiptId=(id:string)=>assert.match(id,/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);

async function receipt(id:string) {
 receiptId(id);
 const body=JSON.parse(await readFile(resolve(".cache/f/runs",id,"run.json"),"utf8"));
 assert.equal(body.id,id);
 return body;
}

async function output(id:string){
 const directory=resolve(".cache/f/runs",id);
 try{return await readFile(resolve(directory,"output.log"),"utf8");}
 catch(error){
  if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;
  return Buffer.from(Bun.gunzipSync(await readFile(resolve(directory,"output.log.gz")))).toString("utf8");
 }
}

async function check(id:string,...witnesses:string[]){
 const result=await receipt(id);
 assert.equal(result.state,"finished",id);assert.equal(result.exitCode,0,id);
 const log=await output(id);
 for(const witness of witnesses)assert.ok(log.includes(witness),id+" missing witness");
}

async function invoke(args:string[],env=process.env){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{stdin:"inherit",stdout:"inherit",stderr:"inherit",env});
 assert.equal(await child.exited,0,args[0]);
}

const planBytes=await readFile(resolve(generated,planName));
assert.equal(digest(planBytes),planPin);
const plan=JSON.parse(planBytes.toString("utf8"));
assert.equal(plan.version,1);assert.equal(plan.files.length,20);
assert.equal(plan.files.filter((row:{before:string|null;after:string})=>row.before!==row.after).length,8);
assert.equal((await inspectStandaloneIfcPages(candidate)).sha256,pin);
await readPinnedStandaloneIfcSite(authenticated,pin);
await readPinnedStandaloneIfcSite(checkout,prior);
await check("20261231T183942448Z-10698-m893yg",prior,'"files":404');
await check("20261231T185901328Z-93385-zt30ql",'"strict":true');
await check("20261231T190324540Z-4101-8dtgl3",pin,'"verifiedPreimages":20');
await check("20261231T190142016Z-145-6twhww","16 expect() calls");
await check("20261231T190154645Z-581-e67eze","17 expect() calls");
await check("20261231T190332577Z-4350-ipq9go",pin,'"nativeDownload":true');
await check("20261231T190352249Z-5063-bxv7ph",pin,'"profileVerified":true','"staleReadOnly":true');
const installer=resolve(root,"ifc-earlier-property-install.ts");
await invoke([installer,planName,planPin,recipe]);
const [run,registry,replacementRun,replacementRegistry,resumeRun,mode]=Bun.argv.slice(2);
if(run==="--preflight"){
 assert.equal(registry,undefined);
 console.log(JSON.stringify({preflight:true,pin,plan:planPin,prior}));
} else {
 assert.equal(mode,"--apply");
 receiptId(run!);receiptId(replacementRun!);receiptId(resumeRun!);
 assert.equal(run,"20261231T190519566Z-8819-43ikvi");
 assert.equal(registry,"64b887563fedc189e73e97cb75efdd4d7f044bab68f94c53fb7083fe533345de");
 assert.equal(replacementRun,"20261231T190916391Z-18864-0fbabp");
 assert.equal(replacementRegistry,"07e65e00db65eb341b0095a62a4f57fc56c61a0f40f9fbcd17258206939261a7");
 assert.equal(resumeRun,"20261231T191100939Z-23095-1jm7a1");
 const resumePath=resolve(root,"ifc-r369-browser-resume.ts"),resumePin="66da0d0d5f8c980e11a6eec4f349f05fef4a7bcdf7dfe0853c96ce6b12861cf5";
 assert.equal(digest(await readFile(resumePath)),resumePin);
 const {r369ResumeFrom}=await import("./ifc-r369-browser-resume.ts");
 assert.equal(r369ResumeFrom,4);
 const {r369BrowserFiles,r369BrowserFingerprint,r369BrowserSlices}=await import("./ifc-r369-browser-sweep.ts");
 const {r369DiagnosticsSlice,r369DiagnosticsFingerprint}=await import("./ifc-r369-diagnostics-slice.ts");
 assert.equal(r369BrowserFiles.length,406);assert.equal(r369BrowserSlices.length,16);
 assert.equal(await r369BrowserFingerprint(),registry);
 assert.equal(await r369DiagnosticsFingerprint(),replacementRegistry);
 const deadline=performance.now()+10_800_000;
 async function wait(id:string,expected:number){
  for(;;){
   const progress=await receipt(id);
   if(progress.state!=="running"){
    assert.equal(progress.state,"finished");assert.equal(progress.exitCode,expected);
    return;
   }
   assert.ok(performance.now()<deadline,"Qualified R369 sweep has not completed");
   await Bun.sleep(15_000);
  }
 }
 assert.equal((await receipt(run!)).state,"abandoned");
 await Promise.all([wait(resumeRun!,0),wait(replacementRun!,0)]);
 const [log,resumed]=await Promise.all([output(run!),output(resumeRun!)]);
 const final=resumed.split("\n").findLast(line=>line.startsWith('{"candidate":'));
 assert.ok(final);
 assert.deepEqual(JSON.parse(final),{candidate,manifestSha256:pin,caseManifest:registry,from:r369ResumeFrom,outcomes:Array(16-r369ResumeFrom).fill(0)});
 const split=(content:string)=>content.split(/(?=^bun test v)/mu).filter(text=>text.startsWith("bun test v"));
 assert.equal(log.split("\n").filter(line=>line.startsWith('{"slice":')).length,r369ResumeFrom);
 const retained=split(log).slice(0,r369ResumeFrom),suffix=split(resumed);
 assert.equal(retained.length,r369ResumeFrom);assert.equal(suffix.length,16-r369ResumeFrom);
 const slices=[...retained,...suffix];
 const amended=split(await output(replacementRun!));
 assert.equal(amended.length,1);
 function sliceEvidence(result:string,files:readonly string[],index:number,expectedFingerprint:string,exit:number,failureFile?:string){
  const slice=index+"/16";
  const row=result.split("\n").find(line=>line.startsWith('{"slice":"'+slice+'"'));
  assert.ok(row,slice);
  assert.deepEqual(JSON.parse(row),{slice,candidate:index===15?authenticated:candidate,manifestSha256:pin,caseManifest:expectedFingerprint,cases:files.map(file=>basename(file)),exit});
  return parseFileEvidence(result,files.map(file=>relative(process.cwd(),file)+":"),failureFile);
 }
 const oldFiles=r369BrowserSlices[0]!,oldPath=relative(process.cwd(),resolve(root,"ifc-diagnostics-browser.test.ts"))+":";
 const newPath=relative(process.cwd(),resolve(root,"ifc-r369-diagnostics-browser.test.ts"))+":";
 const old=sliceEvidence(slices[0]!,oldFiles,0,registry,1,oldPath);
 assert.equal(old.fail,1);
 assert.deepEqual(old.files.get(oldPath)?.failures,["the viewport explains a real unsupported texture with its IFC identities"]);
 assert.match(slices[0]!,/TimeoutError: textContent:[^\n]+\nCall log:[\s\S]*?texture[.]transform-unsupported/u);
 const corrected=sliceEvidence(amended[0]!,r369DiagnosticsSlice,0,replacementRegistry!,0);
 assert.equal(corrected.fail,0);
 assert.equal(corrected.pass,old.pass+2);
 for(const [file,outcome] of old.files){
  const next=corrected.files.get(file===oldPath?newPath:file);
  assert.ok(next,file);
  if(file===oldPath)assert.deepEqual(next.names,[
   "the viewport explains a noncanonical texture transform with its IFC identities",
   "the supported repeating texture transform opens without the unsupported diagnostic and exports exactly",
  ]);
  else assert.deepEqual(next.names,outcome.names,file);
 }
 const qualified={files:r369DiagnosticsSlice.length,cases:corrected.pass,assertions:corrected.assertions};
 for(let index=1;index<slices.length;index++){
  const files=r369BrowserSlices[index]!;
  const evidence=sliceEvidence(slices[index]!,files,index,registry,0);
  assert.equal(evidence.fail,0);
  qualified.files+=files.length;qualified.cases+=evidence.pass;qualified.assertions+=evidence.assertions;
 }
 assert.equal(qualified.files,406);
 assert.equal(await r369BrowserFingerprint(),registry);
 assert.equal(await r369DiagnosticsFingerprint(),replacementRegistry);
 assert.equal(digest(await readFile(resumePath)),resumePin);
 assert.equal(digest(await readFile(resolve(generated,planName))),planPin);
 await readPinnedStandaloneIfcSite(checkout,prior);
 await readPinnedStandaloneIfcSite(authenticated,pin);
 await invoke([installer,planName,planPin,recipe,"--apply"]);
 for(const entry of plan.files)assert.equal(digest(await readFile(resolve(entry.file))),entry.after,entry.file);
 const ordinary=resolve(generated,"r369-ordinary");
 await invoke([resolve(dirname(appPath),"build.ts"),ordinary]);
 assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256,pin);
 await invoke([resolve(root,"ifc-poc-stage.ts"),ordinary,checkout,prior,pin]);
 await invoke([resolve(root,"ifc-held-label-webkit-run.ts"),checkout,pin,resolve(generated,"ifc-webkit-download-host"),
  resolve(generated,"wk-r369-physical-held-label.json"),resolve(generated,"wk-r369-physical-held-label.ifc")]);
 await invoke(["test",resolve(root,"ifc-texture-owned-preview-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:pin});
 assert.equal((await readPinnedStandaloneIfcSite(checkout,pin)).size,10);
 console.log(JSON.stringify({physical:checkout,pin,registry,replacementRegistry,qualified}));
}
