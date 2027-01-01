/** 🚦 Stages the qualified R387 editor with verified ordinary source and physical Pages custody. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,open,readFile,realpath,rename,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {readRun,readLog,invoke} from "./ifc-r372-recovery-sidecar.ts";
import {readCapturedSolidSources} from "./ifc-r386-captured-sources.ts";
import {r387Candidate,r387Fingerprint,r387Pin,r387Plan,r387Prior} from "./ifc-r387-browser-sweep.ts";
import {parseR387Evidence} from "./ifc-r387-evidence.ts";
import {inspectIfcSourceJournal,prepareIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const work=resolve("."),root=import.meta.dirname,journal=resolve(root,"🗑️generated/r387-publish");
const checkout=resolve("../ifc.semio-tech.com"),priorRun="20270101T070342877Z-56232-lpi6f9";
const sourcePath=join(journal,"source"),pagesPath=join(journal,"pages"),metaPath=join(journal,"release.json");
const command="ifc-r387-release --publish";
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const present=(path:string)=>lstat(path).catch(error=>{if(error.code!=="ENOENT")throw error;});
const regular=async(path:string)=>{
 assert.ok((await lstat(path)).isFile()&&await realpath(path)===path,path);
 return readFile(path);
};
const dependencies=["ifc-r387-release.ts","ifc-r387-evidence.ts","ifc-r387-browser-sweep.ts","ifc-r387-registry-overlay.ts",
 "ifc-r387-physical-binding.ts","ifc-r386-captured-sources.ts","ifc-prepared-release.ts","ifc-prepared-release-owner.ts",
 "ifc-source-stage-journal.ts","ifc-pages-stage-journal.ts","ifc-batched-solid-preview-browser.test.ts","ifc-texture-pn-browser.test.ts"];
const implementation=async()=>hash((await Promise.all(dependencies.map(async file=>file+" "+hash(await regular(join(root,file)))))).join("\n")+"\n");
async function overlay(side:"--after"|"--before",receipt:string){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(root,"ifc-r387-registry-overlay.ts"),side,receipt],{stdout:"pipe",stderr:"pipe"});
 const [output,error,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 assert.equal(exit,0,error);
 const markers=output.split("\n").filter(line=>line.startsWith('{"registry":'));
 assert.equal(markers.length,1,output);
 const row=JSON.parse(markers[0]!);
 assert.deepEqual(row,{registry:row.registry,side});
 assert.match(row.registry,/^[0-9a-f]{64}$/u);
 return row.registry as string;
}

const [mode,qualification,registry,expected]=Bun.argv.slice(2);
assert.ok(mode==="--fingerprint"||mode==="--preflight"||mode==="--publish");
const code=await implementation();
if(mode==="--fingerprint"){console.log(JSON.stringify({implementation:code}));process.exit(0);}
assert.equal(expected,code);
assert.ok(qualification&&registry);
const qualified=parseR387Evidence(await readRun(qualification),await readLog(qualification),registry);
assert.deepEqual(qualified,{uniqueFiles:17,files:19,cases:26,assertions:261});
const predecessor=await readRun(priorRun);
assert.equal(predecessor.state,"finished");assert.equal(predecessor.exitCode,0);
const accepted=(await readLog(priorRun)).split("\n").filter(line=>line.startsWith('{"physical":'));
assert.equal(accepted.length,1);
const base=JSON.parse(accepted[0]!);
assert.equal(base.physical,checkout);assert.equal(base.pin,r387Prior);
assert.deepEqual(base.qualified,{uniqueFiles:425,files:427,cases:758,assertions:28940});
await readPinnedStandaloneIfcSite(r387Candidate,r387Pin);
assert.equal((await inspectStandaloneIfcPages(join(root,"🗑️generated/batch-solid-after"))).sha256,r387Pin);
const {successor,updates}=await readCapturedSolidSources("r387");
const identity={version:1,qualification,registry,plan:r387Plan,implementation:code,checkout,priorRun};
const scope=hash(JSON.stringify(identity));
async function currentPredecessor(){
 await readPinnedStandaloneIfcSite(checkout,r387Prior);
 assert.equal(await r387Fingerprint(),registry);
 for(const entry of successor.files){
  const before=await regular(resolve(entry.file)).catch(error=>{if(error.code!=="ENOENT")throw error;});
  assert.equal(before?hash(before):null,entry.before,entry.file);
 }
}
if(mode==="--preflight"){
 assert.equal(await present(journal),undefined);
 await currentPredecessor();
 console.log(JSON.stringify({preflight:true,qualified,scope,implementation:code}));process.exit(0);
}

const owner=process.env.SEMIO_RUN_ID??"",runs=resolve(".cache/f/runs");
assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,owner));
const verifyOwner=async()=>{
 assert.equal(await implementation(),code);
 const active=await readRun(owner);
 assert.ok(active.state==="running"&&active.command.includes(command));
};
await verifyOwner();
try{await mkdir(journal);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
assert.equal(await realpath(journal),journal);
const epoch=await claimIfcReleaseOwner({directory:journal,scope,owner,command,readRun});
assert.ok(epoch,"A concurrent publisher owns the release epoch");
let savedSource:string,savedPages:string,postRegistry:string;
const sourceAuthority=(receipt:string)=>({root:work,journal:sourcePath,pin:r387Plan,receipt});
const pagesAuthority=(pin:string)=>({checkout,journal:pagesPath,pin});
if(await present(metaPath)){
 const stored=JSON.parse((await regular(metaPath)).toString("utf8"));
 assert.deepEqual(stored,{...identity,scope,source:stored.source,pages:stored.pages,postRegistry:stored.postRegistry});
 savedSource=stored.source;savedPages=stored.pages;postRegistry=stored.postRegistry;
 assert.equal(hash(await regular(join(sourcePath,"source.json"))),savedSource);
 assert.equal(hash(await regular(join(pagesPath,"ready.json"))),savedPages);
}else{
 await currentPredecessor();
 if(await present(sourcePath))savedSource=hash(await regular(join(sourcePath,"source.json")));
 else savedSource=(await prepareIfcSourceJournal({root:work,journal:sourcePath,pin:r387Plan,plan:successor,readNext:file=>updates.get(resolve(file))!})).receipt;
 assert.equal(await overlay("--before",savedSource),registry);
 postRegistry=await overlay("--after",savedSource);
 if(await present(pagesPath))savedPages=hash(await regular(join(pagesPath,"ready.json")));
 else{
  const temp=await mkdtemp(join(journal,"pages-new-"));
  try{
   const prepared=await preparePagesJournal({checkout,journal:join(temp,"site"),candidate:r387Candidate,priorPin:r387Prior,nextPin:r387Pin});
   savedPages=prepared.pin;await rename(prepared.journal,pagesPath);
  }finally{await rm(temp,{recursive:true,force:true});}
 }
 assert.deepEqual(JSON.parse((await regular(join(pagesPath,"ready.json"))).toString("utf8")),{version:1,checkout,priorPin:r387Prior,nextPin:r387Pin});
 await readPinnedStandaloneIfcSite(join(pagesPath,"prior"),r387Prior);
 await readPinnedStandaloneIfcSite(join(pagesPath,"next"),r387Pin);
 await verifyOwner();
 const pending=join(journal,"release-"+epoch.index),handle=await open(pending,"wx",0o600);
 try{await handle.writeFile(JSON.stringify({...identity,scope,source:savedSource,pages:savedPages,postRegistry})+"\n");await handle.sync();}finally{await handle.close();}
 await rename(pending,metaPath);
 if(process.platform!=="win32"){
  const folder=await open(journal,"r");
  try{await folder.sync();}finally{await folder.close();}
 }
}

async function registryFence(){
 assert.equal(await overlay("--before",savedSource),registry);
 assert.equal(await overlay("--after",savedSource),postRegistry);
 assert.equal(await r387Fingerprint(),postRegistry);
}
const verify=async()=>{
 await verifyOwner();
 const rows=await inspectIfcSourceJournal(sourceAuthority(savedSource));
 assert.equal(rows.length,8);
};
console.log(JSON.stringify({prepared:true,scope,epoch:epoch.index,source:savedSource,pages:savedPages,postRegistry}));
const published=await publishIfcPreparedRelease({
 source:sourceAuthority(savedSource),pages:pagesAuthority(savedPages),nextPin:r387Pin,verify,
 rebuild:async()=>{
  const scratch=await mkdtemp(join(journal,"ordinary-")),site=join(scratch,"site");
  try{
   await invoke([join(dirname(appPath),"build.ts"),site]);
   const actual=await inspectStandaloneIfcPages(site);
   assert.equal(actual.sha256,r387Pin);
   await registryFence();
   return actual.sha256;
  }finally{await rm(scratch,{recursive:true,force:true});}
 },
 checkPhysical:async()=>{
  console.log(JSON.stringify({staged:checkout,pin:r387Pin,qualified,scope,verification:"browser-pending"}));
  const browser=Bun.spawn(["repo","capacity","run","--memory=768","--","repo","tools","exec","--light","bun","--",
   "test","--preload",join(root,"ifc-r387-physical-binding.ts"),join(root,"ifc-batched-solid-preview-browser.test.ts"),join(root,"ifc-texture-pn-browser.test.ts")],
   {env:{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:r387Pin},stdout:"inherit",stderr:"inherit"});
  assert.equal(await browser.exited,0,"The physical Pages browser smoke did not pass");
  await registryFence();
 },
});
assert.equal(published.assets,10);
console.log(JSON.stringify({physical:checkout,pin:r387Pin,qualified,scope,epoch:epoch.index}));
