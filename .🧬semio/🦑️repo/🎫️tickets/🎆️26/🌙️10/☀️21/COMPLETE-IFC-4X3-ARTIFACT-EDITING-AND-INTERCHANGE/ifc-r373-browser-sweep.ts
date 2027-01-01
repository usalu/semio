/** 🧪 Qualifies the exact R373 package against the inherited corpus and viewport backends. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {r372BrowserSlices} from "./ifc-r372-browser-sweep.ts";
import {captureInstalledR372} from "./ifc-r372-installed.ts";
import {portableRepeatViewport} from "./ifc-r373-portable.ts";
import {normalized} from "./ifc-r372-recovery-sidecar.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const root=import.meta.dirname,workspace=resolve(".");
const predecessor="0befc9e58cb12da8ec9a28ce4e6d6d8468b167fedbd582351c30bc14ee783766";
const priorRun="20261231T202153508Z-82461-ra12ot";
const journal="6b9ad940d67c9e4bb65756517e67abe16b91842b8b4cbfb4ece3f8fb85fbb113";
const releasePin="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const planPin="7ac5325b0883d96d129c37ec11e622196b44a673492f73ce2018eb2e7fd82d44";
const normal=resolve(root,"🗑️generated/repeat-portable-a"),auth=resolve(root,"🗑️generated/repeat-portable-auth");
const binding=resolve(root,"ifc-r373-test-binding.ts");
const units=["ifc-cpu-face-pass.test.ts","ifc-cpu-texture-oracle.test.ts","ifc-mixed-gpu-face-plan.test.ts","ifc-r373-portable.test.ts"].map(name=>resolve(root,name));
const browser=resolve(root,"ifc-mixed-editor-browser.test.ts");
type Slice={files:string[];site:string;engine?:string};
const slices:Slice[]=[
 ...r372BrowserSlices.map((files,i)=>({files,site:[15,16,18,21].includes(i)?auth:normal})),
 {files:units,site:normal},
 ...["chromium","webkit","webkit-software"].map(engine=>({files:[browser],site:auth,engine})),
];
assert.equal(slices.length,28);
assert.equal(new Set(slices.flatMap(slice=>slice.files)).size,419);

function local(from:string,reference:string){
 const base=resolve(dirname(from),reference);
 const options=[base,base+".ts",base+".tsx",base+".json",base+".mjs",base.replace(/[.]js$/u,".ts")];
 const path=options.find(option=>existsSync(option));
 assert.ok(path,"Missing "+reference+" from "+from);
 return path;
}

async function fingerprint(){
 const hash=createHash("sha256").update(predecessor).update(planPin).update(releasePin);
 hash.update(JSON.stringify(slices.map(({files,site,engine})=>[files.map(name=>basename(name)),basename(site),engine])));
 const nativeModules=["ifc-cpu-texel-floor.ts","ifc-gpu-texture-residency.ts","ifc-mixed-repeat-atlas.ts","ifc-texture-mixed-repeat-proof.ts",
  "ifc-cpu-face-pass.ts","ifc-mixed-gpu-face-plan.ts","ifc-mixed-gpu-frame.ts","ifc-mixed-gpu-preview.ts","ifc-repeat-cpu-preview.ts"];
 const pending=[...units,browser,binding,import.meta.path,...nativeModules.map(name=>resolve(root,name))],seen=new Set<string>();
 for(const file of pending){
  if(seen.has(file))continue;
  assert.ok(file.startsWith(workspace+sep),file);seen.add(file);
  const bytes=await readFile(file);
  hash.update(JSON.stringify(relative(workspace,file).split(sep).join("/"))).update(createHash("sha256").update(bytes).digest());
  if(file===import.meta.path||!/[.](?:ts|tsx|mjs|js)$/u.test(file))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)
   if(entry.fileName.startsWith("."))pending.push(local(file,entry.fileName));
 }
 return hash.digest("hex");
}

async function verify(registry:string){
 const {installed}=captureInstalledR372(),{plan}=portableRepeatViewport(installed);
 const planBytes=JSON.stringify({version:1,scope:"ifc-standalone-repeat-viewport",files:plan},null,2)+"\n";
 assert.equal(createHash("sha256").update(planBytes).digest("hex"),planPin);
 assert.equal((await inspectStandaloneIfcPages(normal)).sha256,releasePin);
 assert.equal((await readPinnedStandaloneIfcSite(auth,releasePin)).size,10);
 assert.equal(await fingerprint(),registry);
}

const [mode,expected,selection]=Bun.argv.slice(2);
if(mode==="--fingerprint")console.log(JSON.stringify({files:419,slices:slices.length,registry:await fingerprint()}));
else{
 assert.ok(mode==="--run"||mode==="--slice");
 assert.match(expected??"",/^[a-f0-9]{64}$/u);
 const indices=mode==="--run"?slices.map((_,i)=>i):[Number(selection)];
 assert.ok(indices.every(i=>Number.isInteger(i)&&i>=0&&i<slices.length));
 const registry=await fingerprint();assert.equal(registry,expected);
 await verify(registry);await normalized(journal,priorRun,predecessor);
 const outcomes:number[]=[];
 for(const index of indices){
  const {files,site,engine}=slices[index]!;
  await verify(registry);
  const env={...process.env,IFC_POC_TEST_DIR:site,IFC_POC_TEST_MANIFEST:releasePin,
   IFC_REPEAT_INSTALLED_TEST:engine?"1":undefined,IFC_SIGNED_GPU_TEST:engine==="webkit-software"?undefined:engine,
   IFC_CPU_REPEAT_TEST:engine==="webkit-software"?"1":undefined};
  const command=["repo","tools","exec","--light","bun","--","test","--preload",binding,...files];
  const run=Bun.spawn(command,{env,stdin:"inherit",stdout:"inherit",stderr:"inherit"});
  const exit=await run.exited;outcomes.push(exit);await verify(registry);
  console.log(JSON.stringify({slice:index+"/"+slices.length,candidate:site,manifestSha256:releasePin,registry,cases:files.map(file=>basename(file)),engine,exit}));
  if([130,137,143].includes(exit))process.exit(exit);
 }
 await normalized(journal,priorRun,predecessor);
 console.log(JSON.stringify({mode,candidate:normal,manifestSha256:releasePin,registry,indices,outcomes}));
 process.exitCode=outcomes.some(exit=>exit!==0)?1:0;
}
