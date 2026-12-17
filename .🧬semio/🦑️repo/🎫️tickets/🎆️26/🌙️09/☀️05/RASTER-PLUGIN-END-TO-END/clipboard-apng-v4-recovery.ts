import assert from "node:assert/strict";
import { copyFile, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { constants } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";

const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, "a16");
const generation = "clipboard-apng-v4-release";
const capture = join(generated, generation + "-capture.json");
const retained = join(generated, generation + ".wasm");
const proofPath = join(generated, generation + "-proof.json");
const cqCapture = join(generated, "cq-verified-capture.json");
const cqStage = join(generated, "cq");
const cqOverlay = "/Users/ueli/.lv/o/3f08/st-agent-50c46e";
const sha = (data: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
const hash = async (path: string) => sha(await readFile(path));
const normalize = (path: string) => path.replaceAll("\\", "/");
const inputRows = (receipt: any) => receipt.inputs.filter((row: any[]) => row[1] === "file")
  .map((row: any[]) => ({ path: normalize(receipt.strings[row[0]]), sha256: row[2] }));
const checkInputs = (inputs: {path:string;sha256:string}[], rows: {path:string;sha256:string}[]) => {
  for (const row of rows) {
    const matches = inputs.filter(input => input.path.endsWith("/" + normalize(row.path)));
    assert.equal(matches.length, 1, "Compiler input count: " + row.path);
    assert.equal(matches[0].sha256, row.sha256, "Compiler input digest: " + row.path);
  }
};
const absent = async (path: string) => assert(!(await Bun.file(path).exists()), "Already exists: " + path);
const run = async (args: string[]) => {
  const child = Bun.spawn(["repo", ...args], {env: {...Bun.env, SEMIO_LANGUAGE:"en", SEMIO_OFFLOAD:"never", SEMIO_FLEET_FETCH:"off"}, stdin:"ignore", stdout:"inherit", stderr:"inherit"});
  assert.equal(await child.exited, 0, "Failed repo " + args.join(" "));
};

const v3 = await Bun.file(join(generated, "aligned16-v3-release-proof.json")).json();
assert.equal(v3.candidate, "aligned16-v3");
assert.equal(v3.port, 6195);
assert.equal(v3.artifactSha256, "6eb7988ace46f1d632e2184911bcb4bffebf828d7771900fa1e12c6f7de8f5fc");
assert.equal(v3.receiptSha256, "4a953ff13a247cb29db810767e40544ba27eb936ffb4269c99d8b9291a7708e3");
assert.equal(await hash(v3.artifact), v3.artifactSha256);
assert.equal(await hash(v3.receipt), v3.receiptSha256);
assert.equal(v3.candidates.length, 5);
const priorReceipt = await Bun.file(v3.receipt).json();
checkInputs(inputRows(priorReceipt), v3.candidates);
const prior = [];
for (const row of v3.candidates) {
  assert.equal(await hash(row.path), row.sha256, "Promoted V3 source drift: " + row.path);
  prior.push({path:row.path, base:row.sha256, sha256:row.sha256});
}

const changes = await buildPasteAnimatedPublication();
assert.equal(changes.size, 5);
const expected = new Set([
  "b74bc4137fef2c21d11e681b28437ce1671282ec9ff9262555ad1d839487c2bf",
  "38da95ba655c99c89f99ab2652384a7f7ceb4af7dd36c19bf3f01ceaede9bdca",
  "904b6a0f715ff6a8bac3f37788058f41009d315adc25bd66a1e23b8526748f5a",
  "862828a4a6c7009dd13e8b3753b301a46ae298dac395a11a1912270645b5e206",
  "ac250a43d0d3d4d6554c58c7959ac156912afb1f5f30e811ddc55a936ff4dd2f",
]);
const cqManifest = await Bun.file(join(cqStage, "stage.json")).json();
assert.equal(cqManifest.id, "cq");
const candidates = [];
for (const [path, source] of changes) {
  assert(!prior.some(row => row.path === path), "Overlapping V3 and CQ path: " + path);
  const base = await hash(path), candidate = sha(source);
  assert(expected.delete(candidate), "Unexpected candidate: " + path);
  assert.equal(cqManifest.bases[path], base, "CQ manifest baseline: " + path);
  assert.equal(await hash(join(cqStage,"tree",path)), candidate, "CQ staged candidate: " + path);
  assert.equal(await hash(join(cqOverlay,path)), candidate, "CQ held compiler overlay: " + path);
  const destination = resolve(stage,"tree",path), temporary = join(dirname(destination),".s");
  assert(destination.length <= 256 && temporary.length <= 256, "Stage path too long: " + path);
  candidates.push({path, base, sha256:candidate, source, destination, temporary});
}
assert.equal(expected.size, 0);
const rows = [...prior, ...candidates.map(({path,base,sha256}) => ({path,base,sha256}))];
assert.equal(new Set(rows.map(row=>row.path)).size, 10);
const arg = (name:string) => process.argv.find(item=>item.startsWith(name+"="))?.slice(name.length+1);
const cqOuterRun=arg("--cq-outer"), cqInnerRun=arg("--cq-inner");
const checkOnly=process.argv.includes("--check");
if(cqOuterRun!==undefined || cqInnerRun!==undefined || !checkOnly) {
  assert(cqOuterRun && cqInnerRun && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(cqOuterRun) && /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(cqInnerRun));
}
const report = {cqOuterRun,cqInnerRun,candidate:"clipboard-apng-v4", port:6196, v3Receipt:v3.receiptSha256, v3Artifact:v3.artifactSha256, cqCapture, candidates:rows};
if (checkOnly && !cqOuterRun && !cqInnerRun) {
  console.log(JSON.stringify({...report, cqCaptureReady:await Bun.file(cqCapture).exists()}, null, 2));
  process.exit(0);
}

for (const id of [cqOuterRun!,cqInnerRun!]) {
  const state = await Bun.file(join(".cache/f/runs",id,"run.json")).json();
  assert.equal(state.exitCode, 0, "CQ test run incomplete or failed: " + id);
}
const cq = await Bun.file(cqCapture).json();
assert.equal(cq.exit.status,0,"CQ typecheck failed");
assert(cq.command.includes("check") && cq.command.includes("semio-s-artifact-raster-raster-editor"),"Wrong CQ check command");
assert(cq.command.some((arg:string) => arg.startsWith(cqOverlay + "/")), "CQ command does not bind held overlay");
const cqReceipt = resolve(cq.receipt.path);
assert.equal(await hash(cqReceipt),cq.receipt.sha256,"CQ receipt digest");
const cqInputs = inputRows(await Bun.file(cqReceipt).json());
for (const row of candidates) {
  const matches = cqInputs.filter(input=>input.path.endsWith("/"+normalize(row.path)));
  assert(matches.length <= 1, "Ambiguous CQ compiler input: " + row.path);
  if(matches.length === 1) assert.equal(matches[0].sha256,row.sha256,"CQ compiler input: " + row.path);
  assert.equal(await hash(join(cqOverlay,row.path)),row.sha256,"CQ held input drift: " + row.path);
  assert.equal(await hash(row.path),row.base,"Live source drift: " + row.path);
}
if(checkOnly) { console.log(JSON.stringify({...report,cqReceiptSha256:cq.receipt.sha256,strictCheck:true},null,2)); process.exit(0); }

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
  await writeFile(recovery,JSON.stringify({...report,cqReceiptSha256:cq.receipt.sha256,stageManifestSha256:await hash(manifestPath),prepared:true},null,2)+"\n",{flag:"wx"});
  console.log("[V4 RECOVERY] stage prepared; invoke directly (without a wrapping Bun process):");
  console.log("SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off repo stage cargo '"+stage+"' --store=shared --configuration=release --parallelism=1 --capture='"+capture+"' -- build --frozen --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-raster-component --lib --target wasm32-wasip2");
  process.exit(0);
}
const cargoRun=arg("--cargo-run");
assert(cargoRun&&/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/.test(cargoRun),"Exact direct Cargo run required");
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
await writeFile(proofPath,JSON.stringify({...report,cqReceiptSha256:cq.receipt.sha256,capture,receipt:receiptPath,receiptSha256:cap.receipt.sha256,artifact:retained,artifactSha256:artifact.sha256},null,2)+"\n",{flag:"wx"});
console.log("[V4 RECOVERY] verified receipt and exact retained Wasm",cap.receipt.sha256,artifact.sha256,"direct run",cargoRun);
console.log("[V4 RECOVERY] Stage and capture intentionally retained; cleanup is separate.");
