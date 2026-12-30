import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip, createGzip } from "node:zlib";

const root = resolve(process.argv[2]);
const listing = JSON.parse(await readFile(resolve(root, "🔣️site.json"), "utf8"));
const owner = listing.files.find(({ path }) => /\/flow_core_bg-.*\.wasm$/u.test(path));
assert(owner && listing.build === "026c595a57b0cf6a");

async function gzip(level) {
  let packed = 0, decoded = 0;
  const sourceHash = createHash("sha256");
  const fingerprint = createHash("sha256");
  const started = performance.now();
  await pipeline(
    createReadStream(resolve(root, owner.path), { highWaterMark: 64 * 1024 }),
    new Transform({ transform(chunk, _encoding, done) { sourceHash.update(chunk); done(null, chunk); } }),
    createGzip({ level }),
    new Transform({ transform(chunk, _encoding, done) { packed += chunk.length; done(null, chunk); } }),
    createGunzip(),
    new Writable({ write(chunk, _encoding, done) { decoded += chunk.length; fingerprint.update(chunk); done(); } }),
  );
  assert.equal(decoded, owner.bytes);
  const sha256 = sourceHash.digest("hex");
  assert.equal(fingerprint.digest("hex"), sha256);
  return { level, packed, decoded, sha256, saved: decoded - packed, elapsedMs: Math.round(performance.now() - started) };
}
console.log(JSON.stringify({ build: listing.build, artifact: owner.path, results: [await gzip(6), await gzip(9)] }));
