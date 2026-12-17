import assert from "node:assert/strict";
import {copyFile,mkdir,readFile,rm,writeFile} from "node:fs/promises";
import {constants} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {build} from "./aligned-checkpoint-v2-bundle.ts";
import {buildCancellation} from "./cancel-publication-race-candidate.ts";

const generated=join(import.meta.dir,"🗑️generated"),stage=join(generated,"a16"),port=6195;
const generation="aligned16-v3-release",capture=join(generated,generation+"-capture.json"),retained=join(generated,generation+".wasm"),proofPath=join(generated,generation+"-proof.json"),testCapture=join(generated,"aligned16-v3-native-test-capture.json");
const digest=(bytes:Uint8Array|string)=>new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const hash=async(path:string)=>digest(await readFile(path));
const absent=async(path:string)=>assert(!(await Bun.file(path).exists()),"Already exists: "+path);
const run=async(args:string[])=>{const child=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en",SEMIO_OFFLOAD:"never",SEMIO_FLEET_FETCH:"off"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0,"Failed repo "+args.join(" "));};
const runTest=async(args:string[])=>{const child=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en",SEMIO_OFFLOAD:"never",SEMIO_FLEET_FETCH:"off"},stdin:"ignore",stdout:"pipe",stderr:"inherit"});let tail="",seen=false;for await(const chunk of child.stdout){const text=new TextDecoder().decode(chunk);process.stdout.write(text);tail=(tail+text).slice(-4096);seen ||= /test jobs_operation_progress::cancellation_publication_race_tests::publication_won_is_explicit \.\.\. ok/.test(tail);}assert.equal(await child.exited,0,"Native helper command failed");assert(seen,"Native helper did not report its exact passing test");};
const previous=await Bun.file(join(generated,"aligned16-v2-release-proof.json")).json();
assert.equal(previous.candidate,"aligned16-v2");assert.equal(previous.port,6194);
assert.equal(await hash(previous.receipt),previous.receiptSha256,"V2 receipt changed");assert.equal(await hash(previous.artifact),previous.artifactSha256,"V2 retained artifact changed");
const priorReceipt=await Bun.file(previous.receipt).json();
const normalize=(s:string)=>s.replaceAll("\\","/");
const priorInputs=priorReceipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalize(priorReceipt.strings[row[0]]),sha256:row[2]}));
const bundle=await build(),runtime=[...bundle.changed].filter(([path])=>!path.includes("🧪️tests"));assert.equal(runtime.length,4);
for(const [path,candidate] of runtime){const previousRow=previous.candidates.find((row:{path:string})=>row.path===path);assert(previousRow,"missing V2 receipt candidate: "+path);assert.equal(digest(candidate),previousRow.sha256,"V2 candidate drift: "+path);assert.equal(await hash(path),previousRow.base,"V2 live baseline drift: "+path);const matches=priorInputs.filter((row:{path:string})=>row.path.endsWith("/"+normalize(path)));assert.equal(matches.length,1,"V2 compiler input count: "+path);assert.equal(matches[0].sha256,previousRow.sha256,"V2 compiler input mismatch: "+path);}
const native=await buildCancellation();assert.equal(digest(native.green),"ef1c4dac85c5f4526055c4813d3fd94ae39423f532a4412c85fc9aee1d3a452a");assert.equal(digest(native.fixture),"2ed27c1421e6928dbe13dbfdb5c59e1045b30341fe7ebe05700006bc5ac572c0");
assert(!bundle.changed.has(native.path),"V2 and native source overlap");
const combined=[...runtime,[native.path,native.green] as [string,string]],candidates=combined.map(([path,value])=>({path,sha256:digest(value),base:path===native.path?digest(native.original):bundle.expected.get(path)}));
const selected=process.argv.includes("--test")?combined.filter(([path])=>path===native.path):combined;
for(const [path] of selected)assert(resolve(stage,"tree",path).length<=256,"stage path exceeds 256 characters: "+path);
assert(resolve(stage,"tree",native.fixturePath).length<=256,"stage fixture exceeds 256 characters");
const report={candidate:"aligned16-v3",port,v2Receipt:previous.receiptSha256,v2Artifact:previous.artifactSha256,candidates,fixture:{path:native.fixturePath,sha256:digest(native.fixture)},testCommand:["test","--frozen","--manifest-path","Cargo.toml","-p","semio-plugin-instance-jobs","--lib","jobs_operation_progress::cancellation_publication_race_tests::publication_won_is_explicit","--","--exact"]};
if(process.argv.includes("--check")){console.log(JSON.stringify(report,null,2));process.exit(0);}
await mkdir(generated,{recursive:true});await absent(stage);await absent(process.argv.includes("--test")?testCapture:capture);if(!process.argv.includes("--test")){await absent(retained);await absent(proofPath);}
await mkdir(stage);
try{
  await run(["land","checkout",stage,...selected.map(([path])=>path)]);
  for(const [path,value] of selected){const staged=join(stage,"tree",path),item=candidates.find(row=>row.path===path)!;assert.equal(await hash(staged),item.base,"staged base: "+path);await writeFile(staged,value);assert.equal(await hash(staged),item.sha256,"staged candidate: "+path);}
  const fixture=join(stage,"tree",native.fixturePath);await mkdir(dirname(fixture),{recursive:true});await writeFile(fixture,native.fixture,{flag:"wx"});assert.equal(await hash(fixture),digest(native.fixture));
  if(process.argv.includes("--test")){
    await runTest(["stage","cargo",stage,"--store=shared","--configuration=prototype","--parallelism=1","--capture="+testCapture,"--",...report.testCommand]);
    const cap=await Bun.file(testCapture).json();assert.equal(cap.exit.status,0);assert.equal(await hash(resolve(cap.receipt.path)),cap.receipt.sha256,"test receipt digest");
    const receipt=await Bun.file(resolve(cap.receipt.path)).json(),inputs=receipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalize(receipt.strings[row[0]]),sha256:row[2]}));
    for(const item of [{path:native.path,sha256:digest(native.green)},{path:native.fixturePath,sha256:digest(native.fixture)}]){const matches=inputs.filter((row:{path:string})=>row.path.endsWith("/"+normalize(item.path)));assert.equal(matches.length,1,"test source receipt count: "+item.path);assert.equal(matches[0].sha256,item.sha256,"test source receipt: "+item.path);}
    console.log("[ALIGNED16 V3] Native helper receipt",cap.receipt.sha256);process.exitCode=0;
  }else{
    await run(["stage","cargo",stage,"--store=shared","--configuration=release","--parallelism=1","--capture="+capture,"--","build","--frozen","--manifest-path","🌎️hub/Cargo.toml","-p","semio-hub-raster-component","--lib","--target","wasm32-wasip2"]);
    const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);const receiptPath=resolve(cap.receipt.path);assert.equal(await hash(receiptPath),cap.receipt.sha256,"receipt digest");const receipt=await Bun.file(receiptPath).json();
    const inputs=receipt.inputs.filter((row:any[])=>row[1]==="file").map((row:any[])=>({path:normalize(receipt.strings[row[0]]),sha256:row[2]}));
    for(const item of candidates){const matches=inputs.filter((row:{path:string})=>row.path.endsWith("/"+normalize(item.path)));assert.equal(matches.length,1,"compiler input count: "+item.path);assert.equal(matches[0].sha256,item.sha256,"compiler input: "+item.path);assert.equal(await hash(item.path),item.base,"live source changed: "+item.path);}
    const outputs=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])==="semio_hub_raster_component.wasm");assert.equal(outputs.length,1,"Wasm artifact count");const artifact=outputs[0],source=receipt.strings[artifact.path];assert.match(artifact.sha256??"",/^[0-9a-f]{64}$/);assert.equal(await hash(source),artifact.sha256);await copyFile(source,retained,constants.COPYFILE_EXCL);assert.equal(await hash(retained),artifact.sha256);
    await writeFile(proofPath,JSON.stringify({...report,capture,receipt:receiptPath,receiptSha256:cap.receipt.sha256,artifact:retained,artifactSha256:artifact.sha256},null,2)+"\n",{flag:"wx"});console.log("[ALIGNED16 V3] receipt and exact retained Wasm",cap.receipt.sha256,artifact.sha256);
  }
}finally{await rm(stage,{recursive:true,force:true});}
