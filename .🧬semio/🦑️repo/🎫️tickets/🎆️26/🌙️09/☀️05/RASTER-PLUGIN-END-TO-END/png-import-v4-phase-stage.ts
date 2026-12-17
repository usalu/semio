import assert from "node:assert/strict";
import { copyFile, mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { constants } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { buildPasteAnimatedPublication } from "./clipboard-animated-publication-candidate.ts";
import { path as phasePath, base as phaseBase, candidate as phaseCandidate } from "./png-import-native-phases-candidate.ts";

const generated = join(import.meta.dir, "🗑️generated");
const v4Proof = join(generated, "clipboard-apng-v4-release-proof.json");
const stage = join(generated, "ip");
const stem = "png-import-v4-phases-release";
const capture = join(generated, stem + "-capture.json");
const artifact = join(generated, stem + ".wasm");
const outputProof = join(generated, stem + "-proof.json");
const phaseSha = "da8fe9cc3277f98380f0f6071fb0a6b4c65be1fbe5a9586e04c4ba69a15895b5";
const cqHashes = new Set([
  "b74bc4137fef2c21d11e681b28437ce1671282ec9ff9262555ad1d839487c2bf",
  "38da95ba655c99c89f99ab2652384a7f7ceb4af7dd36c19bf3f01ceaede9bdca",
  "904b6a0f715ff6a8bac3f37788058f41009d315adc25bd66a1e23b8526748f5a",
  "862828a4a6c7009dd13e8b3753b301a46ae298dac395a11a1912270645b5e206",
  "ac250a43d0d3d4d6554c58c7959ac156912afb1f5f30e811ddc55a936ff4dd2f",
]);
const sha = (data: Uint8Array | string) => new Bun.CryptoHasher("sha256").update(data).digest("hex");
const hash = async (path: string) => sha(await readFile(path));
const normalize = (path: string) => path.replaceAll("\\", "/");
const inputRows = (receipt: any) => receipt.inputs.filter((row: any[]) => row[1] === "file")
  .map((row: any[]) => ({ path: normalize(receipt.strings[row[0]]), sha256: row[2] }));
function checkInputs(inputs: {path:string;sha256:string}[], rows: {path:string;sha256:string}[]) {
  for (const row of rows) {
    const matches = inputs.filter(input => input.path.endsWith("/" + normalize(row.path)));
    assert.equal(matches.length, 1, "Compiler input count: " + row.path);
    assert.equal(matches[0].sha256, row.sha256, "Compiler input digest: " + row.path);
  }
}
async function absent(path: string) { assert(!(await Bun.file(path).exists()), "Already exists: " + path); }
async function run(args: string[]) {
  const child = Bun.spawn(["repo", ...args], {env:{...Bun.env, SEMIO_LANGUAGE:"en", SEMIO_OFFLOAD:"never", SEMIO_FLEET_FETCH:"off"}, stdin:"ignore", stdout:"inherit", stderr:"inherit"});
  assert.equal(await child.exited, 0, "Failed repo " + args.join(" "));
}
const checkOnly = process.argv.includes("--check");
const strictOnly = process.argv.includes("--strict-check");
const prepare = process.argv.includes("--prepare");
const finalize = process.argv.includes("--finalize");
assert.equal(Number(checkOnly) + Number(strictOnly) + Number(prepare) + Number(finalize), 1, "Specify exactly one of --check, --strict-check, --prepare, --finalize");
const diagnostic = phaseCandidate(await readFile(phasePath, "utf8"));
assert.equal(sha(diagnostic), phaseSha);
if (!(await Bun.file(v4Proof).exists())) {
  assert(checkOnly, "V4 release proof unavailable; no build is authorized");
  const destination = resolve(stage, "tree", phasePath);
  assert(destination.length <= 256 && join(dirname(destination), ".s").length <= 256, "Stage path too long: " + phasePath);
  console.log(JSON.stringify({check:"source and syntax only",v4ProofAvailable:false,phasePath,phaseBase,phaseSha,port:6197}));
  process.exit(0);
}
const v4 = await Bun.file(v4Proof).json();
assert.equal(v4.candidate, "clipboard-apng-v4");
assert.equal(v4.port, 6196);
assert.equal(v4.receiptSha256, "ca78784e219a3755f0af746f5b088f489c7dd5be9a47a4dc0b4d7889d986f83e");
assert.equal(v4.artifactSha256, "b292155db29a843a989130690b81ebcdf8cd6e2d45d16fb41c4580c9c602758f");
assert.equal(v4.v3Receipt, "4a953ff13a247cb29db810767e40544ba27eb936ffb4269c99d8b9291a7708e3");
assert.equal(v4.v3Artifact, "6eb7988ace46f1d632e2184911bcb4bffebf828d7771900fa1e12c6f7de8f5fc");
assert.equal(await hash(v4.receipt), v4.receiptSha256, "V4 compiler receipt");
assert.equal(await hash(v4.artifact), v4.artifactSha256, "V4 raw artifact");
const v4Capture = await Bun.file(v4.capture).json();
assert.equal(v4Capture.exit.status, 0);
assert.equal(v4Capture.receipt.sha256, v4.receiptSha256);
assert.equal(resolve(v4Capture.receipt.path), resolve(v4.receipt));
assert.equal(v4.candidates.length, 10);
assert.equal(new Set(v4.candidates.map((row:any) => row.path)).size, 10);
assert(!v4.candidates.some((row:any) => row.path === phasePath));
checkInputs(inputRows(await Bun.file(v4.receipt).json()), v4.candidates);
const priorProof = await Bun.file(join(generated, "aligned16-v3-release-proof.json")).json();
assert.equal(priorProof.receiptSha256, v4.v3Receipt);
assert.equal(priorProof.artifactSha256, v4.v3Artifact);
assert.equal(priorProof.candidates.length, 5);
for (const prior of priorProof.candidates) {
  const row = v4.candidates.find((row:any) => row.path === prior.path);
  assert(row && row.base === prior.sha256 && row.sha256 === prior.sha256, "V3 source mismatch");
}
const priorPaths = new Set(priorProof.candidates.map((row:any)=>row.path));
const cqRows = v4.candidates.filter((row:any)=>!priorPaths.has(row.path));
assert.equal(cqRows.length,5);
for (const row of cqRows) assert(cqHashes.delete(row.sha256), "Unexpected CQ receipt input: " + row.path);
assert.equal(cqHashes.size,0);
for (const prior of priorProof.candidates) assert.equal(await hash(prior.path),prior.sha256,"V3 source drift: "+prior.path);
const current = await Promise.all(cqRows.map(async (row:any)=>await hash(row.path)));
const prepromotion = cqRows.every((row:any,i:number)=>current[i]===row.base);
const promoted = cqRows.every((row:any,i:number)=>current[i]===row.sha256);
assert(prepromotion !== promoted,"V4 CQ files mixed, changed, or ambiguous");
const cq = prepromotion ? await buildPasteAnimatedPublication() : new Map<string,string>();
if (prepromotion) {
  assert.equal(cq.size,5);
  for (const row of cqRows) assert.equal(sha(cq.get(row.path) ?? ""),row.sha256,"CQ candidate mismatch: "+row.path);
}
for (const path of [...cq.keys(),phasePath]) {
  const destination=resolve(stage,"tree",path);
  assert(destination.length<=256 && join(dirname(destination),".s").length<=256,"Stage path too long: "+path);
}
const rows = [...v4.candidates.map((row:any)=>({...row,base:promoted ? row.sha256 : row.base})), {path:phasePath,base:phaseBase,sha256:phaseSha}];
assert.equal(rows.length, 11);
const changes = [...cq.entries()].map(([path,source]) => ({path,source,base:v4.candidates.find((row:any)=>row.path===path).base,sha256:sha(source)}));
changes.push({path:phasePath,source:diagnostic,base:phaseBase,sha256:phaseSha});
const summary = {candidate:"png-import-v4-phases",port:6197,diagnosticOptIn:"SEMIO_RUNTIME_DIAGNOSTICS=1 before guest instantiation",v4Proof,v4ReceiptSha256:v4.receiptSha256,v4ArtifactSha256:v4.artifactSha256,sourceState:promoted?"promoted":"prepromotion",candidates:rows};
if (checkOnly || strictOnly) { console.log(JSON.stringify({...summary,strict:true}, null, 2)); process.exit(0); }
const preparedPath=join(generated,stem+"-prepared.json");
const stageManifest=join(stage,"stage.json");
if (prepare) {
  for (const path of [stage,preparedPath,capture,artifact,outputProof]) await absent(path);
  await mkdir(stage);
  for (const row of changes) {
    const destination=resolve(stage,"tree",row.path), temporary=join(dirname(destination),".s");
    await mkdir(dirname(destination),{recursive:true});
    await writeFile(temporary,await readFile(row.path),{flag:"wx"});
    await rename(temporary,destination);
  }
  await run(["land","checkout",stage,...changes.map(row=>row.path)]);
  const manifest=await Bun.file(stageManifest).json();
  for (const row of changes) {
    const destination=resolve(stage,"tree",row.path), temporary=join(dirname(destination),".s");
    assert.equal(manifest.bases[row.path],row.base);
    assert.equal(await hash(destination),row.base);
    assert.equal(await hash(row.path),row.base);
    await writeFile(temporary,row.source,{flag:"wx"});
    await rename(temporary,destination);
    assert.equal(await hash(destination),row.sha256);
  }
  const prepared={summary,changes:changes.map(({path,base,sha256})=>({path,base,sha256})),stage:resolve(stage),manifestSha256:await hash(stageManifest)};
  await writeFile(preparedPath,JSON.stringify(prepared,null,2)+"\n",{flag:"wx"});
  const quote=(s:string)=>{assert(!s.includes("'"),"Command path contains apostrophe");return "'"+s+"'";};
  const args=["repo","stage","cargo",stage,"--store=shared","--configuration=release","--parallelism=1","--capture="+capture,"--","build","--frozen","--manifest-path","🌎️hub/Cargo.toml","-p","semio-hub-raster-component","--lib","--target","wasm32-wasip2"];
  console.log("[PNG IMPORT PHASES] Direct managed build command:");
  console.log("SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_FLEET_FETCH=off "+args.map(quote).join(" "));
  process.exit(0);
}
await absent(artifact);
await absent(outputProof);
const prepared=await Bun.file(preparedPath).json();
assert.equal(prepared.stage,resolve(stage));
assert.deepEqual(prepared.summary,summary,"Source state changed since prepare");
assert.deepEqual(prepared.changes,changes.map(({path,base,sha256})=>({path,base,sha256})));
assert.equal(await hash(stageManifest),prepared.manifestSha256,"Stage manifest drift");
const manifest=await Bun.file(stageManifest).json();
for (const row of prepared.changes) {
  assert.equal(manifest.bases[row.path],row.base,"Stage base drift");
  assert.equal(await hash(resolve(stage,"tree",row.path)),row.sha256,"Stage source drift");
}
const cap=await Bun.file(capture).json();
assert.equal(cap.exit.status,0);
const canonicalCommand=(command:string[])=>command.map((arg,i)=>i>0&&command[i-1]==="--manifest-path"?"<overlay>/🌎️hub/Cargo.toml":arg);
assert.deepEqual(canonicalCommand(cap.command),canonicalCommand(v4Capture.command),"Diagnostic release command differs from verified V4");
const receiptPath=resolve(cap.receipt.path);
assert.equal(await hash(receiptPath),cap.receipt.sha256);
const receipt=await Bun.file(receiptPath).json();
checkInputs(inputRows(receipt),rows);
for (const row of rows) assert.equal(await hash(row.path),row.base,"Live source drift: "+row.path);
const outputs=receipt.units.flatMap((unit:any)=>unit.artifacts??[]).filter((entry:any)=>basename(receipt.strings[entry.path])==="semio_hub_raster_component.wasm");
assert.equal(outputs.length,1);
const wasm=outputs[0],source=receipt.strings[wasm.path];
assert.match(wasm.sha256??"",/^[0-9a-f]{64}$/);
assert.equal(await hash(source),wasm.sha256);
await copyFile(source,artifact,constants.COPYFILE_EXCL);
assert.equal(await hash(artifact),wasm.sha256);
await writeFile(outputProof,JSON.stringify({...summary,capture,receipt:receiptPath,receiptSha256:cap.receipt.sha256,artifact,artifactSha256:wasm.sha256},null,2)+"\n",{flag:"wx"});
console.log("[PNG IMPORT PHASES] receipt and exact retained Wasm",cap.receipt.sha256,wasm.sha256);
