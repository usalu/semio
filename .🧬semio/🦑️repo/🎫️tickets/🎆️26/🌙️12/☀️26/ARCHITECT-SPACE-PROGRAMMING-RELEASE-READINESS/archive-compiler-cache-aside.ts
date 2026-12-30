import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { cp, lstat, readFile, readdir, rename, rm } from "node:fs/promises";
import { join } from "node:path";
import { acquireFreshResourceLeaseV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import { repositoryFundedDarwinCompilerPlacementV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts";
import { compilerLeftoverHoldersV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔄️rebirth/../🫳️holders.ts";

assert.equal(process.platform, "darwin");
const workspace = process.cwd();
const placement = repositoryFundedDarwinCompilerPlacementV1(workspace);
const source = join(placement.root, "unit-entries-aside");
const backup = join(import.meta.dir, "🗑️generated", "u0");
const temporary = backup + ".partial";
const resource = "native-fixed-image:" + placement.child.directory;

async function absent(path: string): Promise<boolean> {
 return await lstat(path).then(() => false, (error: NodeJS.ErrnoException) => {
  if (error.code !== "ENOENT") throw error;
  return true;
 });
}

async function inventory(root: string) {
 const device = (await lstat(root)).dev;
 const leaves: [string, string][] = [];
 const directories: string[] = [];
 async function walk(parts: string[]) {
  const relative = parts.join("/");
  const path = join(root, ...parts);
  const info = await lstat(path);
  assert.equal(info.dev, device);
  assert.ok(!info.isSymbolicLink());
  if (info.isDirectory()) {
   assert.ok(!parts.length || /^(e|r)(\/[a-f0-9]{2}(\/[a-f0-9]{64})?)?$/.test(relative), "Unexpected cache directory");
   directories.push(relative);
   for (const name of (await readdir(path)).sort()) await walk([...parts, name]);
  } else {
   assert.ok(info.isFile() && /^(e|r)\/[a-f0-9]{2}\/[a-f0-9]{64}\/[0-9]{15}-[a-f0-9]{6}\.json$/.test(relative), "Unexpected cache record");
   assert.ok(info.size < 1024 ** 2);
   const bytes = await readFile(path);
   const row = JSON.parse(bytes.toString("utf8"));
   assert.ok(Number.isInteger(row.version) && row.key === parts[2] && Array.isArray(row.outputs), "Unexpected cache record shape");
   leaves.push([relative, createHash("sha256").update(bytes).digest("hex")]);
  }
 }
 await walk([]);
 assert.equal(leaves.length, 4898, "Unexpected number of cache records");
 return { directories, leaves };
}

const signal = AbortSignal.timeout(60_000);
const lease = await acquireFreshResourceLeaseV1({ directory: placement.child.leaseDirectory, resource, mode: "exclusive", signal });
try {
 assert.equal(lease.mode, "exclusive");
 assert.equal(lease.resource, resource);
 assert.equal(compilerLeftoverHoldersV1(placement.child.leaseDirectory, placement.child.directory).filter(row => row.pid !== process.pid).length, 0, "Other compiler holders remain");
 assert.notEqual((await lstat(placement.root)).dev, (await lstat(workspace)).dev, "Compiler image must be mounted");
 assert.ok(await absent(backup) && await absent(temporary), "Retirement backup path already exists");
 const before = await inventory(source);
 assert.ok(before.leaves.every(([path]) => join(temporary, path).length <= 256), "Cache escrow path exceeds the repository path limit");
 await cp(source, temporary, { recursive: true, errorOnExist: true, force: false });
 assert.deepEqual(await inventory(temporary), before, "Cache backup did not reproduce the source bytes");
 assert.deepEqual(await inventory(source), before, "Cache source changed during copying");
 signal.throwIfAborted();
 await rename(temporary, backup);
 signal.throwIfAborted();
 await rm(source, { recursive: true });
 assert.ok(await absent(source));
 console.log("Preserved", before.leaves.length, "verified cache records before clearing the old aside directory.");
} finally {
 lease.release();
}
