/** 🚦 Revised receipt-bound R372 publication with immutable epoch ownership. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {chmodSync,lstatSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {planR372Delta} from "./ifc-r372-delta.ts";
import {r372BrowserFingerprint,r372Auth,r372Pin} from "./ifc-r372-browser-sweep.ts";
import {readRun,qualification,normalized,invoke} from "./ifc-r372-recovery-sidecar.ts";
import {convergeR372} from "./ifc-r372-converge.ts";
import {claimR372Owner} from "./ifc-r372-owner-epochs.ts";
import {prepareR372Journal} from "./ifc-r372-publication-journal.ts";
import {inspectR372RevisedJournal} from "./ifc-r372-revised-journal.ts";
import {resumePagesJournal} from "./ifc-pages-stage-journal.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
const root=import.meta.dirname,generated=resolve(root,"🗑️generated"),journal=join(generated,"r372-publication-journal"),checkout=resolve(process.env.IFC_POC_CHECKOUT??"../ifc.semio-tech.com"),runs=resolve(".cache/f/runs");
const prior="8a337375adb78fc2734d38d20a9ae6bf6e262454f2f0f6905248c9354c45b62a",plan="15cbbf6b1d03435c2c95b4e79c3a1f850b75f782c3e07249925934c30b1e08d6";
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const repairedGenesis={owner:"20270101T043157526Z-32103-7jh2oo",implementation:"73142f734df794145553fb0527ac2c226629f6b3cb43cdd42f9a19a712579a98"};
const implementationFiles=["ifc-r372-revised-publisher.ts","ifc-r372-converge.ts","ifc-r372-owner-epochs.ts","ifc-r372-revised-journal.ts","ifc-r372-recovery-sidecar.ts","ifc-r372-normalized-registry.ts"];
function implementation(){return digest(implementationFiles.map(file=>file+" "+digest(readFileSync(join(root,file)))+"\n").join(""));}
const [mode,id,registry,pin]=Bun.argv.slice(2);assert.ok(mode==="--fingerprint"||mode==="--preflight"||mode==="--publish");
if(mode==="--fingerprint"){assert.equal(id,undefined);console.log(JSON.stringify({implementation:implementation()}));process.exit(0);}
assert.match(id??"",/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);assert.match(registry??"",/^[a-f0-9]{64}$/u);assert.match(pin??"",/^[a-f0-9]{64}$/u);assert.equal(implementation(),pin);
const qualified=await qualification(id!,registry!);const existing=lstatSync(journal,{throwIfNoEntry:false});
if(!existing){assert.equal(await r372BrowserFingerprint(),registry);assert.ok(captureR372Predecessor(readR372Ordinary));await readPinnedStandaloneIfcSite(checkout,prior);}
if(mode==="--preflight"){assert.ok(!existing,"Existing journal requires owned recovery");console.log(JSON.stringify({preflight:true,implementation:pin,qualification:id,registry,qualified}));process.exit(0);}
const current=process.env.SEMIO_RUN_ID??"";assert.equal(resolve(process.env.SEMIO_RUN_DIRECTORY??""),join(runs,current));const active=await readRun(current);assert.equal(active.state,"running");assert.ok(active.command.includes("ifc-r372-revised-publisher")&&active.command.includes("--publish"));
const owner=async()=>{assert.equal((await readRun(current)).state,"running");assert.equal(implementation(),pin);};
const lease=await claimR372Owner({directory:generated,qualification:id!,registry:registry!,plan,implementation:pin!,current,readRun,repairedGenesis});assert.ok(lease,"Another owner claimed this epoch");await owner();
let journalPin:string;
if(!existing){assert.equal(await r372BrowserFingerprint(),registry);await readPinnedStandaloneIfcSite(checkout,prior);const base=captureR372Predecessor(readR372Ordinary);assert.ok(base);const {updates,...receipt}=await planR372Delta(base);assert.equal(digest(JSON.stringify(receipt,null,2)+"\n"),plan);assert.deepEqual([...base],[...captureR372Predecessor(readR372Ordinary)!]);await owner();journalPin=(await prepareR372Journal({checkout,priorPin:prior,nextPin:r372Pin,planPin:plan,qualification:id!,registry:registry!,publisher:lease.initialOwner,files:receipt.files,base,updates})).pin;}else{assert.ok(existing.isDirectory()&&!existing.isSymbolicLink());journalPin=digest(readFileSync(join(journal,"ready.json")));}
const recovery=await inspectR372RevisedJournal({journal,checkout,pin:journalPin,qualification:id!,registry:registry!,initialOwner:lease.initialOwner,readSource:readR372Ordinary,allowMixed:lease.epoch>0});await normalized(journalPin,id!,registry!);await owner();
console.log(JSON.stringify({journalPrepared:true,journalPin,epoch:lease.epoch,qualification:id,registry,implementation:pin}));
const before=new Map(recovery.saved.map(row=>[row.target,row.before.toString("utf8")]));const fence=()=>{assert.ok(captureR372Predecessor(path=>before.get(path)??readR372Ordinary(path)));for(const row of recovery.saved){const value=readR372Ordinary(row.target);assert.ok(value!==undefined&&(digest(value)===row.entry.before||digest(value)===row.entry.after));}};
let scratch:string|undefined,ordinary:string|undefined;try{
 scratch=mkdtempSync(join(generated,"r372-revised-source-"));
 await convergeR372(recovery.saved,{owner,fence,read:readR372Ordinary,
  install:async(row,index)=>{const next=join(scratch!,index+"-next");writeFileSync(next,row.after,{flag:"wx",mode:lstatSync(row.target).mode&0o777});chmodSync(next,lstatSync(row.target).mode&0o777);assert.equal(digest(readR372Ordinary(row.target)!),row.entry.before);renameSync(next,row.target);},
  normalized:()=>normalized(journalPin,id!,registry!),
  build:async()=>{ordinary=mkdtempSync(join(generated,"r372-revised-build-"));const site=join(ordinary,"site");await invoke([resolve(dirname(appPath),"build.ts"),site]);assert.equal((await inspectStandaloneIfcPages(site)).sha256,r372Pin);await readPinnedStandaloneIfcSite(r372Auth,r372Pin);},
  publish:async()=>{const result=await resumePagesJournal(recovery.pages,r372Pin,async()=>{await owner();fence();});assert.equal(result.assets,10);await readPinnedStandaloneIfcSite(checkout,r372Pin);},
  physical:async()=>{await invoke(["test",resolve(root,"ifc-texture-pn-browser.test.ts")],{...process.env,IFC_POC_TEST_DIR:checkout,IFC_POC_TEST_MANIFEST:r372Pin});await readPinnedStandaloneIfcSite(checkout,r372Pin);}
 });
 console.log(JSON.stringify({physical:checkout,pin:r372Pin,qualified,registry,journalPin,implementation:pin,epoch:lease.epoch}));
}finally{if(scratch)rmSync(scratch,{recursive:true,force:true});if(ordinary)rmSync(ordinary,{recursive:true,force:true});}
