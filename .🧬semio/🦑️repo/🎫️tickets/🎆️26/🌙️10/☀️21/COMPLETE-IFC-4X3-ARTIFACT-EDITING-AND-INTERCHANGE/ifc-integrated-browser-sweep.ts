/** 🧪 Qualifies the integrated preview against the inherited and successor browser journeys. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {basename,dirname,relative,resolve,sep} from "node:path";
import ts from "typescript";
import {integratedEvidenceSlices as slices,integratedCandidate as auth,integratedNormal as normal,integratedPin as pin,integratedPlan as planPin} from "./ifc-integrated-release-evidence.ts";
import {integratedIfcPreview} from "./ifc-r378-integrated-preview.ts";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {parseFileEvidence} from "./ifc-file-evidence-parser.ts";

const workspace=resolve(".");
const predecessor="97b053b2a090ff9f150721fb2913cb5682a145c2dcfe8707c190eb4b9e7911f4";
const files=new Set(slices.flatMap(slice=>slice.files));
const hash=(text:string|Uint8Array)=>createHash("sha256").update(text).digest("hex");
const key=(path:string)=>relative(workspace,path).split(sep).join("/");
function dependency(from:string,reference:string){
 const base=resolve(dirname(from),reference);
 const candidate=[base,base+".ts",base+".tsx",base+".json",base+".mjs",base.replace(/[.]js$/u,".ts"),resolve(base,"index.ts")]
  .find(path=>existsSync(path)&&Bun.file(path).size>0);
 assert.ok(candidate,`Missing ${reference} from ${from}`);
 return candidate;
}
async function fingerprint(){
 const digest=createHash("sha256");
 digest.update(JSON.stringify({pin,planPin,predecessor,slices:slices.map(({files,candidate,engine,preloads})=>
  [files.map(key),basename(candidate),engine,preloads.map(key)])}));
 const pending=[import.meta.path,...new Set(slices.flatMap(slice=>[...slice.files,...slice.preloads]))],seen=new Set<string>();
 for(const path of pending){
  if(seen.has(path))continue;
  seen.add(path);
  assert.ok(path.startsWith(workspace+sep),path);
  const bytes=await readFile(path);
  digest.update(JSON.stringify([key(path),hash(bytes)]));
  if(!/[.](?:ts|tsx|mjs|js)$/u.test(path))continue;
  for(const entry of ts.preProcessFile(bytes.toString("utf8"),true,true).importedFiles)
   if(entry.fileName.startsWith("."))pending.push(dependency(path,entry.fileName));
 }
 return digest.digest("hex");
}
async function verify(registry:string){
 const {plan}=await integratedIfcPreview();
 const payload=JSON.stringify({version:1,scope:"ifc-standalone-integrated-preview",files:plan},null,2)+"\n";
 assert.equal(hash(payload),planPin);
 assert.equal((await inspectStandaloneIfcPages(normal)).sha256,pin);
 assert.equal((await readPinnedStandaloneIfcSite(auth,pin)).size,10);
 assert.equal((await readPinnedStandaloneIfcSite(resolve("../ifc.semio-tech.com"),predecessor)).size,10);
 assert.equal(await fingerprint(),registry);
}

const [mode,expected,selection]=Bun.argv.slice(2);
assert.ok(mode==="--fingerprint"||mode==="--registry"||mode==="--slice"||mode==="--run");
const registry=await fingerprint();
if(mode==="--fingerprint"||mode==="--registry"){
 if(mode==="--fingerprint")await verify(registry);
 console.log(JSON.stringify({registry,uniqueFiles:files.size,slices:slices.length,plan:planPin,package:pin}));
}else{
 assert.equal(registry,expected);
 const indices=mode==="--run"?slices.map((_,i)=>i):[Number(selection)];
 assert.ok(indices.every(index=>Number.isInteger(index)&&index>=0&&index<slices.length));
 const outcomes:{index:number;exit:number;cases:number;assertions:number}[]=[];
 await verify(registry);
 for(const index of indices){
  const slice=slices[index]!;
  const env={...process.env,IFC_POC_TEST_DIR:slice.candidate,IFC_POC_TEST_MANIFEST:pin,
   IFC_SIGNED_GPU_TEST:slice.engine==="webkit-software"?undefined:slice.engine,
   IFC_CPU_REPEAT_TEST:slice.engine==="webkit-software"?"1":undefined};
  const command=["repo","tools","exec","--light","bun","--","test",...slice.preloads.flatMap(path=>["--preload",path]),...slice.files];
  const run=Bun.spawn(command,{env,stdin:"ignore",stdout:"pipe",stderr:"pipe"});
  const [out,err,exit]=await Promise.all([new Response(run.stdout).text(),new Response(run.stderr).text(),run.exited]);
  const output=out+"\n"+err;
  process.stdout.write(output);
  if([130,137,143].includes(exit))process.exit(exit);
  let result={index,exit,cases:0,assertions:0};
  if(exit===0){
   try{
    const evidence=parseFileEvidence(output,slice.files.map(path=>key(path)+":"));
    result={...result,cases:evidence.pass,assertions:evidence.assertions};
   }catch(error){console.error(error);result.exit=1;}
  }
  outcomes.push(result);
  await verify(registry);
  console.log(JSON.stringify({slice:index+"/"+slices.length,candidate:slice.candidate,registry,manifestSha256:pin,
   files:slice.files.map(path=>basename(path)),engine:slice.engine,...result}));
 }
 console.log(JSON.stringify({mode,registry,manifestSha256:pin,plan:planPin,uniqueFiles:files.size,outcomes}));
 process.exitCode=outcomes.some(item=>item.exit!==0)?1:0;
}
