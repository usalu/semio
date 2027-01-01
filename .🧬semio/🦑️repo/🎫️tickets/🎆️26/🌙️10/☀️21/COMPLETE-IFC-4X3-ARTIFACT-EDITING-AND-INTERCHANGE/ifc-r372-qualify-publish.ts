/** 🚦 Authenticates R370, R372 evidence and a two-file delta before guarded publication. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {chmodSync,lstatSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {claimR372Publisher,currentR372Publisher,openR372Journal,prepareR372Journal} from "./ifc-r372-publication-journal.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {r372BrowserFingerprint,r372Normal,r372Auth,r372Pin,verifyR372Qualification} from "./ifc-r372-browser-sweep.ts";
import {parseR372SweepEvidence} from "./ifc-r372-evidence.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),checkout=resolve(process.env.IFC_POC_CHECKOUT??"../ifc.semio-tech.com");
const previous="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const expectedPlan="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const priorRun="20261231T200316715Z-10330-sfywfy",priorVerified="20261231T200309914Z-3496-ixlrjw";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
async function runLog(id:string){
 assert.match(id,/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
 const dir=resolve(".cache/f/runs",id),record=await Bun.file(resolve(dir,"run.json")).json();
 assert.equal(record.id,id);assert.equal(record.state,"finished");assert.equal(record.exitCode,0);
 const file=Bun.file(resolve(dir,"output.log")),zip=Bun.file(resolve(dir,"output.log.gz"));
 const text=await file.exists()?await file.text():Buffer.from(Bun.gunzipSync(await zip.bytes())).toString("utf8");
 return {record,text};
}
const jsonLine=(text:string,prefix:string)=>{const line=text.split("\n").findLast(row=>row.startsWith(prefix));assert.ok(line,prefix);return JSON.parse(line);};
async function predecessor(checkLive=true){
 const verified=await runLog(priorVerified),v=jsonLine(verified.text,'{"verified":');
 assert.deepEqual(v,{verified:true,pin:previous,registry:"1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f",qualified:{files:408,cases:717,assertions:28001},planPin:"0988a5d4745943adf4778ac733bfc14800bfffabee8f46c8e304c8d2f2a2171e",prior:"8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8"});
 const installed=await runLog(priorRun),p=jsonLine(installed.text,'{"physical":');
 assert.equal(resolve(p.physical),checkout);assert.equal(p.pin,previous);assert.equal(p.registry,v.registry);assert.deepEqual(p.qualified,v.qualified);
 if(checkLive)await readPinnedStandaloneIfcSite(checkout,previous);
}
async function invoke(args:string[],env=process.env){
 const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{env,stdin:"inherit",stdout:"inherit",stderr:"inherit"});
 assert.equal(await child.exited,0,args[0]);
}
const [mode,receiptId,expectedRegistry,recoveryPin]=Bun.argv.slice(2);
assert.ok(mode==="--candidate-preflight"||mode==="--preflight"||mode==="--apply"||mode==="--resume");
if(mode==="--candidate-preflight"){
 assert.ok(receiptId===undefined&&expectedRegistry===undefined&&recoveryPin===undefined);
 const registry=await r372BrowserFingerprint();assert.equal((await inspectStandaloneIfcPages(r372Normal)).sha256,r372Pin);assert.equal((await readPinnedStandaloneIfcSite(r372Auth,r372Pin)).size,10);
 const stored=readFileSync(resolve(generated,"ifc-r372-successor-plan.json"));assert.equal(digest(stored),expectedPlan);
 console.log(JSON.stringify({candidatePreflight:true,candidate:r372Pin,registry,plan:expectedPlan,livePredecessor:!!captureR372Predecessor(readR372Ordinary)}));process.exit(0);
}
if(mode==="--preflight")assert.ok(receiptId===undefined&&expectedRegistry===undefined&&recoveryPin===undefined);
else {assert.match(receiptId??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.match(expectedRegistry??"",/^[a-f0-9]{64}$/u);if(mode==="--resume")assert.match(recoveryPin??"",/^[a-f0-9]{64}$/u);else assert.equal(recoveryPin,undefined);}
await predecessor(mode!=="--resume");
const registry=await r372BrowserFingerprint();if(mode!=="--preflight")assert.equal(registry,expectedRegistry);
assert.equal((await inspectStandaloneIfcPages(r372Normal)).sha256,r372Pin);
assert.equal((await readPinnedStandaloneIfcSite(r372Auth,r372Pin)).size,10);
assert.equal(digest(readFileSync(resolve(generated,"ifc-r372-successor-plan.json"))),expectedPlan);
if(mode==="--preflight"){
 await verifyR372Qualification(registry);
 const base=captureR372Predecessor(readR372Ordinary);assert.ok(base);
 const {updates,...receipt}=await planR372Delta(base);
 assert.equal(digest(JSON.stringify(receipt,null,2)+"\n"),expectedPlan);
 assert.deepEqual([...base],[...captureR372Predecessor(readR372Ordinary)!]);
 await predecessor();await verifyR372Qualification(registry);
 console.log(JSON.stringify({preflight:true,predecessor:previous,candidate:r372Pin,registry,plan:expectedPlan}));
}else{
 const logged=await runLog(receiptId!),qualified=parseR372SweepEvidence(logged.record,logged.text,registry);
 await predecessor(mode!=="--resume");
 const current=currentR372Publisher(mode),release=claimR372Publisher(current);
 let scratch:string|undefined,ordinary:string|undefined;
 try{
  let journalPin=recoveryPin;
  if(mode==="--apply"){
   await verifyR372Qualification(registry);
   const base=captureR372Predecessor(readR372Ordinary);assert.ok(base);
   const {updates,...receipt}=await planR372Delta(base);
   assert.equal(digest(JSON.stringify(receipt,null,2)+"\n"),expectedPlan);
   await predecessor();await verifyR372Qualification(registry);
   assert.deepEqual([...base],[...captureR372Predecessor(readR372Ordinary)!]);
   const prepared=await prepareR372Journal({checkout,priorPin:previous,nextPin:r372Pin,planPin:expectedPlan,qualification:receiptId!,registry,publisher:current,files:receipt.files,base,updates});
   journalPin=prepared.pin;
   console.log(JSON.stringify({journalPrepared:true,journalPin,qualification:receiptId,registry}));
  }
  const recovery=await openR372Journal({checkout,priorPin:previous,nextPin:r372Pin,planPin:expectedPlan,qualification:receiptId!,registry,pin:journalPin!,current});
  scratch=mkdtempSync(join(generated,"r372-source-stage-"));
  for(const [index,row] of recovery.saved.entries()){
   const live=readR372Ordinary(row.target);assert.ok(live!==undefined);
   const actual=digest(live);assert.ok(actual===row.entry.before||actual===row.entry.after);
   if(actual===row.entry.after)continue;
   const next=join(scratch,index+"-next");writeFileSync(next,row.after,{flag:"wx",mode:lstatSync(row.target).mode&0o777});chmodSync(next,lstatSync(row.target).mode&0o777);
   assert.equal(digest(readR372Ordinary(row.target)!),row.entry.before);renameSync(next,row.target);
  }
  for(const row of recovery.saved)assert.equal(digest(readR372Ordinary(row.target)!),row.entry.after);
  assert.equal(await r372BrowserFingerprint(),registry);
  ordinary=mkdtempSync(join(generated,"r372-build-"));
  await invoke([resolve(dirname(appPath),"build.ts"),ordinary]);
  assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256,r372Pin);
  assert.equal(await r372BrowserFingerprint(),registry);
  await readPinnedStandaloneIfcSite(r372Auth,r372Pin);
  const published=await resumePagesJournal(recovery.pages,r372Pin);
  assert.equal(published.assets,10);await readPinnedStandaloneIfcSite(checkout,r372Pin);
  await invoke(["test",resolve(root,"ifc-texture-pn-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:r372Pin});
  await readPinnedStandaloneIfcSite(checkout,r372Pin);
  console.log(JSON.stringify({physical:checkout,pin:r372Pin,registry,qualified,plan:expectedPlan,journalPin}));
 }finally{if(scratch)rmSync(scratch,{recursive:true,force:true});if(ordinary)rmSync(ordinary,{recursive:true,force:true});release();}
}
