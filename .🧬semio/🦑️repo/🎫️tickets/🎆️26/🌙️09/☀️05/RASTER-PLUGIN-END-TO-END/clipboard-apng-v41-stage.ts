import assert from "node:assert/strict";
import { copyFile, mkdir, readFile, rename, writeFile } from "node:fs/promises";
import { constants } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";

const generated=join(import.meta.dir,"🗑️generated"),stage=join(generated,"a16");
const stem="clipboard-apng-v41-release",capture=join(generated,stem+"-capture.json");
const artifact=join(generated,stem+".wasm"),proofPath=join(generated,stem+"-proof.json");
const preparedPath=join(generated,stem+"-prepared.json"),manifestPath=join(stage,"stage.json");
const candidatePath=join(import.meta.dir,"clipboard-apng-v41-candidate.ts");
const inputPath=join(import.meta.dir,"clipboard-apng-v41-inputs.json");
const v4Path=join(generated,"clipboard-apng-v4-release-proof.json");
const sha=(data:Uint8Array|string)=>new Bun.CryptoHasher("sha256").update(data).digest("hex");
const hash=async(p:string)=>sha(await readFile(p));
const exists=async(p:string)=>await Bun.file(p).exists();
const normalize=(p:string)=>p.replaceAll("\\","/");
const rowsOf=(r:any)=>r.inputs.filter((x:any[])=>x[1]==="file").map((x:any[])=>({path:normalize(r.strings[x[0]]),sha256:x[2]}));
function verifyInputs(inputs:{path:string;sha256:string}[], rows:{path:string;sha256:string}[]) {
  for(const row of rows){const found=inputs.filter(x=>x.path.endsWith("/"+normalize(row.path)));assert.equal(found.length,1,"Compiler input count: "+row.path);assert.equal(found[0].sha256,row.sha256,"Compiler input mismatch: "+row.path);}
}
async function absent(p:string){assert(!(await exists(p)),"Already exists: "+p);}
async function repo(args:string[]) {const child=Bun.spawn(["repo",...args],{env:{...Bun.env,SEMIO_LANGUAGE:"en",SEMIO_OFFLOAD:"never",SEMIO_FLEET_FETCH:"off"},stdin:"ignore",stdout:"inherit",stderr:"inherit"});assert.equal(await child.exited,0,"Repo command failed");}
const check=process.argv.includes("--check"),strict=process.argv.includes("--strict-check"),prepare=process.argv.includes("--prepare"),finalize=process.argv.includes("--finalize");
assert.equal(Number(check)+Number(strict)+Number(prepare)+Number(finalize),1,"Choose exactly one mode");
const v4=await Bun.file(v4Path).json();
assert.equal(v4.candidate,"clipboard-apng-v4");assert.equal(v4.port,6196);
assert.equal(v4.receiptSha256,"ca78784e219a3755f0af746f5b088f489c7dd5be9a47a4dc0b4d7889d986f83e");
assert.equal(v4.artifactSha256,"b292155db29a843a989130690b81ebcdf8cd6e2d45d16fb41c4580c9c602758f");
assert.equal(await hash(v4.receipt),v4.receiptSha256);assert.equal(await hash(v4.artifact),v4.artifactSha256);
const oldCapture=await Bun.file(v4.capture).json();assert.equal(oldCapture.exit.status,0);assert.equal(oldCapture.receipt.sha256,v4.receiptSha256);assert.equal(resolve(oldCapture.receipt.path),resolve(v4.receipt));
assert.equal(v4.candidates.length,10);assert.equal(new Set(v4.candidates.map((r:any)=>r.path)).size,10);
verifyInputs(rowsOf(await Bun.file(v4.receipt).json()),v4.candidates);
for(const id of ["20261213T224134381Z-39816-zqotyg","20261213T224320977Z-40596-qyru4t"]){const state=await Bun.file(join(".cache/f/runs",id,"run.json")).json();assert.equal(state.exitCode,0,"V4 prior owner not successfully terminal: "+id);}
const v4Stage=v4.candidates.filter((r:any)=>r.base!==r.sha256);
assert.equal(v4Stage.length,5);
const preparedRecord=finalize?await Bun.file(preparedPath).json():null;
const priorManifest=finalize?preparedRecord.priorManifest:await readFile(manifestPath,"utf8"),prior=JSON.parse(priorManifest);
assert.equal(prior.id,"a16");assert.equal(prior.lane,"agent");assert.deepEqual(prior.deletes,[]);
const priorPaths=Object.keys(prior.bases).sort(),expectedPaths=v4Stage.map((r:any)=>r.path).sort();
assert.deepEqual(priorPaths,expectedPaths,"Warm stage contains unexpected paths");
const current=await Promise.all(v4Stage.map((r:any)=>hash(r.path)));
const pre=v4Stage.every((r:any,i:number)=>current[i]===r.base);
const promoted=v4Stage.every((r:any,i:number)=>current[i]===r.sha256);
assert(pre!==promoted,"Live V4 is mixed, changed or ambiguous");
for(const r of v4.candidates.filter((r:any)=>r.base===r.sha256))assert.equal(await hash(r.path),r.sha256,"Unchanged V4 input drift");
const v4Sources:Map<string,string>=pre?await buildPasteAnimatedPublication():new Map();
if(pre){assert.equal(v4Sources.size,5);for(const r of v4Stage)assert.equal(sha(v4Sources.get(r.path)??""),r.sha256,"V4 source re-creation");}
else for(const r of v4Stage)v4Sources.set(r.path,await readFile(r.path,"utf8"));
for(const r of v4.candidates.filter((r:any)=>r.base===r.sha256))v4Sources.set(r.path,await readFile(r.path,"utf8"));
if(check&&(!(await exists(candidatePath))||!(await exists(inputPath)))) {
  for(const r of v4Stage){assert.equal(prior.bases[r.path],r.base);assert.equal(await hash(join(stage,"tree",r.path)),r.sha256,"Warm V4 stage drift");}
  console.log(JSON.stringify({check:"V4 baseline only",candidateAvailable:false,port:6198,sourceState:promoted?"promoted":"prepromotion",receipt:v4.receiptSha256}));process.exit(0);
}
assert(await exists(candidatePath)&&await exists(inputPath),"V4.1 candidate and pinned input manifest unavailable");
const spec=await Bun.file(inputPath).json();
assert.equal(spec.version,1);assert(Array.isArray(spec.sources));assert.equal(new Set(spec.sources.map((r:any)=>r.path)).size,spec.sources.length);
const {buildV41SourcesV1}=await import(candidatePath);
assert.equal(typeof buildV41SourcesV1,"function");
const changed:Map<string,string>=await buildV41SourcesV1(v4Sources);
assert(changed instanceof Map);assert.equal(changed.size,spec.sources.length);
for(const row of spec.sources) {
  assert(typeof row.path==="string"&&/^[0-9a-f]{64}$/.test(row.base)&&/^[0-9a-f]{64}$/.test(row.sha256));
  const content=changed.get(row.path);assert(typeof content==="string");assert.equal(sha(content),row.sha256,"Candidate digest: "+row.path);
  const old=v4.candidates.find((r:any)=>r.path===row.path);
  if(old)assert.equal(row.base,old.sha256,"Candidate must start from exact V4 input");
  else assert.equal(await hash(row.path),row.base,"Additional input preimage");
  const dest=resolve(stage,"tree",row.path);
  assert(dest.length<=256&&join(dirname(dest),".s").length<=256,"Stage path too long: "+row.path);
}
const extra=spec.sources.filter((row:any)=>!v4.candidates.some((r:any)=>r.path===row.path));
assert.equal(extra.length,1,"Expected exactly one additional source");
const finalRows=v4.candidates.map((r:any)=>{const change=spec.sources.find((x:any)=>x.path===r.path);return {path:r.path,base:promoted?r.sha256:r.base,sha256:change?.sha256??r.sha256};});
finalRows.push({path:extra[0].path,base:extra[0].base,sha256:extra[0].sha256});
assert.equal(finalRows.length,11);assert.equal(new Set(finalRows.map((r:any)=>r.path)).size,11);
const generatorSha256=Object.fromEntries(await Promise.all(["clipboard-apng-v41-candidate.ts","chooser-animated-fault-candidate.ts","clipboard-apng-construction-fix.ts"].map(async name=>[name,await hash(join(import.meta.dir,name))])));
const summary={candidate:"clipboard-apng-v41",port:6198,v4Proof:v4Path,v4ReceiptSha256:v4.receiptSha256,v4ArtifactSha256:v4.artifactSha256,sourceState:promoted?"promoted":"prepromotion",generatorSha256,inputManifestSha256:await hash(inputPath),candidates:finalRows};
if(check||strict) {
  for(const r of v4Stage){assert.equal(prior.bases[r.path],r.base);assert.equal(await hash(join(stage,"tree",r.path)),r.sha256,"Warm V4 stage drift");}
  assert(!(await exists(join(stage,"tree",extra[0].path))),"Extra candidate already staged");
  console.log(JSON.stringify({...summary,strict:true},null,2));process.exit(0);
}
if(prepare) {
  for(const p of [preparedPath,capture,artifact,proofPath])await absent(p);
  for(const r of v4Stage){assert.equal(prior.bases[r.path],r.base);assert.equal(await hash(join(stage,"tree",r.path)),r.sha256,"Warm V4 stage drift");}
  const custody={phase:"preparing",summary,changes:spec.sources,priorManifest,stage:resolve(stage),candidateSha256:await hash(candidatePath),specSha256:await hash(inputPath)};
  await writeFile(preparedPath,JSON.stringify(custody,null,2)+"\n",{flag:"wx"});
  const additions=spec.sources.filter((row:any)=>!(row.path in prior.bases));
  assert(additions.some((row:any)=>row.path===extra[0].path));
  for(const row of additions){const dest=resolve(stage,"tree",row.path),tmp=join(dirname(dest),".s");await absent(dest);assert.equal(await hash(row.path),row.base,"New stage source preimage");await mkdir(dirname(dest),{recursive:true});await writeFile(tmp,await readFile(row.path),{flag:"wx"});await rename(tmp,dest);}
  await repo(["land","checkout",stage,...additions.map((row:any)=>row.path)]);
  const manifest=await Bun.file(manifestPath).json();
  assert.equal(manifest.id,"a16");assert.equal(manifest.lane,"agent");
  for(const row of additions)assert.equal(manifest.bases[row.path],row.base);
  for(const row of spec.sources){const out=resolve(stage,"tree",row.path),tmp=join(dirname(out),".s");assert.equal(await hash(out),row.base,"Preimage changed in warm stage: "+row.path);await writeFile(tmp,changed.get(row.path)!,{flag:"wx"});await rename(tmp,out);assert.equal(await hash(out),row.sha256);}
  const prepared={...custody,phase:"ready",stageManifestSha256:await hash(manifestPath)};
  const preparedTemporary=join(dirname(preparedPath),".v41-prepared");
  await writeFile(preparedTemporary,JSON.stringify(prepared,null,2)+"\n",{flag:"wx"});
  assert.equal((await Bun.file(preparedPath).json()).phase,"preparing");
  await rename(preparedTemporary,preparedPath);
  const quote=(s:string)=>{assert(!s.includes("'"));return "'"+s+"'";};
  const args=["repo","stage","cargo",stage,"--store=shared","--configuration=release","--parallelism=1","--capture="+capture,"--","build","--frozen","--manifest-path","🌎️hub/Cargo.toml","-p","semio-hub-raster-component","--lib","--target","wasm32-wasip2"];
  console.log("[V4.1] direct managed build: SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off "+args.map(quote).join(" "));process.exit(0);
}
await absent(artifact);await absent(proofPath);
const prepared=preparedRecord;assert.equal(prepared.phase,"ready","Preparation did not finish");assert.equal(prepared.stage,resolve(stage));assert.deepEqual(prepared.summary,summary);assert.deepEqual(prepared.changes,spec.sources);
assert.equal(await hash(candidatePath),prepared.candidateSha256);assert.equal(await hash(inputPath),prepared.specSha256);assert.equal(await hash(manifestPath),prepared.stageManifestSha256);
for(const row of finalRows){assert.equal(await hash(row.path),row.base,"Live source drift: "+row.path);const stageFile=join(stage,"tree",row.path);if(await exists(stageFile))assert.equal(await hash(stageFile),row.sha256,"Stage source drift: "+row.path);}
const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);
const canonical=(args:string[])=>args.map((x,i)=>i>0&&args[i-1]==="--manifest-path"?"<overlay>/🌎️hub/Cargo.toml":x);
assert.deepEqual(canonical(cap.command),canonical(oldCapture.command),"Release command differs from V4");
const receipt=resolve(cap.receipt.path);assert.equal(await hash(receipt),cap.receipt.sha256);const data=await Bun.file(receipt).json();verifyInputs(rowsOf(data),finalRows);
const outputs=data.units.flatMap((u:any)=>u.artifacts??[]).filter((x:any)=>basename(data.strings[x.path])==="semio_hub_raster_component.wasm");assert.equal(outputs.length,1);
const result=outputs[0],path=data.strings[result.path];assert.match(result.sha256??"",/^[0-9a-f]{64}$/);assert.equal(await hash(path),result.sha256);
await copyFile(path,artifact,constants.COPYFILE_EXCL);assert.equal(await hash(artifact),result.sha256);
await writeFile(proofPath,JSON.stringify({...summary,capture,receipt,receiptSha256:cap.receipt.sha256,artifact,artifactSha256:result.sha256},null,2)+"\n",{flag:"wx"});
console.log("[V4.1] retained receipt and artifact",cap.receipt.sha256,result.sha256);
