/** 🚦 Stages the fully qualified integrated IFC release with durable source and Pages journals. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,open,readFile,realpath,rename,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {integratedIfcPreview} from "./ifc-r378-integrated-preview.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {invoke,readLog,readRun} from "./ifc-r372-recovery-sidecar.ts";
import {integratedCandidate,integratedNormal,integratedPin,integratedPlan,parseIntegratedReleaseEvidence} from "./ifc-integrated-release-evidence.ts";
import {parseCorrectedReleaseEvidence} from "./ifc-r379-corrected-evidence.ts";
import {inspectIfcSourceJournal,prepareIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const work=resolve("."),root=import.meta.dirname,generated=resolve(root,"🗑️generated"),journal=join(generated,"r379-publish");
const checkout=resolve("../ifc.semio-tech.com"),priorPin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const priorSource="c753d0b2859111f3141fffcb81ebaffd65318c51ed371a25d8246bd8befe1cb4",priorRun="20270101T053629955Z-64930-drocb2";
const sourcePath=join(journal,"source"),pagesPath=join(journal,"pages"),metaPath=join(journal,"release.json");
const command="ifc-r379-release --publish";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const exists=(path:string)=>lstat(path).catch(error=>{if(error.code!=="ENOENT")throw error;});
const regular=async(path:string)=>{
 assert.ok((await lstat(path)).isFile()&&await realpath(path)===path);
 return readFile(path);
};
const codeFiles=["ifc-r379-release.ts","ifc-integrated-release-evidence.ts","ifc-integrated-physical-test-binding.ts",
 "ifc-prepared-release.ts","ifc-prepared-release-owner.ts","ifc-source-stage-journal.ts","ifc-pages-stage-journal.ts",
 "ifc-certified-type-app-browser.test.ts","ifc-texture-pn-browser.test.ts","ifc-r379-corrected-evidence.ts",
 "ifc-r379-texture-slice.ts","ifc-integrated-texture-correction.test.ts",
 "ifc-r379-owned-texture-proof.ts","ifc-r379-solid-replacement-proof.ts"];
async function implementation(){
 const entries=await Promise.all(codeFiles.map(async file=>file+" "+digest(await regular(join(root,file)))));
 return digest(entries.join("\n")+"\n");
}
async function registryNow(){
 const call=Bun.spawn(["repo","tools","exec","--light","bun","--",join(root,"ifc-integrated-browser-sweep.ts"),"--registry"],{stdout:"pipe",stderr:"pipe"});
 const [output,error,exit]=await Promise.all([new Response(call.stdout).text(),new Response(call.stderr).text(),call.exited]);
 assert.equal(exit,0,error);
 const matches=output.split("\n").filter(line=>line.startsWith('{"registry":'));
 assert.equal(matches.length,1);
 const result=JSON.parse(matches[0]!);
 assert.equal(result.plan,integratedPlan);
 assert.equal(result.package,integratedPin);
 return result.registry as string;
}
const [mode,qualification,registry,expectedCode,correction]=Bun.argv.slice(2);
assert.ok(mode==="--fingerprint"||mode==="--preflight"||mode==="--publish");
const code=await implementation();
if(mode==="--fingerprint"){console.log(JSON.stringify({implementation:code}));process.exit(0);}
assert.equal(code,expectedCode);
assert.ok(qualification&&registry);
assert.equal(await registryNow(),registry);
const receipt=await readRun(qualification),log=await readLog(qualification);
const qualified=correction
 ? await parseCorrectedReleaseEvidence(receipt,log,registry,await readRun(correction),await readLog(correction))
 : parseIntegratedReleaseEvidence(receipt,log,registry);
assert.equal((await inspectStandaloneIfcPages(integratedNormal)).sha256,integratedPin);
assert.equal((await readPinnedStandaloneIfcSite(integratedCandidate,integratedPin)).size,10);
const prior=await readRun(priorRun);
assert.equal(prior.state,"finished");assert.equal(prior.exitCode,0);
const previousBytes=await regular(join(generated,"r373-publish/source/source.json"));
assert.equal(digest(previousBytes),priorSource);
const previousRows=(JSON.parse(previousBytes.toString("utf8")) as {plan:{files:{file:string;after:string}[]}}).plan.files;
const releaseIdentity={version:1,qualification,...(correction?{correction}:{}),registry,plan:integratedPlan,implementation:code,checkout};
const scope=digest(JSON.stringify(releaseIdentity));
const sourceAuthority=(receipt:string)=>({root:work,journal:sourcePath,pin:integratedPlan,receipt});
const pagesAuthority=(pin:string)=>({checkout,journal:pagesPath,pin});

async function validateSources(receipt:string){
 const rows=await inspectIfcSourceJournal(sourceAuthority(receipt));
 assert.equal(rows.length,10);
 const captured=new Map(rows.map(row=>[row.target,row.prior]));
 for(const file of previousRows){
  const path=resolve(file.file),preimage=captured.has(path)?captured.get(path):readR372Ordinary(path);
  assert.ok(preimage!==undefined);
  assert.equal(digest(preimage),file.after,path);
 }
}
async function currentPredecessor(){
 await readPinnedStandaloneIfcSite(checkout,priorPin);
 const {updates,plan}=await integratedIfcPreview();
 const definition={version:1,scope:"ifc-standalone-integrated-preview",files:plan};
 assert.equal(digest(JSON.stringify(definition,null,2)+"\n"),integratedPlan);
 return {definition,updates};
}
if(mode==="--preflight"){
 assert.equal(await exists(journal),undefined);
 await currentPredecessor();
 console.log(JSON.stringify({preflight:true,qualified,scope,implementation:code}));process.exit(0);
}
const owner=process.env.SEMIO_RUN_ID??"",runs=resolve(".cache/f/runs");
assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,owner));
const verifyOwner=async()=>{
 const active=await readRun(owner);
 assert.ok(active.state==="running"&&active.command.includes(command));
 assert.equal(await implementation(),code);
};
await verifyOwner();
try{await mkdir(journal);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
assert.equal(await realpath(journal),journal);
const epoch=await claimIfcReleaseOwner({directory:journal,scope,owner,command,readRun});
assert.ok(epoch,"A concurrent publisher owns the release epoch");
let savedSource:string,savedPages:string;
if(await exists(metaPath)){
 const meta=JSON.parse((await regular(metaPath)).toString("utf8"));
 assert.deepEqual(meta,{...releaseIdentity,scope,source:meta.source,pages:meta.pages});
 savedSource=meta.source;savedPages=meta.pages;
 assert.equal(digest(await regular(join(sourcePath,"source.json"))),savedSource);
 assert.equal(digest(await regular(join(pagesPath,"ready.json"))),savedPages);
}else{
 const {definition,updates}=await currentPredecessor();
 if(await exists(sourcePath))savedSource=digest(await regular(join(sourcePath,"source.json")));
 else savedSource=(await prepareIfcSourceJournal({root:work,journal:sourcePath,pin:integratedPlan,plan:definition,readNext:file=>updates.get(resolve(file))!})).receipt;
 await validateSources(savedSource);
 if(await exists(pagesPath))savedPages=digest(await regular(join(pagesPath,"ready.json")));
 else{
  const temp=await mkdtemp(join(journal,"pages-new-"));
  try{
   const prepared=await preparePagesJournal({checkout,journal:join(temp,"site"),candidate:integratedCandidate,priorPin,nextPin:integratedPin});
   savedPages=prepared.pin;await rename(prepared.journal,pagesPath);
  }finally{await rm(temp,{recursive:true,force:true});}
 }
 assert.deepEqual(JSON.parse((await regular(join(pagesPath,"ready.json"))).toString("utf8")),{version:1,checkout,priorPin,nextPin:integratedPin});
 await readPinnedStandaloneIfcSite(join(pagesPath,"prior"),priorPin);
 await readPinnedStandaloneIfcSite(join(pagesPath,"next"),integratedPin);
 await verifyOwner();
 const pending=join(journal,"release-"+epoch.index),handle=await open(pending,"wx",0o600);
 try{await handle.writeFile(JSON.stringify({...releaseIdentity,scope,source:savedSource,pages:savedPages})+"\n");await handle.sync();}finally{await handle.close();}
 await rename(pending,metaPath);
 if(process.platform!=="win32"){
  const folder=await open(journal,"r");
  try{await folder.sync();}finally{await folder.close();}
 }
}
const verify=async()=>{await verifyOwner();await validateSources(savedSource);};
await verify();
console.log(JSON.stringify({prepared:true,scope,epoch:epoch.index,source:savedSource,pages:savedPages}));
const published=await publishIfcPreparedRelease({
 source:sourceAuthority(savedSource),pages:pagesAuthority(savedPages),nextPin:integratedPin,verify,
 rebuild:async()=>{
  const scratch=await mkdtemp(join(journal,"ordinary-")),site=join(scratch,"site");
  try{
   await invoke([resolve(dirname(appPath),"build.ts"),site]);
   assert.equal(await registryNow(),registry);
   return (await inspectStandaloneIfcPages(site)).sha256;
  }finally{await rm(scratch,{recursive:true,force:true});}
 },
 checkPhysical:async()=>{
  console.log(JSON.stringify({staged:checkout,pin:integratedPin,qualified,scope,verification:"browser-pending"}));
  const browser=Bun.spawn(["repo","capacity","run","--memory=768","--","repo","tools","exec","--light","bun","--",
   "test","--preload",join(root,"ifc-integrated-physical-test-binding.ts"),
   join(root,"ifc-texture-pn-browser.test.ts"),join(root,"ifc-certified-type-app-browser.test.ts")],
   {env:{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:integratedPin},stdout:"inherit",stderr:"inherit"});
  assert.equal(await browser.exited,0,"The physical Pages browser smoke did not pass");
 },
});
assert.equal(published.assets,10);
console.log(JSON.stringify({physical:checkout,pin:integratedPin,qualified,scope,epoch:epoch.index}));
