/** 🛟 Recovers an authenticated pre-marker R372 publication with immutable epoch ownership. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {chmodSync,lstatSync,mkdtempSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {r372BrowserFingerprint,r372Normal,r372Auth,r372Pin} from "./ifc-r372-browser-sweep.ts";
import {parseR372SweepEvidence} from "./ifc-r372-evidence.ts";
import {inspectR372Recovery} from "./ifc-r372-recovery-state.ts";
import {claimR372RecoveryEpoch} from "./ifc-r372-recovery-lease.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";

const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),journal=resolve(generated,"r372-publication-journal"),checkout=resolve(process.env.IFC_POC_CHECKOUT??"../ifc.semio-tech.com"),runs=resolve(".cache/f/runs");
const prior="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
export async function readRun(id:string){
 assert.match(id,/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);const p=join(runs,id,"run.json"),stat=lstatSync(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink());
 const value=await Bun.file(p).json();assert.equal(value.id,id);return value as {id:string;state:string;command:string;exitCode?:number};
}
export async function readLog(id:string){
 await readRun(id);const p=join(runs,id,"output.log"),plain=Bun.file(p);if(await plain.exists()){const stat=lstatSync(p);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return plain.text();}
 const compressed=join(runs,id,"output.log.gz"),stat=lstatSync(compressed);assert.ok(stat.isFile()&&!stat.isSymbolicLink());return Buffer.from(Bun.gunzipSync(await Bun.file(compressed).bytes())).toString("utf8");
}
function jsonLine(text:string,prefix:string){const line=text.split("\n").findLast(row=>row.startsWith(prefix));assert.ok(line);return JSON.parse(line);}
export async function qualification(id:string,registry:string){
 const verifiedId="20261231T200309914Z-3496-ixlrjw",publishedId="20261231T200316715Z-10330-sfywfy";
 for(const priorId of [verifiedId,publishedId]){const r=await readRun(priorId);assert.equal(r.state,"finished");assert.equal(r.exitCode,0);}
 const verified=jsonLine(await readLog(verifiedId),'{"verified":'),published=jsonLine(await readLog(publishedId),'{"physical":');
 assert.deepEqual(verified,{verified:true,pin:prior,registry:"1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f",qualified:{files:408,cases:717,assertions:28001},planPin:"0988a5d4745943adf4778ac733bfc14800bfffabee8f46c8e304c8d2f2a2171e",prior:"8b3ae78d4953dd5db45c30b3dbb63dde03b94cb3a89ca131b907ed0b4b7890d8"});
 assert.equal(resolve(published.physical),checkout);assert.equal(published.pin,prior);assert.equal(published.registry,verified.registry);assert.deepEqual(published.qualified,verified.qualified);
 const record=await readRun(id),log=await readLog(id),result=parseR372SweepEvidence(record,log,registry);
 assert.equal((await inspectStandaloneIfcPages(r372Normal)).sha256,r372Pin);await readPinnedStandaloneIfcSite(r372Auth,r372Pin);return result;
}
export async function normalized(pin:string,id:string,registry:string){await invoke([resolve(root,"ifc-r372-normalized-registry.ts"),"--verify",pin,id,registry]);}
export async function invoke(args:string[],env=process.env){const child=Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{env,stdin:"inherit",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0,args[0]);}

if(import.meta.main){
 const [mode,pin,qualificationId,registry]=Bun.argv.slice(2);
 assert.ok(mode==="--inspect"||mode==="--recover");assert.match(pin??"",/^[a-f0-9]{64}$/u);assert.match(qualificationId??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.match(registry??"",/^[a-f0-9]{64}$/u);
 const qualified=await qualification(qualificationId!,registry!),common={journal,checkout,pin:pin!,qualification:qualificationId!,registry:registry!,readSource:readR372Ordinary,readRun,readLog};
 const initial=await inspectR372Recovery({...common,allowMixed:true});
 if(!initial.hasEpoch){await inspectR372Recovery({...common,allowMixed:false});assert.equal(await r372BrowserFingerprint(),registry);}
 await normalized(pin!,qualificationId!,registry!);
 if(mode==="--inspect"){console.log(JSON.stringify({inspection:true,journalPin:pin,qualification:qualificationId,registry,publisher:initial.meta.publisher,hasEpoch:initial.hasEpoch,qualified}));process.exit(0);}
 const current=process.env.SEMIO_RUN_ID??"";assert.match(current,/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,current));
 const active=await readRun(current);assert.equal(active.state,"running");assert.ok(active.command.includes("ifc-r372-recovery-sidecar")&&active.command.includes("--recover"));
 const lease=await claimR372RecoveryEpoch({directory:journal,journalPin:pin!,qualification:qualificationId!,registry:registry!,originalPublisher:initial.meta.publisher,current,readRun});
 assert.ok(lease,"Another recovery owner claimed this epoch");
 console.log(JSON.stringify({recoveryClaimed:true,journalPin:pin,qualification:qualificationId,registry,epoch:lease.epoch,epochPin:lease.pin}));
 const owner=async()=>{const value=await readRun(current);assert.equal(value.state,"running");};
 const verified=await inspectR372Recovery({...common,allowMixed:true});await owner();await normalized(pin!,qualificationId!,registry!);
 const before=new Map(verified.saved.map(row=>[row.target,row.before.toString("utf8")]));
 const sourceFence=()=>{assert.ok(captureR372Predecessor(path=>before.get(path)??readR372Ordinary(path)));for(const row of verified.saved){const live=readR372Ordinary(row.target);assert.ok(live!==undefined&&(digest(live)===row.entry.before||digest(live)===row.entry.after));}};
 let scratch:string|undefined,ordinary:string|undefined;
 try{
  scratch=mkdtempSync(join(generated,"r372-recovery-source-"));
  for(const [index,row] of verified.saved.entries()){
   await owner();sourceFence();const currentSource=readR372Ordinary(row.target);assert.ok(currentSource!==undefined);
   const hash=digest(currentSource);assert.ok(hash===row.entry.before||hash===row.entry.after);
   if(hash===row.entry.after)continue;
   const pending=join(scratch,index+"-next");writeFileSync(pending,row.after,{flag:"wx",mode:lstatSync(row.target).mode&0o777});chmodSync(pending,lstatSync(row.target).mode&0o777);
   assert.equal(digest(readR372Ordinary(row.target)!),row.entry.before);renameSync(pending,row.target);
  }
  sourceFence();for(const row of verified.saved)assert.equal(digest(readR372Ordinary(row.target)!),row.entry.after);
  await normalized(pin!,qualificationId!,registry!);
  ordinary=mkdtempSync(join(generated,"r372-recovery-build-"));
  await invoke([resolve(dirname(appPath),"build.ts"),ordinary]);
  assert.equal((await inspectStandaloneIfcPages(ordinary)).sha256,r372Pin);await normalized(pin!,qualificationId!,registry!);
  await readPinnedStandaloneIfcSite(r372Auth,r372Pin);await owner();sourceFence();
  const published=await resumePagesJournal(verified.pages,r372Pin,async()=>{await owner();sourceFence();});
  assert.equal(published.assets,10);await readPinnedStandaloneIfcSite(checkout,r372Pin);
  await invoke(["test",resolve(root,"ifc-texture-pn-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:r372Pin});
  await readPinnedStandaloneIfcSite(checkout,r372Pin);
  console.log(JSON.stringify({recovered:true,physical:checkout,pin:r372Pin,registry,qualified,epoch:lease.epoch,journalPin:pin}));
 }finally{if(scratch)rmSync(scratch,{recursive:true,force:true});if(ordinary)rmSync(ordinary,{recursive:true,force:true});}
}
