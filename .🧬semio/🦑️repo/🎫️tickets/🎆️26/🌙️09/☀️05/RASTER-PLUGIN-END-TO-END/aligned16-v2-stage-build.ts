import assert from "node:assert/strict";
import {copyFile,mkdir,readFile,rm,writeFile} from "node:fs/promises";
import {constants} from "node:fs";
import {basename,join,resolve} from "node:path";
import {build} from "./aligned-checkpoint-v2-bundle.ts";

const generated=join(import.meta.dir,"🗑️generated"),stage=join(generated,"a16"),capture=join(generated,"aligned16-v2-release-capture.json"),retained=join(generated,"aligned16-v2-release.wasm"),proofPath=join(generated,"aligned16-v2-release-proof.json");
const port=6194,stem="semio_hub_raster_component.wasm";
const digest=(bytes:Uint8Array|string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const hash=async(path:string)=>digest(await readFile(path));
const absent=async(path:string)=>assert(!(await Bun.file(path).exists()),"Already exists: "+path);
const run=async(args:string[])=>{const child=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en",SEMIO_OFFLOAD:"never",SEMIO_FLEET_FETCH:"off"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0,"Failed repo "+args.join(" "));};
const bundle=await build();
const runtime=[...bundle.changed].filter(([path])=>!path.includes("🧪️tests"));
assert.equal(runtime.length,4,"exact runtime candidate");
for(const [path,candidate] of bundle.changed){assert.equal(await hash(path),digest(bundle.originals.get(path)!),"live base changed: "+path);assert.notEqual(digest(candidate),digest(bundle.originals.get(path)!),"candidate unchanged: "+path);}
const fixture=[...bundle.changed].find(([path])=>path.endsWith("execution.json"))?.[1];
const nativeTest=[...bundle.changed].find(([path])=>path.includes("wire-and-action-bridge-laws"))?.[1];
assert(fixture&&nativeTest);const selection=JSON.parse(fixture);
assert.equal(selection.checkpointEverySteps,16);assert.equal(selection.progressEverySteps,16);
assert(nativeTest.includes('selection.checkpoint_every_steps,selection_execution["checkpointEverySteps"]'));
assert(nativeTest.includes('selection.progress_every_steps,selection_execution["progressEverySteps"]'));
for(const [path] of runtime)assert(resolve(stage,"tree",path).length<=256,"stage path exceeds 256 characters: "+path);
const candidates=runtime.map(([path,bytes])=>({path,sha256:digest(bytes),base:bundle.expected.get(path)}));
if(process.argv.includes("--check")){console.log(JSON.stringify({candidate:"aligned16-v2",port,candidates,nativeFixtureAnchors:"validated in memory; not compiled"},null,2));process.exit(0);}
await mkdir(generated,{recursive:true});for(const path of [capture,retained,proofPath])await absent(path);
try { await mkdir(stage); } catch(error) { if((error as NodeJS.ErrnoException).code==="EEXIST")throw Error("Stage already exists: "+stage);throw error; }
try {
  await run(["land","checkout",stage,...runtime.map(([path])=>path)]);
  for(const [path,bytes] of runtime){const staged=join(stage,"tree",path);assert.equal(await hash(staged),digest(bundle.originals.get(path)!),"staged base: "+path);await writeFile(staged,bytes);assert.equal(await hash(staged),digest(bytes),"staged candidate: "+path);}
  await run(["stage","cargo",stage,"--store=shared","--configuration=release","--parallelism=1","--capture="+capture,"--","build","--frozen","--manifest-path","🌎️hub/Cargo.toml","-p","semio-hub-raster-component","--lib","--target","wasm32-wasip2"]);
  const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);
  const receiptPath=resolve(cap.receipt.path);assert.equal(await hash(receiptPath),cap.receipt.sha256,"receipt digest");const receipt=await Bun.file(receiptPath).json();
  const normalize=(s:string)=>s.replaceAll("\\","/");
  const inputs=receipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalize(receipt.strings[row[0]]),sha256:row[2]}));
  for(const item of candidates){const suffix="/"+normalize(item.path),matches=inputs.filter((row:{path:string})=>row.path.endsWith(suffix));assert.equal(matches.length,1,"source receipt count: "+item.path);assert.equal(matches[0].sha256,item.sha256,"compiler input: "+item.path);assert.equal(await hash(item.path),item.base,"live source changed: "+item.path);}
  const outputs=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])===stem);assert.equal(outputs.length,1,"Wasm artifact count");
  const artifact=outputs[0],source=receipt.strings[artifact.path];assert.match(artifact.sha256??"",/^[0-9a-f]{64}$/);assert.equal(await hash(source),artifact.sha256,"artifact changed after capture");
  await copyFile(source,retained,constants.COPYFILE_EXCL);assert.equal(await hash(retained),artifact.sha256,"retained Wasm digest");
  await writeFile(proofPath,JSON.stringify({candidate:"aligned16-v2",port,capture,receipt:receiptPath,receiptSha256:cap.receipt.sha256,artifact:retained,artifactSha256:artifact.sha256,candidates,nativeFixtureAnchors:"validated in memory; not compiled"},null,2)+"\n",{flag:"wx"});
  console.log("[ALIGNED16 V2] receipt and exact retained Wasm",cap.receipt.sha256,artifact.sha256);
} finally { await rm(stage,{recursive:true,force:true}); }
