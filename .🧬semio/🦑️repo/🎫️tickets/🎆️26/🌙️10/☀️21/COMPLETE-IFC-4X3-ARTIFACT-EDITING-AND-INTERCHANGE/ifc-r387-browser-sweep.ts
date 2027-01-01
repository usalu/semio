/** 🧪 Qualifies the captured IFC successor and all preview paths changed by its source delta. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {readCapturedSolidSources} from "./ifc-r386-captured-sources.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";

const work=resolve("."),root=import.meta.dirname;
const file=(name:string)=>resolve(root,name);
export const r387Pin="5779bac266746a3afa544128662346917a5983f76c2c77f51404e247624ba185";
export const r387Plan="8c217535cee686f1d69026b40c8dd358792532b6f6b4155b933f356fe790ec80";
export const r387Prior="aebe44c0e5b0b3f59db832694eb536ba074be7cb8ff0768bef6c375395549c48";
export const r387Candidate=file("🗑️generated/batch-solid-auth");
const normal=file("🗑️generated/batch-solid-after"),bind=file("ifc-r387-regression-binding.ts");
export const r387Slices=[
 {name:"native-subdivision",files:["ifc-subdivided-planar-preview.test.ts"].map(file),preloads:[],engine:undefined},
 {name:"native-face-appearance",files:["ifc-face-styled-solid-preview.test.ts"].map(file),preloads:[],engine:undefined},
 {name:"native-shared-occurrences",files:["ifc-batched-solid-preview.test.ts"].map(file),preloads:[],engine:undefined},
 {name:"chromium-solids",files:[
  "ifc-authored-solid-app-browser.test.ts","ifc-certified-type-app-browser.test.ts","ifc-planar-line-preview-browser.test.ts",
  "ifc-subdivided-planar-preview-browser.test.ts","ifc-edited-solid-preview-browser.test.ts",
  "ifc-face-styled-solid-preview-browser.test.ts","ifc-batched-solid-preview-browser.test.ts",
 ].map(file),preloads:[bind],engine:undefined},
 {name:"chromium-textures",files:[
  "ifc-one-sided-texture-browser.test.ts","ifc-texture-pn-browser.test.ts","ifc-texture-owned-preview-browser.test.ts",
  "ifc-integrated-texture-correction.test.ts","ifc-r373-signed-browser.test.ts","ifc-r373-quarter-turn-browser.test.ts",
 ].map(file),preloads:[bind],engine:undefined},
 ...["chromium","webkit","webkit-software"].map(engine=>({name:"high-dpi-"+engine,files:[file("ifc-mixed-editor-browser.test.ts")],preloads:[bind],engine})),
];
export const r387Files=new Set(r387Slices.flatMap(row=>row.files)).size;
export const r387Heading=(path:string)=>relative(work,path).split(sep).join("/") + ":";
function resolveDependency(from:string,reference:string){
 const base=resolve(dirname(from),reference);
 const candidate=[base,base+".ts",base+".tsx",base+".json",base+".mjs",base.replace(/[.]js$/u,".ts"),resolve(base,"index.ts")]
  .find(path=>existsSync(path)&&Bun.file(path).size>0);
 assert.ok(candidate,`Missing ${reference} from ${from}`);
 return candidate;
}
export async function r387Fingerprint(){
 const sha=createHash("sha256");
 const key=(path:string)=>relative(work,path).split(sep).join("/");
 sha.update(JSON.stringify({pin:r387Pin,plan:r387Plan,predecessor:r387Prior,slices:r387Slices.map(row=>
  [row.name,row.files.map(key),row.preloads.map(key),row.engine])}));
 const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
 const tests=r387Slices.flatMap(row=>[...row.files,...row.preloads]);
 const queue=[import.meta.path,host,...new Set(tests)],seen=new Set<string>();
 for(const path of queue){
  if(seen.has(path))continue;
  seen.add(path);
  assert.ok(path.startsWith(work+sep),path);
  const bytes=await readFile(path);
  sha.update(JSON.stringify([key(path),createHash("sha256").update(bytes).digest("hex")]));
  if(!/[.](?:ts|tsx|mjs|js)$/u.test(path))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)
   if(entry.fileName.startsWith("."))queue.push(resolveDependency(path,entry.fileName));
 }
 return sha.digest("hex");
}
async function verify(registry:string){
 await readCapturedSolidSources("r387");
 await readPinnedStandaloneIfcSite(resolve("../ifc.semio-tech.com"),r387Prior);
 assert.equal((await inspectStandaloneIfcPages(normal)).sha256,r387Pin);
 assert.equal(await r387Fingerprint(),registry);
}

if(import.meta.main||Bun.argv[2]==="--run"){
 const [mode,wanted]=Bun.argv.slice(2);
 assert.ok(mode==="--fingerprint"||mode==="--run");
 const registry=await r387Fingerprint();
 await verify(registry);
 if(mode==="--fingerprint"){
  console.log(JSON.stringify({registry,uniqueFiles:r387Files,slices:r387Slices.length,plan:r387Plan,package:r387Pin}));
 }else{
  assert.equal(registry,wanted);
  const outcomes:{index:number;exit:number;cases:number;assertions:number}[]=[];
  for(const [index,slice] of r387Slices.entries()){
   const env={...process.env,IFC_POC_TEST_DIR:r387Candidate,IFC_POC_TEST_MANIFEST:r387Pin,
    IFC_SIGNED_GPU_TEST:slice.engine==="webkit-software"?undefined:slice.engine,
    IFC_CPU_REPEAT_TEST:slice.engine==="webkit-software"?"1":undefined};
   const command=["repo","tools","exec","--light","bun","--","test",...slice.preloads.flatMap(path=>["--preload",path]),...slice.files];
   const run=Bun.spawn(command,{env,stdin:"ignore",stdout:"pipe",stderr:"pipe"});
   const [stdout,stderr,exit]=await Promise.all([new Response(run.stdout).text(),new Response(run.stderr).text(),run.exited]);
   const output=stdout+"\n"+stderr;
   process.stdout.write(output);
   if([130,137,143].includes(exit))process.exit(exit);
   let outcome={index,exit,cases:0,assertions:0};
   if(exit===0){
    try{
     const evidence=parseFileEvidence(output,slice.files.map(r387Heading));
     outcome={...outcome,cases:evidence.pass,assertions:evidence.assertions};
    }catch(error){console.error(error);outcome.exit=1;}
   }
   await verify(registry);
   outcomes.push(outcome);
   console.log(JSON.stringify({slice:slice.name,registry,manifestSha256:r387Pin,files:slice.files.map(path=>basename(path)),...outcome}));
  }
  console.log(JSON.stringify({mode,registry,manifestSha256:r387Pin,plan:r387Plan,uniqueFiles:r387Files,outcomes}));
  process.exitCode=outcomes.some(item=>item.exit!==0)?1:0;
 }
}
