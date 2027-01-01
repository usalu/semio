/** 🧪 Qualifies exact R372 against the inherited R370 roster and six isolated successors. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {r370BrowserFingerprint,r370BrowserSlices} from "./ifc-r370-browser-sweep.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const root=import.meta.dirname,workspace=resolve("."),prior="1876167c82844c3c3a6996ef9c45e031f25a17fd594fcef23d73dd2b8389ad1f";
export const r372Pin="42e3fa04479139d1c953e33a0ec97c8ff0b775cff752356b9c4d090a635f80d6";
export const r372Normal=resolve(root,"🗑️generated/r372-a"),r372Auth=resolve(root,"🗑️generated/r372-auth");
const binding=resolve(root,"ifc-r372-test-binding.ts");
const added=["ifc-texture-pn-browser.test.ts","ifc-texture-pn.test.ts","ifc-texture-pn-duplicates.test.ts","ifc-texture-quarter-turn-browser.test.ts","ifc-texture-quarter-turn.test.ts","ifc-r372-source-cut.test.ts"].map(f=>resolve(root,f));
export const r372BrowserSlices=[...r370BrowserSlices,...added.map(file=>[file])];
export const r372BrowserFiles=r372BrowserSlices.flat();
assert.equal(r372BrowserSlices.length,24);assert.equal(r372BrowserFiles.length,414);assert.equal(new Set(r372BrowserFiles).size,414);
const local=(from:string,ref:string)=>{const path=resolve(dirname(from),ref),choices=[path,path+".ts",path+".tsx",path+".json",path+".mjs",path.replace(/[.]js$/u,".ts")];const found=choices.find(candidate=>existsSync(candidate));assert.ok(found,"Missing "+ref+" from "+from);return found;};

/** 🧾 Binds the predecessor registry, successor roster and every local test dependency. */
export async function r372BrowserFingerprint():Promise<string>{
 assert.equal(await r370BrowserFingerprint(),prior);
 const hash=createHash("sha256").update(prior).update(JSON.stringify(r372BrowserSlices.map(files=>files.map(file=>basename(file)))));
 const pending=[...added,binding,resolve(root,"ifc-r372-predecessor.json"),resolve(root,"ifc-r372-delta.ts"),resolve(root,"ifc-texture-quarter-turn-overlay.ts"),resolve(root,"ifc-texture-pn-overlay.ts"),resolve(root,"ifc-r372-evidence.ts"),resolve(root,"ifc-r372-evidence.test.ts"),resolve(root,"ifc-r372-browser-registry.test.ts"),resolve(root,"ifc-r372-qualify-publish.ts"),resolve(root,"ifc-r372-publication-journal.test.ts"),resolve(root,"ifc-r372-publication-resume.test.ts"),resolve(root,"ifc-pages-stage-journal.test.ts"),import.meta.path],seen=new Set<string>();
 for(const file of pending){if(seen.has(file))continue;assert.ok(file.startsWith(workspace+sep),file);seen.add(file);const bytes=await readFile(file);
  hash.update(JSON.stringify(relative(workspace,file).split(sep).join("/"))).update(createHash("sha256").update(bytes).digest());
  if(file===import.meta.path||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)if(entry.fileName.startsWith("."))pending.push(local(file,entry.fileName));
 }
 return hash.digest("hex");
}

/** 🔐 Checks both immutable candidates, the registry and the installed predecessor. */
export async function verifyR372Qualification(expected:string){
 assert.ok(captureR372Predecessor(readR372Ordinary),"Exact R370 source cut required");
 assert.equal((await inspectStandaloneIfcPages(r372Normal)).sha256,r372Pin);
 assert.equal((await readPinnedStandaloneIfcSite(r372Auth,r372Pin)).size,10);
 assert.equal(await r372BrowserFingerprint(),expected);
}
if(import.meta.main){
 const [mode,expected]=Bun.argv.slice(2);
 if(mode==="--fingerprint")console.log(JSON.stringify({cases:r372BrowserFiles.length,slices:r372BrowserSlices.length,caseManifest:await r372BrowserFingerprint()}));
 else{
  assert.equal(mode,"--run");assert.match(expected??"",/^[a-f0-9]{64}$/u);
  const registry=await r372BrowserFingerprint();assert.equal(registry,expected);
  await verifyR372Qualification(registry);
  const outcomes:number[]=[];
  for(const [index,files] of r372BrowserSlices.entries()){
   await verifyR372Qualification(registry);
   const site=index===15||index===16||index===18||index===21?r372Auth:r372Normal;
   const run=Bun.spawn(["repo","tools","exec","--light","bun","--","test","--preload",binding,...files],{env:{...process.env,IFC_POC_TEST_DIR:site,IFC_POC_TEST_MANIFEST:r372Pin},stdin:"inherit",stdout:"inherit",stderr:"inherit"});
   const exit=await run.exited;outcomes.push(exit);await verifyR372Qualification(registry);
   console.log(JSON.stringify({slice:index+"/24",candidate:site,manifestSha256:r372Pin,caseManifest:registry,cases:files.map(file=>basename(file)),exit}));
   if(exit!==0)break;
  }
  console.log(JSON.stringify({candidate:r372Normal,manifestSha256:r372Pin,caseManifest:registry,outcomes}));
  process.exitCode=outcomes.length!==r372BrowserSlices.length||outcomes.some(exit=>exit!==0)?1:0;
 }
}
