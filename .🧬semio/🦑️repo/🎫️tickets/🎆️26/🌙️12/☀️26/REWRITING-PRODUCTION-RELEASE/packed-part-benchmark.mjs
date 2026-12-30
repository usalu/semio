import { createHash } from "node:crypto";
import { closeSync, openSync, readFileSync, readSync } from "node:fs";
import { performance } from "node:perf_hooks";
import { join } from "node:path";
import { createGunzip } from "node:zlib";

const root = "/Users/ueli/Documents/rewrite.semio-tech.com";
const manifest = JSON.parse(readFileSync(join(root, "🧾️packed.json"), "utf8"));
const file = manifest.files.find((entry) => entry.path.includes("trinity"));
const inputs = file.parts.map((part) => ({ ...part, fd: openSync(join(root, part.path), "r") }));
const read = (offset, length) => {
  const bytes = Buffer.allocUnsafe(length);
  let inputOffset = 0, filled = 0;
  for (const part of inputs) {
    if (offset >= inputOffset + part.bytes) { inputOffset += part.bytes; continue; }
    const from = Math.max(0, offset - inputOffset), size = Math.min(part.bytes - from, length - filled);
    if (readSync(part.fd, bytes, filled, size, from) !== size) throw new Error("short read");
    filled += size; offset += size; inputOffset += part.bytes;
    if (filled === length) break;
  }
  if (filled !== length) throw new Error("short input");
  return bytes;
};
let offset = 0;
for (const part of inputs) {
  if (createHash("sha256").update(read(offset, part.bytes)).digest("hex") !== part.sha256) throw new Error("original part digest");
  offset += part.bytes;
}
function ideal(firstPart, rate) {
  let next = 0, now = 0, first = null;
  const active = [];
  const add = () => { while (active.length < 3 && next < file.encodedBytes) { const size = Math.min(firstPart, file.encodedBytes - next); active.push(size); next += size; } };
  add();
  while (active.length) {
    const bytes = Math.min(...active), elapsed = bytes * active.length / rate;
    now += elapsed;
    for (let i = active.length - 1; i >= 0; i--) { active[i] -= bytes; if (active[i] === 0) active.splice(i, 1); }
    if (first === null) first = now;
    add();
  }
  return { firstSeconds: first, totalSeconds: now };
}
async function replay(size) {
  const expected = [];
  for (let at = 0; at < file.encodedBytes; at += size) expected.push(createHash("sha256").update(read(at, Math.min(size, file.encodedBytes - at))).digest("hex"));
  const decoder = createGunzip(), hash = createHash("sha256"), start = performance.now();
  let firstVerified, firstDecoded, decoded = 0;
  decoder.on("data", (chunk) => { if (firstDecoded === undefined) firstDecoded = performance.now() - start; decoded += chunk.length; hash.update(chunk); });
  for (let at = 0; at < file.encodedBytes; at += size) {
    const bytes = read(at, Math.min(size, file.encodedBytes - at));
    if (createHash("sha256").update(bytes).digest("hex") !== expected[at / size]) throw new Error("part digest");
    if (firstVerified === undefined) firstVerified = performance.now() - start;
    await new Promise((resolve, reject) => decoder.write(bytes, (error) => error ? reject(error) : resolve()));
  }
  await new Promise((resolve, reject) => { decoder.once("end", resolve); decoder.once("error", reject); decoder.end(); });
  const elapsedMs = performance.now() - start, digest = hash.digest("hex");
  if (decoded !== file.bytes || digest !== file.sha256) throw new Error("decoded digest");
  return { firstVerifiedMs: firstVerified, firstDecodedMs: firstDecoded, elapsedMs, decoded, digest };
}
try {
  console.log(JSON.stringify({ encodedBytes: file.encodedBytes, decodedBytes: file.bytes, encodedParts: file.parts.length, decodedSha256: file.sha256 }));
  for (const size of [8388608, 4194304, 2097152, 2097152, 4194304, 8388608]) {
    console.log(JSON.stringify({ partBytes: size, parts: Math.ceil(file.encodedBytes / size), replay: await replay(size), ideal10Mbps: ideal(size, 10_000_000 / 8), ideal100Mbps: ideal(size, 100_000_000 / 8), maxRssBytes: process.resourceUsage().maxRSS * 1024 }));
  }
} finally { for (const part of inputs) closeSync(part.fd); }
