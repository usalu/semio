/** 🧵️ Checks one byte-pinned current worker and bridge without compiling a native component. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";
const [root, workerSha, bridgeSha] = process.argv.slice(2);
assert(root && /^[a-f0-9]{64}$/.test(workerSha) && /^[a-f0-9]{64}$/.test(bridgeSha));
const workerPath = join(root, "🧵️shard/🟨️shard-worker.js"), bridgePath = join(root, "📸️remodel/🌉️bridge.js");
const digest = value => createHash("sha256").update(value).digest("hex");
const source = await readFile(workerPath, "utf8"), bridgeSource = await readFile(bridgePath, "utf8");
assert.equal(digest(source), workerSha); assert.equal(digest(bridgeSource), bridgeSha);
assert(bridgeSource.includes("function createActorApi(actorId, activationGeneration, acquireOriginal, operationClockUs, coreModule, component = null, guestTrace = false)"));
const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js", literal = JSON.stringify(clocks);
assert.equal(source.split(literal).length, 2);
const script = source.replace(literal, JSON.stringify(new URL(clocks, pathToFileURL(workerPath)).href));
const bootstrap = `import { parentPort } from "node:worker_threads"; globalThis.self = { location: new URL("https://remodel.invalid/shard.js"), postMessage: value => parentPort.postMessage(value), addEventListener: (_, listener) => parentPort.on("message", data => listener({data})) }; WebAssembly.Suspending = function(){}; WebAssembly.promising = function(){};\n`;
const bridge = `export async function createActorApi(actor, generation, acquire, clock, load, component, trace) { if(actor!=="fixture" || generation!==1n || typeof acquire!=="function" || typeof clock!=="function" || typeof load!=="function" || component!=="fixture-component" || trace!==true) throw Error("ABI mismatch"); const {admission,returned}=acquire(); if(admission.operation!==23n || admission.generation!==4n || typeof returned.receipt!=="function" || typeof returned.hold!=="function" || typeof returned.succeed!=="function") throw Error("admission mismatch"); try { acquire(); throw Error("second acquisition accepted"); } catch(e) { if(!String(e).includes("activation-acquisition-unavailable")) throw e; } returned.receipt({fixture:17}); returned.hold("fixture-refusal"); return {}; }`;
async function probe(id, code, adopted) {
 const worker = new Worker(bootstrap+script,{eval:true});
 try { const events=await new Promise((resolve,reject)=>{const seen=[],timer=setTimeout(()=>reject(Error("activation timeout")),5000);worker.once("error",reject);worker.on("message",message=>{seen.push(message);if(message.kind==="result" && message.requestId===id && (adopted || message.ok)) {clearTimeout(timer);resolve(seen)} else if(!adopted && message.kind==="original-activation-unadopted" && message.requestId===id){clearTimeout(timer);resolve(seen)}});worker.postMessage({kind:"activate",requestId:id,actorId:"fixture",activationGeneration:1n,moduleUrl:"data:text/javascript,"+encodeURIComponent(code),originalAdmission:{operation:23n,generation:4n},component:"fixture-component",guestTrace:true,assets:[]});});
 const result=events.find(e=>e.kind==="result" && e.requestId===id);assert.equal(result.ok,adopted);
 if(adopted){assert.deepEqual(events.filter(e=>e.kind==="original-turn-receipt"),[{kind:"original-turn-receipt",actorId:"fixture",activationGeneration:1n,receipt:{fixture:17}}]);assert.deepEqual(events.filter(e=>e.kind==="original-producer-held"),[{kind:"original-producer-held",actorId:"fixture",activationGeneration:1n,operation:23n,generation:4n,refusal:"fixture-refusal"}]);assert.equal(events.filter(e=>e.kind==="original-activation-unadopted").length,0)}
 else assert.deepEqual(events.filter(e=>e.kind==="original-activation-unadopted"),[{kind:"original-activation-unadopted",requestId:id,actorId:"fixture",activationGeneration:1n,operation:23n,generation:4n}]);
 } finally {await worker.terminate()}
}
await probe("adopted",bridge,true);
await probe("unadopted",'export async function createActorApi(){throw Error("before adoption")}',false);
