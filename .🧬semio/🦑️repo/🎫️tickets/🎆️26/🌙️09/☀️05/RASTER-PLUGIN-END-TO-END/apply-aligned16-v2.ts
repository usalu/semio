import assert from "node:assert/strict";
import { rename } from "node:fs/promises";
import { join } from "node:path";
import { build } from "./aligned-checkpoint-v2-bundle.ts";

const generated = join(import.meta.dir, "🗑️generated");
const digest = (value: string) => new Bun.CryptoHasher("sha256").update(value).digest("hex");
const proof = await Bun.file(join(generated, "aligned16-v2-release-proof.json")).json();
assert.equal(proof.candidate, "aligned16-v2");
assert.equal(proof.receiptSha256, "0e1ee4b37084b031f3952e499b1ef22f21f9ba532927b5ea64b91a2f8286b811");
assert.equal(proof.artifactSha256, "1467a29778405049d2e6aacba329d58dee9f52ac8c0c5039156a95803b27f704");

const { originals, changed, expected } = await build();
assert.equal(changed.size, 6);
assert.equal(proof.candidates.length, 4);
for (const { path, sha256, base } of proof.candidates) {
  assert.equal(base, expected.get(path));
  assert.equal(sha256, digest(changed.get(path)!));
}
const changes = [];
for (const [path, next] of changed) {
  const original = originals.get(path)!;
  const base = expected.get(path)!;
  const candidate = digest(next);
  assert.equal(digest(original), base);
  assert.equal(digest(await Bun.file(path).text()), base, "Shared work changed " + path);
  changes.push({ path, base, candidate, original, next });
}
console.log("Verified six exact current bases and four receipt-bound runtime changes", changes.map(({path,candidate})=>({path,candidate})));
if (!process.argv.includes("--apply")) process.exit(0);

const stamp = Date.now() + "-" + process.pid;
const backup = join(generated, "aligned16-v2-live-" + stamp + ".json");
await Bun.write(backup, JSON.stringify(changes) + "\n");
assert.deepEqual(await Bun.file(backup).json(), changes);
for (const [index, {path,base,candidate,next}] of changes.entries()) {
  const temp = join(generated, "a16-" + stamp + "-" + index);
  await Bun.write(temp, next);
  assert.equal(digest(await Bun.file(temp).text()), candidate);
  assert.equal(digest(await Bun.file(path).text()), base, "Shared work changed before replacement " + path);
  await rename(temp, path);
  assert.equal(digest(await Bun.file(path).text()), candidate);
}
console.log("Verified live V2 source and recovery bundle", backup);
