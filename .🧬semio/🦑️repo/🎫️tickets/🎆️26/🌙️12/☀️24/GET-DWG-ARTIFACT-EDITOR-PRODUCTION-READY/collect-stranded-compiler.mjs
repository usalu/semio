import assert from "node:assert/strict";
import { lstatSync, readdirSync, rmSync } from "node:fs";
import { lstat, realpath, statfs } from "node:fs/promises";
import { isAbsolute, join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = await realpath(process.cwd());
const path = join(root, ".cache", "b", "r-stranded-1798308303855");
assert.equal(await realpath(path), path);
const directory = await lstat(path, { bigint: true });
assert.ok(directory.isDirectory());
const sameDirectory = current => current.dev === directory.dev && current.ino === directory.ino;
const below = entry => {
  const name = relative(path, resolve(entry));
  return name === "" || (!name.startsWith("..") && !isAbsolute(name));
};
const load = pathname => import(pathToFileURL(join(root, pathname)));
const { compilerStoreInUseV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔒️usage.ts");
const { meshMountsV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs");
const verifyIdle = () => {
  const mounts = meshMountsV1(undefined, root);
  assert.ok(mounts, "Unavailable mount table");
  assert.ok(!mounts.some(mount => below(mount.path)), "Nested cache mount");
  assert.equal(compilerStoreInUseV1(path), false, "Compiler cache is in use");
};

verifyIdle();
const now = Date.now();
const cutoff = BigInt(now - 60 * 60 * 1000);
const deadline = now + 30_000;
const nodes = [path];
let bytes = 0n;
let count = 0;
while (nodes.length > 0) {
  assert.ok(Date.now() < deadline, "Cache inspection timed out");
  const entry = nodes.pop();
  const stat = lstatSync(entry, { bigint: true });
  assert.equal(stat.dev, directory.dev, "Nested cache device");
  assert.ok(stat.mtimeMs < cutoff, "Recently written cache entry");
  if (stat.isDirectory()) {
    for (const name of readdirSync(entry)) nodes.push(join(entry, name));
  } else {
    assert.ok(stat.isFile() || stat.isSymbolicLink(), "Unexpected cache entry");
    bytes += stat.blocks * 512n;
  }
  count++;
}

const freeBytes = async () => {
  const volume = await statfs(root, { bigint: true });
  return volume.bavail * volume.bsize;
};
console.log(JSON.stringify({ entries: count, allocatedBytes: String(bytes) }));
if (process.argv.includes("--remove")) {
  verifyIdle();
  assert.ok(sameDirectory(await lstat(path, { bigint: true })));
  const before = await freeBytes();
  rmSync(path, { recursive: true, force: false });
  console.log(JSON.stringify({ freedBytes: String((await freeBytes()) - before) }));
}
