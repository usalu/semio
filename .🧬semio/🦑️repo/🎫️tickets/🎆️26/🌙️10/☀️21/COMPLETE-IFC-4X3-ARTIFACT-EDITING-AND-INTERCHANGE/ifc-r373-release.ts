/** 🚦 Stages the qualified R373 standalone release through managed ownership and durable journals. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,mkdtemp,open,readFile,realpath,rename,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {invoke,normalized,readLog,readRun} from "./ifc-r372-recovery-sidecar.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {parseR373ReleaseEvidence,r373Auth,r373Normal,r373Pin,r373Plan,r373Registry} from "./ifc-r373-release-evidence.ts";
import {inspectIfcSourceJournal,prepareIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {preparePagesJournal} from "./ifc-pages-stage-journal.ts";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const work=resolve("."),root=import.meta.dirname,generated=resolve(root,"🗑️generated"),journal=join(generated,"r373-publish");
const checkout=resolve("../ifc.semio-tech.com"),priorPin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6";
const priorJournal="6b9ad940d67c9e4bb65756517e67abe16b91842b8b4cbfb4ece3f8fb85fbb113";
const priorRegistry="0befc9e58cb12da8ec9a28ce4e6d6d8468b167fedbd582351c30bc14ee783766",priorRun="20261231T202153508Z-82461-ra12ot";
const sourcePath=join(journal,"source"),pagesPath=join(journal,"pages"),metaPath=join(journal,"release.json");
const command="ifc-r373-release --publish";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const exists=(path:string)=>lstat(path).catch(error=>{if(error.code!=="ENOENT")throw error;});
const regular=async(path:string)=>{
 assert.ok((await lstat(path)).isFile()&&await realpath(path)===path);
 return readFile(path);
};
const codeFiles=["ifc-r373-release.ts","ifc-r373-release-evidence.ts","ifc-prepared-release.ts","ifc-prepared-release-owner.ts","ifc-source-stage-journal.ts",
 "ifc-pages-stage-journal.ts","ifc-r373-receipt-correction.ts","ifc-r373-quarter-turn-browser.test.ts","ifc-r373-signed-browser.test.ts","ifc-texture-pn-browser.test.ts"];
async function implementation(){
 const entries=await Promise.all(codeFiles.map(async file=>file+" "+digest(await regular(join(root,file)))));
 return digest(entries.join("\n")+"\n");
}
async function qualify(id:string,correction?:string){
 const run=await readRun(id),log=await readLog(id);
 const fixed=correction?{record:await readRun(correction),output:await readLog(correction)}:undefined;
 const result=parseR373ReleaseEvidence(run,log,fixed);
 assert.equal((await inspectStandaloneIfcPages(r373Normal)).sha256,r373Pin);
 assert.equal((await readPinnedStandaloneIfcSite(r373Auth,r373Pin)).size,10);
 return result;
}
async function durableRecord(path:string,bytes:Buffer){
 const handle=await open(path,"wx",0o600);
 try{await handle.writeFile(bytes);await handle.sync();}finally{await handle.close();}
}
const [mode,qualification,correctionArg,expectedCode]=Bun.argv.slice(2);
assert.ok(mode==="--fingerprint"||mode==="--preflight"||mode==="--publish");
const code=await implementation();
if(mode==="--fingerprint"){console.log(JSON.stringify({implementation:code}));process.exit(0);}
assert.equal(code,expectedCode);
assert.ok(qualification);
const correction=correctionArg==="-"?undefined:correctionArg;
const qualified=await qualify(qualification,correction);
const releaseIdentity={version:1,qualification,correction:correction??null,registry:r373Registry,plan:r373Plan,implementation:code,checkout};
const scope=digest(JSON.stringify(releaseIdentity));
const sourceAuthority=(receipt:string)=>({root:work,journal:sourcePath,pin:r373Plan,receipt});
const pagesAuthority=(pin:string)=>({checkout,journal:pagesPath,pin});
async function validateSources(receipt:string){
 const rows=await inspectIfcSourceJournal(sourceAuthority(receipt));
 assert.equal(rows.length,12);
 const old=new Map(rows.filter(row=>row.prior).map(row=>[row.target,row.prior!.toString("utf8")]));
 captureInstalledR372(path=>old.get(path)??readR372Ordinary(path));
}
async function currentPredecessor(){
 await normalized(priorJournal,priorRun,priorRegistry);
 await readPinnedStandaloneIfcSite(checkout,priorPin);
 const {installed}=captureInstalledR372();
 const {updates,plan}=portableRepeatViewport(installed);
 const definition={version:1,scope:"ifc-standalone-repeat-viewport",files:plan};
 assert.equal(digest(JSON.stringify(definition,null,2)+"\n"),r373Plan);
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
 else savedSource=(await prepareIfcSourceJournal({root:work,journal:sourcePath,pin:r373Plan,plan:definition,readNext:file=>updates.get(resolve(file))!})).receipt;
 await validateSources(savedSource);
 if(await exists(pagesPath))savedPages=digest(await regular(join(pagesPath,"ready.json")));
 else{
  const temp=await mkdtemp(join(journal,"pages-new-"));
  try{
   const prepared=await preparePagesJournal({checkout,journal:join(temp,"site"),candidate:r373Auth,priorPin,nextPin:r373Pin});
   savedPages=prepared.pin;await rename(prepared.journal,pagesPath);
  }finally{await rm(temp,{recursive:true,force:true});}
 }
 assert.deepEqual(JSON.parse((await regular(join(pagesPath,"ready.json"))).toString("utf8")),{version:1,checkout,priorPin,nextPin:r373Pin});
 await readPinnedStandaloneIfcSite(join(pagesPath,"prior"),priorPin);
 await readPinnedStandaloneIfcSite(join(pagesPath,"next"),r373Pin);
 await verifyOwner();
 const pending=join(journal,"release-"+epoch.index);
 await durableRecord(pending,Buffer.from(JSON.stringify({...releaseIdentity,scope,source:savedSource,pages:savedPages})+"\n"));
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
 source:sourceAuthority(savedSource),pages:pagesAuthority(savedPages),nextPin:r373Pin,verify,
 rebuild:async()=>{
  const scratch=await mkdtemp(join(journal,"ordinary-")),site=join(scratch,"site");
  try{await invoke([resolve(dirname(appPath),"build.ts"),site]);return (await inspectStandaloneIfcPages(site)).sha256;}
  finally{await rm(scratch,{recursive:true,force:true});}
 },
 checkPhysical:()=>invoke(["test",join(root,"ifc-texture-pn-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:r373Pin}),
});
assert.equal(published.assets,10);
console.log(JSON.stringify({physical:checkout,pin:r373Pin,qualified,scope,epoch:epoch.index}));
