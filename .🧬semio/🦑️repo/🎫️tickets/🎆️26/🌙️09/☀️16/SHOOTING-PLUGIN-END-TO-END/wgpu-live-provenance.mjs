/** 🧾️ Verifies the normal WGPU serve against its compiler observation and admitted source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {readFile, readdir, realpath} from "node:fs/promises";
import {basename, isAbsolute, join, relative, resolve, sep} from "node:path";
import {pathToFileURL} from "node:url";

const [receiptPath, cutPath, pidText, address, backupDirectory] = process.argv.slice(2);
assert.ok(process.argv.length===6||process.argv.length===7,"Expected renderer observation, owned source root, holder PID, service origin, and optional retained compiler bytes");
assert.match(pidText,/^[1-9][0-9]*$/u);
const cut = await realpath(cutPath), pid = Number(pidText), workspace = resolve(process.cwd());
const origin = new URL(address);
assert.equal(origin.pathname,"/");
assert.ok(["http:","https:"].includes(origin.protocol) && !origin.search && !origin.hash);
const open = path => import(pathToFileURL(join(workspace,path)).href);
const hash = async source => {
  const digest = createHash("sha256");
  for await (const chunk of source) digest.update(chunk);
  return digest.digest("hex");
};
const digest = file => hash(createReadStream(file));
const native = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/";
const {runtimeWasmObservationAdmittedV1} = await open(native+"🔍️discovery/🕸️runtime/🔎️verification/🕸️wasm/🟦️.ts");
const snapshot = await open("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const root = resolve(snapshot.checkoutSnapshotBaseV1(workspace));
assert.equal(cut,join(root,basename(cut)));
const proof = await snapshot.requireCheckoutSnapshotRootV1(cut,workspace);
const holders = await readdir(join(root,".holders",basename(cut)));
assert.ok(holders.some(name=>name===pidText||name.startsWith(pidText+"-")),"Matching cut holder required");
process.kill(pid,0);
const receipt = JSON.parse(await readFile(receiptPath,"utf8"));
assert.ok(runtimeWasmObservationAdmittedV1(receipt),"Registered runtime Wasm observation");
assert.deepEqual(receipt.sourceCut,{root:cut,digest:proof.digest});
assert.equal(receipt.kind,"wgpu-wasm");
const compilerPaths=backupDirectory===undefined?[receipt.compiler.path,receipt.raw.path]:[join(backupDirectory,"wgpu-authentic-compiler.json"),join(backupDirectory,"wgpu-authentic-raw.wasm")];
for(const [index,file] of [receipt.compiler,receipt.raw].entries()) assert.equal(await digest(compilerPaths[index]),file.sha256,compilerPaths[index]);
const output = await realpath(receipt.outputDirectory);
assert.equal(output,receipt.outputDirectory);
const targets=receipt.outputs.map(file=>relative(output,file.path).split(sep).join("/"));
assert.ok(targets.includes("semio-renderer-wgpu-component.js"));
assert.ok(targets.includes("semio-renderer-wgpu-component_bg.wasm"));
const request = async path => {
  const response = await fetch(new URL(path,origin),{redirect:"error",signal:AbortSignal.timeout(60000)});
  assert.ok(response.ok,path+" responded "+response.status);
  return response;
};
const fetched=[];
for(const [index,file] of receipt.outputs.entries()){
  const name=targets[index];
  assert.ok(name && !isAbsolute(name) && !name.startsWith("../"),"Renderer output under the observed root");
  assert.equal(await realpath(file.path),file.path);
  assert.equal(await digest(file.path),file.sha256,name);
  const route="/renderer-modules/wgpu/"+name.split("/").map(encodeURIComponent).join("/");
  assert.equal(await hash((await request(route)).body),file.sha256,name);
  fetched.push({route,sha256:file.sha256});
}
const bootPath=engine+"🚀️browser-boot/🤖️generated/🟨️.js", bootRoute="/🚀️boot.js/🟨️.js";
assert.ok((await (await request("/")).text()).includes(bootRoute));
const bootHash=await digest(join(workspace,bootPath));
assert.equal(await hash((await request(bootRoute)).body),bootHash);
assert.equal(await digest(join(workspace,bootPath)),bootHash);
const workerPath=engine+"🎞️frame-worker/🤖️generated/🟨️.js", workerRoute="/🎞️frame-worker.js/🟨️.js";
const workerHash=await digest(join(workspace,workerPath));
assert.equal(await hash((await request(workerRoute)).body),workerHash);
assert.equal(await digest(join(workspace,workerPath)),workerHash);
process.kill(pid,0);
console.log(JSON.stringify({sourceRoot:cut,sourceDigest:proof.digest,holderPid:pid,origin:origin.origin,compilerReceipt:receipt.compiler.sha256,renderer:output,rendererResponses:fetched,boot:{route:bootRoute,sha256:bootHash},worker:{route:workerRoute,sha256:workerHash}},null,2));
