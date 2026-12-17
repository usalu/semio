/** 🏷️ Resolves core-wasm function indices to their name-section names; usage: bun g3d-wasm-names.ts <module.wasm> <index>... */
import { readFileSync } from "node:fs";
const bytes = readFileSync(process.argv[2]!), wanted = new Set(process.argv.slice(3).map(Number));
let at = 8;
const leb = () => { let v = 0, s = 0, b; do { b = bytes[at++]!; v += (b & 0x7f) * 2 ** s; s += 7; } while (b & 0x80); return v; };
const text = (n: number) => { const t = bytes.subarray(at, at + n).toString("utf8"); at += n; return t; };
let found = false;
while (at < bytes.length) {
  const id = bytes[at++]!, size = leb(), end = at + size;
  if (id === 0 && text(leb()) === "name") {
    found = true;
    while (at < end) {
      const sub = bytes[at++]!, subSize = leb(), subEnd = at + subSize;
      if (sub === 1) for (let n = leb(); n > 0; n--) { const i = leb(), name = text(leb()); if (wanted.has(i)) console.log(i, name); }
      at = subEnd;
    }
  }
  at = end;
}
if (!found) console.log("no name section");
