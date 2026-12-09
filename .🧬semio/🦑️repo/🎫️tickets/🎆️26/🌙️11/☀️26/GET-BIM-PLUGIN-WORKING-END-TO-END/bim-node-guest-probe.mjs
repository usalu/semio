import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
const selectedRoot = process.env.BIM_NODE_PROBE_ROOT;
const root = selectedRoot ? new URL("./", pathToFileURL(resolve(selectedRoot, "probe"))) : new URL("../../../../../../../", import.meta.url);
const fixtureUrl = new URL("🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🧫️fixtures/🛂️committed-descriptor/🔣️.json", root);
const workerUrl = new URL("🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts", root);
const origin = new URL(process.env.BIM_NODE_PROBE_ORIGIN ?? "http://127.0.0.1:6304");
const plugin = new URL("/🔌️plugin-modules/🏬️bim/", origin);
if (typeof WebAssembly.Suspending !== "function" || typeof WebAssembly.promising !== "function") throw Error("Node JSPI unavailable");
const completed = new Promise((resolve, reject) => {
  globalThis.self = { postMessage(value) { value.error ? reject(Error(value.error)) : resolve(value); } };
});
await import(workerUrl.href);
if (typeof self.onmessage !== "function") throw Error("guest worker entry unavailable");
if (process.argv.includes("--prepare-only")) { console.log("Node JSPI and guest worker imports ready"); process.exit(0); }
const receiptUrl = new URL("🧾️receipt.json", plugin);
const receiptResponse = await fetch(receiptUrl);
if (!receiptResponse.ok) throw Error(`receipt HTTP ${receiptResponse.status}`);
const receipt = await receiptResponse.json();
const expected = process.env.BIM_NODE_COMPONENT_SHA256;
if (!expected || receipt.wasmSha256 !== expected) throw Error(`component identity mismatch: ${receipt.wasmSha256}`);
const fixture = JSON.parse(await readFile(fixtureUrl, "utf8"));
const moduleUrl = new URL("🌉️bridge.js", plugin).href;
const bridge = await fetch(moduleUrl);
if (!bridge.ok) throw Error(`bridge HTTP ${bridge.status}`);
const bridgeDigest = createHash("sha256").update(new Uint8Array(await bridge.arrayBuffer())).digest("hex");
const expectedBridge = process.env.BIM_NODE_BRIDGE_SHA256;
if (!expectedBridge || bridgeDigest !== expectedBridge) throw Error(`bridge identity mismatch: ${bridgeDigest}`);
console.log(JSON.stringify({ receipt, bridgeDigest, moduleUrl }));
if (process.argv.includes("--bridge-only")) { const bridgeModule = await import(moduleUrl); if (typeof bridgeModule.createActorApi !== "function") throw Error("bridge API absent"); console.log("Pinned bridge import ready"); process.exit(0); }
const started = performance.now();
const timer = setTimeout(() => { console.error("guest timed out"); process.exit(2); }, fixture.browserCaller.lifetimeUs / 1000);
const applicationIds = process.argv.includes("--all-apps") ? fixture.applicationIds : [fixture.applicationIds[0]];
self.onmessage({ data: { ...fixture, applicationIds, moduleUrl } });
try {
  const result = await completed;
  if (JSON.stringify(result.applicationIds) !== JSON.stringify(applicationIds)) throw Error("guest did not complete the requested application roster");
  console.log(JSON.stringify(result));
} finally { clearTimeout(timer); }
const after = await (await fetch(receiptUrl)).json();
if (JSON.stringify(receipt) !== JSON.stringify(after)) throw Error("receipt changed during guest call");
console.log(JSON.stringify({ elapsedMs: performance.now() - started, maxRssKiB: process.resourceUsage().maxRSS }));
