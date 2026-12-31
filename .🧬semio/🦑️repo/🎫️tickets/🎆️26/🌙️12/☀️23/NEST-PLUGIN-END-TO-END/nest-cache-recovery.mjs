import assert from "node:assert/strict";
import { lstatSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmdirSync, symlinkSync, unlinkSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const library = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const { readLeakedBirthCandidatesV1, realLeakedBirthPortsV1, sweepLeakedBirthsV1 } = await import(join(library, "🏗️build/🌡️host-capacity/🧹️disk-recovery/🥚️leaked-births/🟦️.ts"));
const { compilerStoreInUseV1 } = await import(join(library, "⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/♻️retire/🔒️usage.ts"));
const cutState = "/Volumes/SemioBuild/cut-state";
const name = "birth-12e19d5115530ad3386a4c13";
const directory = join(cutState, "b", name);
const flag = process.argv[2];
assert.ok(flag === "--dry-run" || flag === "--reclaim");
assert.equal(realpathSync(directory), directory);
const identity = lstatSync(directory, { bigint: true });
assert.ok(identity.isDirectory());
const anchor = lstatSync(join(directory, "fixed.dir"), { bigint: true });
assert.ok(anchor.isFile() && anchor.nlink === 1n);
assert.equal(JSON.parse(readFileSync(join(directory, "fixed.dir"), "utf8")).kind, "directory-partition");
const within = (path, parent) => path === parent || path.startsWith(parent + "/");
assert.ok(!within(realpathSync("node_modules"), cutState));

const base = realLeakedBirthPortsV1();
const rooted = async () => {
  const now = lstatSync(directory, { bigint: true });
  assert.equal(now.dev, identity.dev);
  assert.equal(now.ino, identity.ino);
  assert.equal(readdirSync(join(directory, "m", "hold")).length, 0);
  assert.equal(compilerStoreInUseV1(cutState), false);
  const attachments = await base.attached();
  assert.ok(attachments && attachments.every(row => !within(row.image, cutState) && row.mounts.every(mount => !within(mount, cutState))));
};

const scratch = mkdtempSync(join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "birth-probe-"));
const alias = join(scratch, ".cache");
try {
  symlinkSync(cutState, alias, "dir");
  const candidates = () => readLeakedBirthCandidatesV1(scratch)
    .filter(row => row.name === name)
    .map(row => {
      const expected = join(scratch, ".cache", "b", name);
      assert.equal(row.directory, expected);
      assert.equal(realpathSync(row.directory), directory);
      return { ...row, directory, image: join(directory, relative(expected, row.image)), mount: join(directory, relative(expected, row.mount)) };
    });
  assert.equal(candidates().length, 1);
  await rooted();
  const result = await sweepLeakedBirthsV1(scratch, {
    ...base,
    candidates,
    holders: async () => compilerStoreInUseV1(cutState) ? 1 : 0,
    remove: async candidate => {
      assert.equal(candidate, directory);
      await rooted();
      await base.remove(candidate);
    },
  }, { dryRun: flag === "--dry-run", language: "en", report: console.log });
  console.log(JSON.stringify(result));
  assert.equal(result[0]?.result, flag === "--dry-run" ? "would-remove" : "removed");
} finally {
  unlinkSync(alias);
  rmdirSync(scratch);
}
