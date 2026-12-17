import assert from "node:assert/strict";
import { rename } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, parsePatch } from "diff";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/";
const expected = new Map([
  [root + "🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json", [
    "7003f503cd808eec73a23b91b90a0158adb1df2dde7d96c8ce4f63f3716eca58",
    "766a2b0b2f769d5bb770fb449d01d65049543a3cb58619a2a7eccc15393302cf",
  ]],
  [root + "🟦️.tsx", [
    "cff738a3a7b9e0da8eb0d69d32dd0c3b67ea6f7117e2e379c4259eea6f55a23d",
    "6e3faa4c009332848ffd59f321e4bf4f5ff539aeed5eaf29fc64abf97dd7b1f1",
  ]],
  [root + "🧪️tests/🖱️selection-focus/🟦️.tsx", [
    "d76b8a6516716a6010b4721a15edfd44b4c4fb5e95cdf8194d06042522bceb5e",
    "cd27d5a867383c73b205fd75127df800b30b3d78d29bb24407ecf1bde0d46d6e",
  ]],
]);
const generated = join(import.meta.dir, "🗑️generated");
const digest = (value: string) => new Bun.CryptoHasher("sha256").update(value).digest("hex");
const patch = await Bun.file(join(generated, "wand-pending.patch")).text();
assert.equal(digest(patch), "fe96988ed55e6229d370dc5590017e2be647aee0775a8c95866a7540ba8de02a");
const hunks = parsePatch(patch);
assert.equal(hunks.length, expected.size);

const changes = [];
for (const [path, [base, candidate]] of expected) {
  const change = hunks.find(item => item.oldFileName === path && item.newFileName === path);
  assert(change, "Missing exact patch for " + path);
  const original = await Bun.file(path).text();
  const current = digest(original);
  assert(current === base || current === candidate, "Shared file changed " + path);
  if (current === candidate) continue;
  const next = applyPatch(original, change);
  assert(next !== false, "Cannot apply exact patch to " + path);
  assert.equal(digest(next), candidate);
  changes.push({ path, base, candidate, original, next });
}
console.log("Verified exact Wand feedback additions", changes.map(({path, candidate}) => ({path, candidate})));
if (!process.argv.includes("--apply") || changes.length === 0) process.exit(0);

const stamp = Date.now() + "-" + process.pid;
const backup = join(generated, "wand-feedback-" + stamp + ".json");
await Bun.write(backup, JSON.stringify(changes) + "\n");
assert.deepEqual(await Bun.file(backup).json(), changes);
for (const [index, {path, base, candidate, next}] of changes.entries()) {
  const temporary = join(generated, "wand-feedback-" + stamp + "-" + index);
  await Bun.write(temporary, next);
  assert.equal(digest(await Bun.file(temporary).text()), candidate);
  assert.equal(digest(await Bun.file(path).text()), base, "Shared file changed before replacement " + path);
  await rename(temporary, path);
  assert.equal(digest(await Bun.file(path).text()), candidate, "Live readback " + path);
}
console.log("Verified live Wand feedback sources and local recovery bundle", backup);
