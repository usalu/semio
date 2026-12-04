import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { cp, mkdir, mkdtemp, readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { landCloneTreeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts";

assert.equal(process.platform, "win32");
const generated = join(import.meta.dir, "🗑️generated");
const directory = await mkdtemp(join(generated, "clone-probe-"));
const source = join(directory, "source");
await mkdir(source);
const digest = value => createHash("sha256").update(value).digest("hex");
const expected = new Map();
for (let branch = 0; branch < 24; branch += 1) {
  const name = "branch-" + branch;
  await mkdir(join(source, name));
  for (let index = 0; index < 48; index += 1) {
    const leaf = "item-" + index;
    const value = Buffer.alloc(512 + ((branch + index * 3) % 40) * 128, (branch + index) % 256);
    await writeFile(join(source, name, leaf), value);
    expected.set(join(name, leaf), digest(value));
  }
}

async function partitionedClone(target) {
  await mkdir(target);
  const names = await readdir(source);
  const options = { recursive: true, mode: constants.COPYFILE_FICLONE, verbatimSymlinks: true };
  for (let offset = 0; offset < names.length; offset += 4) {
    await Promise.all(names.slice(offset, offset + 4).map(name => cp(join(source, name), join(target, name), options)));
  }
}

async function check(target) {
  let count = 0;
  for (const branch of await readdir(target)) {
    for (const name of await readdir(join(target, branch))) {
      const expectedHash = expected.get(join(branch, name));
      assert.ok(expectedHash);
      assert.equal(digest(await readFile(join(target, branch, name))), expectedHash);
      count += 1;
    }
  }
  assert.equal(count, expected.size);
}

const measurements = [];
for (const [index, mode] of ["production", "partitioned", "partitioned", "production"].entries()) {
  const target = join(directory, "target-" + index);
  const start = performance.now();
  if (mode === "production") await landCloneTreeV1(source, target);
  else await partitionedClone(target);
  const elapsedMs = Math.round(performance.now() - start);
  await check(target);
  measurements.push({ mode, elapsedMs });
}
console.log(JSON.stringify({ directory, files: expected.size, measurements }, null, 2));
