/** 🛟 Finishes R379 from its verified source and Pages journals after ordinary source changes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdtemp,readFile,realpath,rm} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {invoke,readLog,readRun} from "./ifc-r372-recovery-sidecar.ts";
import {integratedCandidate,integratedPin,integratedPlan} from "./ifc-integrated-release-evidence.ts";
import {parseCorrectedReleaseEvidence} from "./ifc-r379-corrected-evidence.ts";
import {inspectIfcSourceJournal} from "./ifc-source-stage-journal.ts";
import {claimIfcReleaseOwner} from "./ifc-prepared-release-owner.ts";
import {publishIfcPreparedRelease} from "./ifc-prepared-release.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const work=resolve("."),root=import.meta.dirname,journal=resolve(root,"🗑️generated/r379-publish"),checkout=resolve("../ifc.semio-tech.com");
const original="20270101T070108819Z-3048-3jk7ic",originalCode="e85bba14e20246719ef54aceeb406f8ce0dc2e45b72fcadbf5310ee282e1dee7";
const scope="a9de2095715b3da3ef7d74efaef3c0687d99fd44f1d4d3f72f1cadd2fb8504c4";
const qualification="20270101T055015255Z-21069-yxhrgc",correction="20270101T063120931Z-54739-vz5wr7";
const registry="6b08949d889ad9f5a103d38f2b8e9a955065af361187fd47c75f97c2f9108aaf";
const installedRegistry="54cc64bf9315127928d9029e97585b6ecb1ddfaf23416f16be533e11ea41133a";
const sourceReceipt="ecd3cbb827c98a58fa705f1fb207497c00f011bc21eed22c4dc60b768d9be76d";
const pagesReceipt="c117b601e887e15f6c7782776e6a7b0f008af888fb70f35cd62680246ee47fc6";
const priorPin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const publisherCommand="ifc-r379-release --publish";
const recoveryCommand="ifc-r379-stage-recovery --recover";
const source={root:work,journal:join(journal,"source"),pin:integratedPlan,receipt:sourceReceipt};
const pages={checkout,journal:join(journal,"pages"),pin:pagesReceipt};
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function exact(path:string){
 assert.ok((await lstat(path)).isFile()&&await realpath(path)===path,path);
 return readFile(path);
}
const dependencies=["ifc-r379-stage-recovery.ts","ifc-r379-historical-registry.ts","ifc-r379-release.ts",
 "ifc-r379-corrected-evidence.ts","ifc-r379-texture-slice.ts","ifc-prepared-release.ts","ifc-prepared-release-owner.ts",
 "ifc-source-stage-journal.ts","ifc-pages-stage-journal.ts","ifc-integrated-physical-test-binding.ts"];
const implementation=async()=>hash((await Promise.all(dependencies.map(async file=>file+" "+hash(await exact(join(root,file)))))).join("\n")+"\n");
async function marker(args:string[],prefix:string){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{stdout:"pipe",stderr:"pipe"});
 const [out,error,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 assert.equal(exit,0,error);
 const rows=out.split("\n").filter(line=>line.startsWith(prefix));
 assert.equal(rows.length,1,out);
 return JSON.parse(rows[0]!);
}
async function historical(){
 const expected={registry,uniqueFiles:425,slices:29,plan:integratedPlan,package:integratedPin};
 assert.deepEqual(await marker([join(root,"ifc-r379-historical-registry.ts")],'{"registry":'),expected);
 assert.deepEqual(await marker([join(root,"ifc-integrated-browser-sweep.ts"),"--registry"],'{"registry":'),
  {...expected,registry:installedRegistry});
}

const [mode,expected]=Bun.argv.slice(2);
assert.ok(mode==="--fingerprint"||mode==="--inspect"||mode==="--recover");
const code=await implementation();
if(mode==="--fingerprint"){console.log(JSON.stringify({implementation:code}));process.exit(0);}
assert.equal(expected,code);
const originalRun=await readRun(original);
assert.ok(originalRun.command.includes(publisherCommand)&&originalRun.state==="failed"&&originalRun.exitCode===1);
const oldOutput=await readLog(original);
assert.ok(oldOutput.includes('{"prepared":true')&&oldOutput.includes(installedRegistry)&&oldOutput.includes(registry));
assert.ok(!oldOutput.includes('{"staged":')&&!oldOutput.includes('{"physical":'));
assert.deepEqual(await marker([join(root,"ifc-r379-release.ts"),"--fingerprint"],'{"implementation":'),{implementation:originalCode});
const identity={version:1,qualification,correction,registry,plan:integratedPlan,implementation:originalCode,checkout};
assert.equal(hash(JSON.stringify(identity)),scope);
assert.deepEqual(JSON.parse((await exact(join(journal,"release.json"))).toString("utf8")),
 {...identity,scope,source:sourceReceipt,pages:pagesReceipt});
assert.equal(hash(await exact(join(pages.journal,"ready.json"))),pagesReceipt);
await readPinnedStandaloneIfcSite(join(pages.journal,"prior"),priorPin);
await readPinnedStandaloneIfcSite(join(pages.journal,"next"),integratedPin);
await readPinnedStandaloneIfcSite(integratedCandidate,integratedPin);
const qualified=await parseCorrectedReleaseEvidence(await readRun(qualification),await readLog(qualification),registry,
 await readRun(correction),await readLog(correction));
assert.deepEqual(qualified,{uniqueFiles:425,files:427,cases:758,assertions:28940});
await historical();
if(mode==="--inspect"){
 console.log(JSON.stringify({inspection:true,scope,code,qualified,source:sourceReceipt,pages:pagesReceipt}));process.exit(0);
}
const owner=process.env.SEMIO_RUN_ID??"",runs=resolve(".cache/f/runs");
assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,owner));
const authenticateOwner=async()=>{
 assert.equal(await implementation(),code);
 const active=await readRun(owner);
 assert.ok(active.state==="running"&&active.command.includes(publisherCommand)&&active.command.includes(recoveryCommand));
};
await authenticateOwner();
const epoch=await claimIfcReleaseOwner({directory:journal,scope,owner,command:publisherCommand,readRun});
assert.ok(epoch,"A concurrent publisher owns the release epoch");
const verify=async()=>{
 await authenticateOwner();
 const rows=await inspectIfcSourceJournal(source);
 assert.equal(rows.length,10);
 assert.ok(rows.every(row=>row.live===row.entry.after&&!row.pending));
};
console.log(JSON.stringify({resuming:true,scope,code,epoch:epoch.index}));
const done=await publishIfcPreparedRelease({
 source,pages,nextPin:integratedPin,verify,
 rebuild:async()=>{
  const scratch=await mkdtemp(join(journal,"recover-")),site=join(scratch,"site");
  try{
   await invoke([join(dirname(appPath),"build.ts"),site]);
   const actual=await inspectStandaloneIfcPages(site);
   assert.equal(actual.sha256,integratedPin);
   await historical();
   return actual.sha256;
  }finally{await rm(scratch,{recursive:true,force:true});}
 },
 checkPhysical:async()=>{
  console.log(JSON.stringify({staged:checkout,pin:integratedPin,qualified,scope,verification:"browser-pending"}));
  const browser=Bun.spawn(["repo","capacity","run","--memory=768","--","repo","tools","exec","--light","bun","--",
   "test","--preload",join(root,"ifc-integrated-physical-test-binding.ts"),
   join(root,"ifc-texture-pn-browser.test.ts"),join(root,"ifc-certified-type-app-browser.test.ts")],
   {env:{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:integratedPin},stdout:"inherit",stderr:"inherit"});
  assert.equal(await browser.exited,0,"The physical Pages browser smoke did not pass");
  await historical();
 },
});
assert.equal(done.assets,10);
console.log(JSON.stringify({physical:checkout,pin:integratedPin,qualified,scope,epoch:epoch.index}));
