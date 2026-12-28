/** 🧵️ Runs the built shard worker of the products in a node worker thread, with the few browser globals it asks for. */
import { parentPort, workerData } from "node:worker_threads";
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
const listeners = new Map(), queued = [];
globalThis.self = globalThis;
globalThis.location = new URL(workerData.url);
globalThis.addEventListener = (type, listener) => { (listeners.get(type) ?? listeners.set(type, new Set()).get(type)).add(listener); };
globalThis.removeEventListener = (type, listener) => listeners.get(type)?.delete(listener);
let since = performance.now();
globalThis.postMessage = (message, transfer) => {
  if (globalThis.__clocks && message?.kind === "result") {
    const took = performance.now() - since;
    since = performance.now();
    if (took > 200) console.log(`CLOCKS after ${(took / 1000).toFixed(2)}s out: ${[...globalThis.__clocks].map(([name, row]) => `${name} calls=${row.calls} distinct=${row.distinct} first=${row.first?.seconds ?? row.first} last=${row.last?.seconds ?? row.last}`).join(" | ") || "none asked"}`);
    globalThis.__clocks.clear();
  }
  parentPort.postMessage(message, Array.isArray(transfer) ? transfer : transfer?.transfer);
};
const fetched = globalThis.fetch;
globalThis.fetch = async (input, init) => {
  const url = new URL(input instanceof Request ? input.url : input, workerData.url);
  if (url.protocol !== "file:") return fetched(input, init);
  return new Response(await readFile(fileURLToPath(url)), { headers: { "content-type": url.pathname.endsWith(".wasm") ? "application/wasm" : "text/javascript" } });
};
if (process.env.MEM) {
  const memories = new Set(), instantiate = WebAssembly.instantiate;
  WebAssembly.instantiate = async (...args) => {
    const made = await instantiate(...args);
    for (const value of Object.values((made.instance ?? made).exports)) if (value instanceof WebAssembly.Memory) memories.add(value);
    return made;
  };
  let shown = 0;
  const post = globalThis.postMessage;
  globalThis.postMessage = (message, transfer) => {
    const bytes = Math.max(0, ...[...memories].map((memory) => memory.buffer.byteLength));
    if (bytes !== shown) { shown = bytes; parentPort.postMessage({ kind: "bench-memory", bytes }); }
    post(message, transfer);
  };
}
let ready = false;
const deliver = (data) => { for (const listener of listeners.get("message") ?? []) listener({ data, ports: [] }); globalThis.onmessage?.({ data, ports: [] }); };
parentPort.on("message", (data) => (ready ? deliver(data) : queued.push(data)));
await import(workerData.url);
ready = true;
for (const data of queued.splice(0)) deliver(data);
