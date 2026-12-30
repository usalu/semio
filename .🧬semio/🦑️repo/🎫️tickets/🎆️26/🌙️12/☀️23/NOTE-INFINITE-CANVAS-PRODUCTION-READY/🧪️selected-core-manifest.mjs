import { createHash } from "node:crypto";
import { open } from "node:fs/promises";
import { Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { createGunzip } from "node:zlib";
import { Blake3Hasher } from "../../../../../../../🧰️framework/🔨️modules/🔏️hash/🟦️.ts";

export async function inspectSelectedCore({ profile, expected, generation, gzipPath, signal, maxCompressedBytes, maxDecodedBytes, onProgress = () => {} }) {
  const digest = value => /^[a-f0-9]{64}$/.test(value);
  const extent = value => Number.isSafeInteger(value) && value >= 0;
  if (!["prototype", "release"].includes(profile) || expected.profile !== profile || !digest(expected.sha256) || !digest(generation.sha256) || !extent(expected.bytes) || !extent(maxCompressedBytes) || !extent(maxDecodedBytes) || expected.bytes > maxDecodedBytes || !expected.core || !generation.id) throw Error("invalid selection or bounds");
  signal?.throwIfAborted();
  const file = await open(gzipPath, "r");
  try {
    const before = await file.stat({ bigint: true });
    if (!before.isFile() || before.size > BigInt(maxCompressedBytes)) throw Error("invalid compressed extent");
    const compressedHash = new Blake3Hasher(), decodedHash = new Blake3Hasher(), sha = createHash("sha256");
    let compressedBytes = 0, decodedBytes = 0, compressedMaxChunk = 0, decodedMaxChunk = 0;
    const compressed = new Transform({ transform(chunk, _encoding, done) {
      compressedBytes += chunk.length; compressedMaxChunk = Math.max(compressedMaxChunk, chunk.length);
      if (compressedBytes > maxCompressedBytes) return done(Error("compressed overrun"));
      compressedHash.update(chunk); try { onProgress({ compressedBytes, decodedBytes }); } catch (error) { return done(error); } if (signal?.aborted) return done(signal.reason); done(null, chunk);
    }});
    const decoded = new Writable({ write(chunk, _encoding, done) {
      decodedBytes += chunk.length; decodedMaxChunk = Math.max(decodedMaxChunk, chunk.length);
      if (decodedBytes > maxDecodedBytes || decodedBytes > expected.bytes) return done(Error("decoded overrun"));
      decodedHash.update(chunk); sha.update(chunk); done();
    }});
    await pipeline(file.createReadStream({ autoClose: false, highWaterMark: 65536 }), compressed, createGunzip(), decoded, { signal });
    signal?.throwIfAborted();
    const after = await file.stat({ bigint: true });
    if (["dev", "ino", "size", "mtimeNs", "ctimeNs"].some(key => before[key] !== after[key]) || BigInt(compressedBytes) !== before.size) throw Error("compressed source changed");
    const decodedSha256 = sha.digest("hex");
    if (decodedBytes !== expected.bytes || decodedSha256 !== expected.sha256) throw Error("selected core receipt mismatch");
    const hex = bytes => Buffer.from(bytes).toString("hex");
    return { version: 1, generation, profile, core: expected.core, selected: { bytes: decodedBytes, sha256: decodedSha256, blake3: hex(decodedHash.digest()) }, gzip: { bytes: compressedBytes, blake3: hex(compressedHash.digest()) }, observations: { compressedMaxChunk, decodedMaxChunk } };
  } finally { await file.close(); }
}
