/** 🧵️ Exercises activation in the audited 9ab release worker without compiling its core. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { Worker } from "node:worker_threads";
import { manifestNoticeOverlay, afterSha256 } from "./📜️manifest-notice-overlay.mjs";

const [auditPath, mode, nativeSha] = process.argv.slice(2);
assert(auditPath && (process.argv.length === 3 || (process.argv.length === 5 && mode === "--native-manifest" && /^[a-f0-9]{64}$/u.test(nativeSha))), "supply the packed asset audit and optional --native-manifest <exact SHA-256>");
const audit = JSON.parse(await readFile(auditPath, "utf8"));
const relative = "🔌️plugin-modules/🧵️shard/🟨️shard-worker.js";
const entry = audit.inventory.find(row => row.path === relative);
assert(entry && audit.findings.length === 0, "an audited shard worker is required");
const workerUrl = pathToFileURL(join(audit.root, relative));
const source = await readFile(workerUrl, "utf8");
assert.equal(createHash("sha256").update(source).digest("hex"), entry.sha256);
const clocks = "../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/clocks.js";
const clocksLiteral = JSON.stringify(clocks);
assert.equal(source.split(clocksLiteral).length, 2);
if (nativeSha !== undefined) assert.equal(entry.sha256, nativeSha, "audited worker differs from the frozen source");
const workerWithNotice = nativeSha !== undefined || entry.sha256 === afterSha256 ? source : manifestNoticeOverlay(source);
const workerSource = workerWithNotice.replace(clocksLiteral, JSON.stringify(new URL(clocks, workerUrl).href));
const bootstrap = `
import { parentPort } from "node:worker_threads";
globalThis.self = {
  location: new URL("https://remodel.invalid/shard.js"),
  postMessage: value => parentPort.postMessage(value),
  addEventListener: (_, listener) => parentPort.on("message", data => listener({ data })),
};
WebAssembly.Suspending = function () {};
WebAssembly.promising = function () {};
`;
const bridge = nativeSha !== undefined ? `
export async function createActorApi(actor, generation, admission, clock, returned, loadCore, component, guestTrace) {
  if (actor !== "fixture" || generation !== 1n || admission.operation !== 23n || admission.generation !== 4n) throw Error("activation did not carry its original admission");
  if (typeof clock !== "function" || typeof loadCore !== "function" || component !== "fixture-component" || guestTrace !== true || typeof returned.receipt !== "function" || typeof returned.hold !== "function" || typeof returned.succeed !== "function") throw Error("activation supplied a mismatched bridge ABI");
  returned.receipt({ fixture: 17 });
  returned.hold("fixture-refusal");
  const next = await returned.succeed();
  if (next.operation !== 24n || next.generation !== 5n) throw Error("succession did not return the next admission");
  return {};
}
` : `
export async function createActorApi(actor, generation, admission, clock, returned, loadCore) {
  if (actor !== "fixture" || generation !== 1n || admission.operation !== 23n || admission.generation !== 4n) {
    throw Error("activation did not carry its original admission");
  }
  if (typeof clock !== "function" || typeof returned.receipt !== "function" || typeof loadCore !== "function") {
    throw Error("activation supplied a mismatched bridge ABI");
  }
  return {};
}
`;
const worker = new Worker(bootstrap + workerSource, { eval: true });
try {
  const activationEvents = [];
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(Error("activation did not answer")), 4000);
    worker.once("error", error => { clearTimeout(timer); reject(error); });
    worker.on("message", message => {
      activationEvents.push(message);
      if (message.kind === "original-succession-request") worker.postMessage({ kind: "original-succession-result", request: message.request, admission: { operation: 24n, generation: 5n } });
      if (message.kind !== "result" || message.requestId !== "activation") return;
      clearTimeout(timer);
      if (message.ok === true) resolve();
      else reject(Error(JSON.stringify(message, (_, value) => typeof value === "bigint" ? value.toString() : value)));
    });
    worker.postMessage({
      kind: "activate", requestId: "activation", actorId: "fixture", activationGeneration: 1n,
      moduleUrl: "data:text/javascript," + encodeURIComponent(bridge),
      originalAdmission: { operation: 23n, generation: 4n }, assets: [], ...(nativeSha === undefined ? {} : { component: "fixture-component", guestTrace: true }),
    });
  });
  if (nativeSha !== undefined) {
    assert.deepEqual(activationEvents.filter(message => message.kind === "original-turn-receipt"), [{ kind: "original-turn-receipt", actorId: "fixture", activationGeneration: 1n, receipt: { fixture: 17 } }]);
    const requests = activationEvents.filter(message => message.kind === "original-succession-request");
    assert.equal(requests.length, 1);
    assert.deepEqual(requests[0], { kind: "original-succession-request", request: 1n, actorId: "fixture", activationGeneration: 1n, operation: 23n, generation: 4n });
    assert.deepEqual(activationEvents.filter(message => message.kind === "original-producer-held"), [{ kind: "original-producer-held", actorId: "fixture", activationGeneration: 1n, operation: 23n, generation: 4n, refusal: "fixture-refusal" }]);
  }
} finally {
  await worker.terminate();
}

const failedWorkerSource = workerWithNotice.replace(clocksLiteral, JSON.stringify(new URL(clocks, workerUrl).href));
const failureBootstrap = `
import { parentPort } from "node:worker_threads";
globalThis.self = {
  name: "semio-packed:fixture",
  location: new URL("https://remodel.invalid/🔌️plugin-modules/🧵️shard/worker.js"),
  postMessage: value => parentPort.postMessage(value),
  addEventListener: (_, listener) => parentPort.on("message", data => listener({ data })),
};
globalThis.BroadcastChannel = class { constructor(name) { this.name = name; } postMessage(value) { parentPort.postMessage({kind:"notice", channel:this.name, value}); } close() {} };
globalThis.fetch = async () => new Response("unavailable", {status:503});
WebAssembly.Suspending = function () {};
WebAssembly.promising = function () {};
`;
const failureBridge = nativeSha !== undefined ? `
export async function createActorApi(actor, generation, admission, clock, returned, loadCore, component, guestTrace) {
  if (actor !== "fixture" || generation !== 1n || admission.operation !== 23n || admission.generation !== 4n || typeof clock !== "function" || typeof returned.receipt !== "function" || typeof returned.hold !== "function" || typeof returned.succeed !== "function" || typeof loadCore !== "function" || component !== null || guestTrace !== false) throw Error("activation supplied a mismatched bridge ABI");
  await loadCore("https://remodel.invalid/🔌️plugin-modules/📸️remodel/fixture.core.wasm.gz.bin");
  throw Error("unexpected manifest acceptance");
}
` : `
export async function createActorApi(actor, generation, admission, clock, returned, loadCore) {
  await loadCore("https://remodel.invalid/🔌️plugin-modules/📸️remodel/fixture.core.wasm.gz.bin");
  throw Error("unexpected manifest acceptance");
}
`;
const failedWorker = new Worker(failureBootstrap + failedWorkerSource, {eval:true});
try {
  const events = await new Promise((resolve, reject) => {
    const seen = [], timer = setTimeout(() => reject(Error("manifest failure did not answer")), 4000);
    failedWorker.once("error", error => { clearTimeout(timer); reject(error); });
    failedWorker.on("message", message => {
      seen.push(message);
      if (seen.some(event => event.kind === "result" && event.requestId === "manifest")) {
        clearTimeout(timer); resolve(seen);
      }
    });
    failedWorker.postMessage({kind:"activate",requestId:"manifest",actorId:"fixture",activationGeneration:1n,moduleUrl:"data:text/javascript," + encodeURIComponent(failureBridge),originalAdmission:{operation:23n,generation:4n},assets:[]});
  });
  const result = events.find(message => message.kind === "result" && message.requestId === "manifest");
  assert.equal(result.ok, false);
  assert.match(result.error, /packed-core\.network/);
  const notices = events.filter(message => message.kind === "notice" && message.value?.stage === "failed");
  assert.equal(notices.length, 1);
  assert.equal(notices[0].channel, "semio.packed-load.v1:fixture");
  assert.deepEqual(notices[0].value, {kind:"load",file:"🔌️plugin-modules/📸️remodel/fixture.core.wasm.gz.bin",stage:"failed",loadedBytes:0,totalBytes:0,unpackedBytes:0,sizeBytes:0,code:"network",part:"🧾️packed.json"});
} finally {
  await failedWorker.terminate();
}
