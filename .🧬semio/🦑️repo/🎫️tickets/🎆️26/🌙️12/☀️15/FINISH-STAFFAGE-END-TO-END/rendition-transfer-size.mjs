/** 🎭️ Measures the size of packing existing release renditions without writing another release. */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { deflateSync, inflateSync } from "node:zlib";

const root = join(process.argv[2] ?? "../staffage.semio-tech.com", "assets");
let sourceBytes = 0;
let packedBytes = 0;
let count = 0;
let largest = 0;
const started = performance.now();

for (const name of readdirSync(root)) {
  if (!name.startsWith("🔣") || !name.endsWith(".js")) continue;
  const module = readFileSync(join(root, name));
  const body = /^\s*(?:var|const|let)\s+([^\s=]+)\s*=\s*JSON\.parse\((.*)\);\s*export\s*\{\s*\1 as default\s*\};?\s*$/su.exec(module.toString());
  if (body === null) continue;
  const json = JSON.parse(body[2]);
  const { rendition } = JSON.parse(json);
  if (rendition === undefined) continue;
  const packed = deflateSync(json);
  assert.equal(inflateSync(packed).toString(), json, `${rendition.asset}/${rendition.style}`);
  const bytes = Buffer.byteLength(`export default "${packed.toString("base64")}";\n`);
  sourceBytes += module.length;
  packedBytes += bytes;
  largest = Math.max(largest, bytes);
  count++;
}

assert.equal(count, 2325);
console.log({ count, sourceBytes, packedBytes, largest, bytesSaved: sourceBytes - packedBytes, elapsedMs: Math.round(performance.now() - started) });
