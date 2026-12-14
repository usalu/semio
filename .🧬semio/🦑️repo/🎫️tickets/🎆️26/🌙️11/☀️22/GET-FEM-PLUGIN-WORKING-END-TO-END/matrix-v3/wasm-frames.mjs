/** 🧭 Maps `wasm-function[N]` frames of a browser stack to the function names of a core module's `name` section; a component is searched for its largest embedded core module. Usage: node wasm-frames.mjs <core.wasm|component.wasm> <stack.txt> */
import { readFileSync } from "node:fs";

const [wasmPath, stackPath] = process.argv.slice(2);
let b = readFileSync(wasmPath);
let p = 8;
if (b[6] === 1) {
  let best = null;
  while (p < b.length) { const id = b[p++]; let r = 0, s = 0, x; do { x = b[p++]; r += (x & 0x7f) * 2 ** s; s += 7; } while (x & 0x80); if (id === 1 && (!best || r > best[1])) best = [p, r]; p += r; }
  b = b.subarray(best[0], best[0] + best[1]); p = 8;
}
const leb = () => { let r = 0, s = 0, x; do { x = b[p++]; r += (x & 0x7f) * 2 ** s; s += 7; } while (x & 0x80); return r; };
const str = () => { const n = leb(), t = b.toString("utf8", p, p + n); p += n; return t; };
const names = new Map();
while (p < b.length) {
  const id = b[p++], size = leb(), end = p + size;
  if (id === 0) {
    const nameStart = p, sec = str();
    if (sec === "name") {
      while (p < end) {
        const sub = b[p++], subSize = leb(), subEnd = p + subSize;
        if (sub === 1) { const count = leb(); for (let i = 0; i < count; i++) { const idx = leb(); names.set(idx, str()); } }
        p = subEnd;
      }
    }
    void nameStart;
  }
  p = end;
}
for (const line of readFileSync(stackPath, "utf8").split("\n")) {
  const m = line.match(/wasm-function\[(\d+)\]/);
  if (m) console.log(m[1].padStart(7), names.get(Number(m[1])) ?? "?");
}
