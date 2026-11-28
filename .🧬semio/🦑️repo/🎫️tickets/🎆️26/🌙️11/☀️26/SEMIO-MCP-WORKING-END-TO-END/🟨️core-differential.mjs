import { readFileSync, writeFileSync } from "node:fs";

const [, , wasmPath, outPath] = process.argv;
const bytes = readFileSync(wasmPath);
const calls = new Map();
const i64Returns = new Set(["wasi:random/random@0.2.9#get-random-u64", "semio:framework/pure@1.0.0#now-ms", "wasi:clocks/monotonic-clock@0.2.0#now"]);
const i32Returns = new Set(["operation-finish", "operation-reserve-return", "operation-progress", "operation-allocation", "output-stream.subscribe", "get-stdin", "get-stdout", "get-stderr", "subscribe-duration", "waitable-set-poll", "waitable-set-new", "context-get-0"]);
let clock = 1_000_000n;
const t0 = Date.now();
const module = await WebAssembly.compile(bytes);
console.log("[DEBUG] compiled", Date.now() - t0, "ms");
const imports = {};
for (const { module: ns, name } of WebAssembly.Module.imports(module)) {
  const key = `${ns}#${name}`;
  imports[ns] ??= {};
  imports[ns][name] = (...args) => {
    calls.set(key, (calls.get(key) ?? 0) + 1);
    if (i64Returns.has(key)) return key.endsWith("now-ms") ? (clock += 1000n) : 7n;
    if ([...i32Returns].some((n) => name.includes(n))) return 0;
    return undefined;
  };
}
const instance = await WebAssembly.instantiate(module, imports);
console.log("[DEBUG] instantiated", Date.now() - t0, "ms");
const exports = instance.exports;
const memory = exports.memory;
console.log("[DEBUG] memory pages", memory.buffer.byteLength / 65536);
const started = Date.now();
let result;
try {
  result = exports.semio_owned_prepare_actor_v1();
  console.log("[DEBUG] prepare result", result, "in", Date.now() - started, "ms");
} catch (error) {
  console.log("[DEBUG] prepare TRAP", String(error), "in", Date.now() - started, "ms");
}
console.log("[DEBUG] memory pages after", memory.buffer.byteLength / 65536);
console.log("[DEBUG] import calls", JSON.stringify([...calls]));
if (outPath) writeFileSync(outPath, new Uint8Array(memory.buffer));
