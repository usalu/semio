import { strict as assert } from "node:assert";
import { link, lstat, mkdtemp, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { observeInstallerMemberV1 } from "./installer-archive-observe.ts";

const ticket = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(await readFile(join(ticket, "installer-archive-observe-vectors.json"), "utf8"));
const { payload, sha256, cases } = fixture;
const dir = await realpath(await mkdtemp(join(ticket, "🗑️generated", "ar-")));
const signal = new AbortController().signal;
const original = join(dir, "original");
const alias = join(dir, "alias");
const destination = join(dir, "retained");
const wrong = join(dir, "wrong");
const symbolic = join(dir, "symbolic");
try {
  assert.deepEqual(cases, ["shared inode copy", "wrong digest", "byte bound", "occupied destination", "symlink", "cancelled"]);
  await writeFile(original, payload, { flag: "wx", mode: 0o600 });
  await link(original, alias);
  const a = await lstat(original), b = await lstat(alias);
  assert.equal(a.nlink, 2);
  assert.equal(a.ino, b.ino);
  const { claim } = await observeInstallerMemberV1(alias, 1024, signal, sha256, destination);
  const retained = await lstat(destination);
  assert.equal(claim.sha256, sha256);
  assert.equal(claim.byteLength, payload.length);
  assert.equal(await readFile(destination, "utf8"), payload);
  assert.notEqual(retained.ino, a.ino);
  assert.equal(retained.nlink, 1);
  if (process.platform !== "win32") assert.equal(retained.mode & 0o777, 0o600);
  await assert.rejects(observeInstallerMemberV1(alias, 1024, signal, "0".repeat(64), wrong));
  await assert.rejects(observeInstallerMemberV1(alias, payload.length - 1, signal, sha256, wrong));
  await assert.rejects(observeInstallerMemberV1(alias, 1024, signal, sha256, destination), { code: "EEXIST" });
  if (process.platform !== "win32") {
    await symlink(alias, symbolic);
    await assert.rejects(observeInstallerMemberV1(symbolic, 1024, signal, sha256, wrong));
  }
  await assert.rejects(observeInstallerMemberV1(alias, 1024, AbortSignal.abort(), sha256, wrong));
  await assert.rejects(lstat(wrong), { code: "ENOENT" });
  console.log(JSON.stringify({ kind: "installer-archive-observer-fixture", cases: cases.length, oracle: sha256 }));
} finally {
  await rm(dir, { recursive: true, force: true });
}
