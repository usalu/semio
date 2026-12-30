import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFile } from "node:fs/promises";
import vm from "node:vm";
const source = await readFile(new URL("./🧪️guest-stack-peak.ts", import.meta.url), "utf8");
const start = source.indexOf("const hook = `") + "const hook = `".length;
const end = source.indexOf("\n`;", start);
assert.ok(start > 0 && end > start);
const hashMode = process.env.STACK_HOOK_HASH === "1";
let hashCalls = 0;
Object.defineProperty(globalThis, "crypto", { configurable: true, value: { subtle: { digest: (...args) => { hashCalls++; return webcrypto.subtle.digest(...args); } } } });
const hook = source.slice(start, end).replace('${probe === "paint"}', "true").replace('${rawBrep}', String(hashMode));
globalThis.self = globalThis;
vm.runInThisContext(hook);
const wasm = Uint8Array.from([
  0,97,115,109,1,0,0,0,
  5,4,1,0,128,1,
  6,9,1,127,1,65,128,128,128,4,11,
  7,10,1,6,109,101,109,111,114,121,2,0,
]);
const padded = new Uint8Array(wasm.length + 11); padded.fill(77); padded.set(wasm, 5);
const module = await WebAssembly.compile(padded.subarray(5, 5 + wasm.length));
const instance = await WebAssembly.instantiate(module);
assert.equal(instance.exports.__semio_stack_pointer.value, 8 * 1024 * 1024);
const memory = instance.exports.memory;
assert.equal(new Uint32Array(memory.buffer)[0], 0xa5a5a5a5);
new Uint32Array(memory.buffer)[(8 * 1024 * 1024 - 10_000) / 4] = 0;
const channel = new BroadcastChannel("semio-stack-probe");
const result = await new Promise((resolve, reject) => {
  const timer = setTimeout(() => reject(new Error("stack probe did not respond")), 3000);
  channel.onmessage = event => { if (event.data.peaks?.length) { clearTimeout(timer); resolve(event.data.peaks); } };
  channel.postMessage("read");
});
assert.equal(result.length, 1);
assert.equal(result[0].top, 8 * 1024 * 1024);
assert.equal(result[0].peak, 10_000);
assert.equal(result[0].digest, hashMode ? createHash("sha256").update(wasm).digest("hex") : null);
assert.equal(hashCalls, hashMode ? 1 : 0);
channel.close();
console.log(`instrumented WebAssembly reports the exact synthetic stack write; hash=${hashMode}`);
process.exit(0);
