import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {fileURLToPath} from "node:url";

const [expectedWasm,expectedWorker]=process.argv.slice(2);for(const hash of [expectedWasm,expectedWorker])assert.match(hash??"",/^[0-9a-f]{64}$/u);
const origin="http://127.0.0.1:6135",path="/renderer-modules/wgpu/semio-renderer-wgpu-component_bg.wasm",generated=new URL("./🗑️generated/",import.meta.url),wasm=new URL("wgpu-diagnostic/semio-renderer-wgpu-component_bg.wasm",generated),worker=new URL("memory-frame-worker.js",generated);
async function digest(stream){const hash=createHash("sha256");let size=0;for await(const chunk of stream){size+=chunk.byteLength;hash.update(chunk)}return{size,sha256:hash.digest("hex")}}
async function verify(){const local=await digest(Bun.file(wasm).stream()),response=await fetch(origin+path,{signal:AbortSignal.timeout(90000)});assert.equal(response.status,200);assert.match(response.headers.get("content-type")??"",/^application\/wasm\b/u);const served=await digest(response.body);assert.deepEqual(served,local);assert.equal(served.sha256,expectedWasm);assert.equal((await digest(Bun.file(worker).stream())).sha256,expectedWorker);return served}
const before=await verify(),probe=fileURLToPath(new URL("./fem-wgpu-submit-probe.mjs",import.meta.url));const child=Bun.spawn([process.execPath,probe,origin+"/?plugin=fem3d"],{stdout:"inherit",stderr:"inherit",env:{...process.env,FEM_WGPU_RESULT_SUFFIX:"memory-port-"+expectedWorker.slice(0,12),FEM_WGPU_WORKER_OVERRIDE:"memory-frame-worker.js",FEM_WGPU_OBSERVE_MS:"30000"}});const status=await child.exited,after=await verify();assert.deepEqual(after,before);console.log(JSON.stringify({wasm:before,worker:expectedWorker,status,origin,observationMs:30000}));process.exitCode=status;
