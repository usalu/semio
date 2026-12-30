import { Gunzip } from "fflate";
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { createReadStream, readFileSync } from "node:fs";
import { join } from "node:path";
const root = join(import.meta.dir, "🗑️generated/b");
const manifest = JSON.parse(readFileSync(join(root, "🧾️packed.json"), "utf8"));
const entry = manifest.files.find((row: { path: string }) => row.path.endsWith("semio_hub_shooting_component.core.wasm"));
assert(entry);
const hash = createHash("sha256"); let size = 0;
const decoder = new Gunzip(chunk => { hash.update(chunk); size += chunk.length; });
for (const part of entry.parts) {
  const partHash = createHash("sha256"); let bytes = 0;
  for await (const chunk of createReadStream(join(root, part.path), { highWaterMark: 65536 })) {
    partHash.update(chunk); bytes += chunk.length; decoder.push(chunk, false);
  }
  assert.equal(bytes, part.bytes); assert.equal(partHash.digest("hex"), part.sha256);
}
decoder.push(new Uint8Array(), true);
assert.equal(size, entry.bytes); assert.equal(hash.digest("hex"), entry.sha256);
console.log(`fflate reconstructed ${size} bytes: ${entry.sha256}`);
