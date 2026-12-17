import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
const original=join(import.meta.dir,"clipboard-apng-v4-stage-build.ts");
const input=await readFile(original,"utf8"),sha=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
assert.equal(sha(input),"8ac74c6a4f58410ba6bac0f8ef5ce57fa049dd12d23a90dfb6ab680e745e8f83","original runner drift");
const anchor="for (const path of [stage,capture,retained,proofPath]) await absent(path);";
assert.equal(input.split(anchor).length,2);
const tail=`
const prepare=process.argv.includes("--prepare"), finalize=process.argv.includes("--finalize");
assert.notEqual(prepare,finalize,"Choose exactly one of --prepare or --finalize");
for(const id of ["20261213T213053661Z-94597-hzxibh","20261213T213521659Z-98674-6wz5df"]){
  const state=await Bun.file(join(".cache/f/runs",id,"run.json")).json();
  assert.equal(state.id,id);
  const expectedExit=id==="20261213T213053661Z-94597-hzxibh"?1:130;
  assert.equal(state.state,"failed","Original owner not in the expected terminal state: "+id);
  assert.equal(state.exitCode,expectedExit,"Original owner exit differs from the cancelled retry trace: "+id);
}
const recovery=join(generated,"clipboard-apng-v4-recovery-stage.json");
if(prepare){
  assert(!(await import("node:fs")).existsSync(stage),"Stage directory already exists: "+stage);
  for(const path of [stage,capture,retained,proofPath,recovery])await absent(path);
  await mkdir(stage);
  for(const row of candidates){
    await mkdir(dirname(row.destination),{recursive:true});
    assert.equal(await hash(row.path),row.base,"Live base before preseed: "+row.path);
    await writeFile(row.temporary,await readFile(row.path),{flag:"wx"});
    await rename(row.temporary,row.destination);
  }
  await run(["land","checkout",stage,...candidates.map(row=>row.path)]);
  const manifestPath=join(stage,"stage.json"),manifest=await Bun.file(manifestPath).json();
  for(const row of candidates){
    assert.equal(manifest.bases[row.path],row.base,"Checkout base: "+row.path);
    assert.equal(await hash(row.destination),row.base,"Stage base: "+row.path);
    assert.equal(await hash(row.path),row.base,"Live source drift: "+row.path);
    await writeFile(row.temporary,row.source,{flag:"wx"});await rename(row.temporary,row.destination);
    assert.equal(await hash(row.destination),row.sha256,"Stage candidate: "+row.path);
  }
  await writeFile(recovery,JSON.stringify({...report,cqReceiptSha256:cq.receipt.sha256,stageManifestSha256:await hash(manifestPath),prepared:true},null,2)+"\\n",{flag:"wx"});
  console.log("[V4 RECOVERY] stage prepared; invoke directly (without a wrapping Bun process):");
  console.log("SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off repo stage cargo '"+stage+"' --store=shared --configuration=release --parallelism=1 --capture='"+capture+"' -- build --frozen --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-raster-component --lib --target wasm32-wasip2");
  process.exit(0);
}
const cargoRun=arg("--cargo-run");
assert(cargoRun&&/^\\d{8}T\\d{9}Z-\\d+-[a-z0-9]+$/.test(cargoRun),"Exact direct Cargo run required");
const state=await Bun.file(join(".cache/f/runs",cargoRun,"run.json")).json();
assert.equal(state.id,cargoRun);assert.equal(state.exitCode,0);assert(state.command.includes("repo stage cargo"),"Expected direct stage cargo run");
const prepared=await Bun.file(recovery).json();
assert.equal(prepared.prepared,true);assert.equal(prepared.candidate,report.candidate);assert.equal(prepared.cqOuterRun,cqOuterRun);assert.equal(prepared.cqInnerRun,cqInnerRun);assert.equal(prepared.cqReceiptSha256,cq.receipt.sha256);assert.deepEqual(prepared.candidates,rows);
assert.equal(await hash(join(stage,"stage.json")),prepared.stageManifestSha256,"Prepared stage manifest changed");
for(const row of candidates)assert.equal(await hash(row.destination),row.sha256,"Prepared source changed: "+row.path);
for(const path of [retained,proofPath])await absent(path);
const cap=await Bun.file(capture).json();assert.equal(cap.exit.status,0);
assert(cap.command.includes("build")&&cap.command.includes("semio-hub-raster-component")&&cap.command.includes("wasm32-wasip2")&&cap.command.includes("release"),"Wrong captured release command");
const receiptPath=resolve(cap.receipt.path);assert.equal(await hash(receiptPath),cap.receipt.sha256,"Receipt digest");
const receipt=await Bun.file(receiptPath).json();checkInputs(inputRows(receipt),rows);
for(const row of rows)assert.equal(await hash(row.path),row.base,"Live source changed: "+row.path);
const outputs=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])==="semio_hub_raster_component.wasm");assert.equal(outputs.length,1,"Wasm artifact count");
const artifact=outputs[0],source=receipt.strings[artifact.path];assert.match(artifact.sha256??"",/^[0-9a-f]{64}$/);assert.equal(await hash(source),artifact.sha256);
await copyFile(source,retained,constants.COPYFILE_EXCL);assert.equal(await hash(retained),artifact.sha256);
await writeFile(proofPath,JSON.stringify({...report,cqReceiptSha256:cq.receipt.sha256,capture,receipt:receiptPath,receiptSha256:cap.receipt.sha256,artifact:retained,artifactSha256:artifact.sha256},null,2)+"\\n",{flag:"wx"});
console.log("[V4 RECOVERY] verified receipt and exact retained Wasm",cap.receipt.sha256,artifact.sha256,"direct run",cargoRun);
console.log("[V4 RECOVERY] Stage and capture intentionally retained; cleanup is separate.");
`;
const output=input.slice(0,input.indexOf(anchor))+tail;
new Bun.Transpiler({loader:"ts"}).transformSync(output);
const destination=join(import.meta.dir,"clipboard-apng-v4-recovery.ts");
const current=await Bun.file(destination).exists();assert(!current,"Refuse overwrite "+destination);
await Bun.write(destination,output);
console.log(JSON.stringify({original:sha(input),recovery:sha(output),destination}));
