import { readFileSync, writeSync } from "node:fs";

const paths = process.argv.slice(2);
if (paths.length !== 2) throw new Error("Provide the original Wasm module and stripped copy");

for (const path of paths) {
  const bytes = readFileSync(path);
  if (!WebAssembly.validate(bytes)) throw new Error(`V8 rejected the linked module at ${path}`);
  writeSync(1, `V8 validated a ${bytes.byteLength}-byte module\n`);
}
