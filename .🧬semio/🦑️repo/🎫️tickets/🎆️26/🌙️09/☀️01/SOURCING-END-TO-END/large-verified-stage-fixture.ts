import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { open, mkdir, mkdtemp, rm, stat } from "node:fs/promises";
import { join } from "node:path";
const { stageVerifiedArtifactsV1 } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts"));

const size = 15_250_984, chunk = 65_536;
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "large-stage-"));
const a = join(root, "a"), b = join(root, "b"), target = join(root, "published"), output = join(target, "binary");
async function create(path: string, last: number) {
  const file = await open(path, "wx"), hash = new Bun.CryptoHasher("sha256"), bytes = Buffer.alloc(chunk);
  for (let i = 0; i < bytes.length; i++) bytes[i] = (i * 37 + 11) & 255;
  try {
    for (let offset = 0; offset < size;) {
      const length = Math.min(chunk, size - offset), part = Buffer.from(bytes.subarray(0, length));
      if (offset + length === size) part[length - 1] = last;
      hash.update(part);
      let written = 0;
      while (written < length) { const result = await file.write(part, written, length - written, offset + written); assert.ok(result.bytesWritten); written += result.bytesWritten; }
      offset += length;
    }
  } finally { await file.close(); }
  return hash.digest("hex");
}
async function digest(path: string) {
  const file = await open(path, "r"), hash = createHash("sha256"), bytes = Buffer.alloc(chunk);
  try {
    for (;;) { const { bytesRead } = await file.read(bytes, 0, bytes.length, null); if (!bytesRead) break; hash.update(bytes.subarray(0, bytesRead)); }
    return hash.digest("hex");
  } finally { await file.close(); }
}
async function stage(source: string, hash: string, beforeCommit?: () => Promise<void>) {
  await stageVerifiedArtifactsV1(target, "synthetic-large-stage", new Map([["binary", source]]), new Map([["binary", hash]]), { leaseDirectory: root, beforeCommit });
}
try {
  const hashA = await create(a, 0x41), hashB = await create(b, 0x42);
  assert.equal(hashA, "88d9eee1d142af1f6c18805cc39ed1b8e2c2629ae404caf546ec4e42b29c1235");
  assert.equal(hashB, "cd7716e5e1a3b448bbc6959977c0d32f0bb27f9d997335d9122e1dce5ec1e161");
  assert.notEqual(hashA, hashB); assert.equal((await stat(a)).size, size); assert.equal((await stat(b)).size, size);
  assert.equal(await digest(a), hashA); assert.equal(await digest(b), hashB);
  await stage(a, hashA); assert.equal(await digest(output), hashA);
  let guards = 0;
  await assert.rejects(stage(b, hashB, async () => { guards++; throw Error("fixture guard refusal"); }), /fixture guard refusal/);
  assert.equal(guards, 1); assert.equal(await digest(output), hashA);
  await stage(b, hashB); assert.equal(await digest(output), hashB);
  const before = await stat(output, { bigint: true });
  guards = 0;
  await assert.rejects(stage(b, hashB, async () => { guards++; throw Error("fixture reuse guard refusal"); }), /fixture reuse guard refusal/);
  assert.equal(guards, 1); assert.equal(await digest(output), hashB);
  await stage(b, hashB); const after = await stat(output, { bigint: true });
  assert.equal(after.ino, before.ino); assert.equal(after.dev, before.dev); assert.equal(await digest(output), hashB);
  console.log(JSON.stringify({ result: "pass", bytes: size, differingOffset: size - 1, checks: ["guarded replacement preserves original", "replacement succeeds", "guarded reuse preserves replacement", "identical artifact reused", "independent SHA-256 agrees"] }));
} finally { await rm(root, { recursive: true, force: true }); }
