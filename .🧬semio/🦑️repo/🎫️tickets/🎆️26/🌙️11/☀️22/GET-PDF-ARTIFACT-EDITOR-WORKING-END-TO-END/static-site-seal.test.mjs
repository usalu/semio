import assert from "node:assert/strict";
import filesystem from "node:fs";
import { lstat, mkdir, mkdtemp, readFile, rm, symlink, utimes, writeFile } from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { setTimeout as delay } from "node:timers/promises";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { publishVerifiedReceipt, snapshotSite, verifySiteSeal } from "./static-site-seal.mjs";

const fixture = JSON.parse(await readFile(new URL("./static-site-seal-vectors.json", import.meta.url), "utf8"));

test("sealing refuses an in-place rewrite that restores the original modification time", async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  const file = join(parent, "index.html"), timestamp = new Date("2026-01-01T00:00:00.000Z");
  const create = filesystem.createReadStream;
  try {
    await writeFile(file, "old bytes");
    await utimes(file, timestamp, timestamp);
    const before = await lstat(file, { bigint:true });
    filesystem.createReadStream = function (path, ...args) {
      if (path !== file) return create.call(this, path, ...args);
      return (async function* () {
        const original = await readFile(file);
        await delay(30);
        await writeFile(file, "new bytes");
        await utimes(file, timestamp, timestamp);
        yield original;
      })();
    };
    syncBuiltinESMExports();
    await assert.rejects(snapshotSite(parent, "1".repeat(64)), /changed while sealing/u);
    const current = await lstat(file, { bigint:true });
    assert.equal(current.ino, before.ino);
    assert.equal(current.size, before.size);
    assert.equal(current.mtimeNs, before.mtimeNs);
    assert.notEqual(current.ctimeNs, before.ctimeNs);
  } finally {
    filesystem.createReadStream = create;
    syncBuiltinESMExports();
    await rm(parent, { recursive:true, force:true });
  }
});

test("sealing refuses a file added after its directory has been listed", async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  const file = join(parent, "index.html"), late = join(parent, "late.js");
  const create = filesystem.createReadStream;
  try {
    await writeFile(file, "initial page");
    filesystem.createReadStream = function (path, ...args) {
      if (path !== file) return create.call(this, path, ...args);
      return (async function* () {
        const original = await readFile(file);
        await delay(30);
        await writeFile(late, "new asset");
        yield original;
      })();
    };
    syncBuiltinESMExports();
    await assert.rejects(snapshotSite(parent, "1".repeat(64)), /directory changed while sealing/u);
    assert.equal(await readFile(late, "utf8"), "new asset");
  } finally {
    filesystem.createReadStream = create;
    syncBuiltinESMExports();
    await rm(parent, { recursive:true, force:true });
  }
});

test("the final custody check detects an edit to an already hashed asset", async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  const files = [join(parent, "index.html"), join(parent, "script.js")];
  const create = filesystem.createReadStream;
  let earlier = null;
  try {
    await Promise.all(files.map(file => writeFile(file, "old bytes")));
    filesystem.createReadStream = function (path, ...args) {
      if (!files.includes(path)) return create.call(this, path, ...args);
      if (earlier === null) {
        earlier = path;
        return create.call(this, path, ...args);
      }
      return (async function* () {
        const original = await readFile(path);
        await delay(30);
        await writeFile(earlier, "new bytes");
        yield original;
      })();
    };
    syncBuiltinESMExports();
    await assert.rejects(snapshotSite(parent, "1".repeat(64)), /asset changed while sealing/u);
    assert.equal(await readFile(earlier, "utf8"), "new bytes");
  } finally {
    filesystem.createReadStream = create;
    syncBuiltinESMExports();
    await rm(parent, { recursive:true, force:true });
  }
});

test("publishes a complete release receipt once and accepts only identical retries", async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  try {
    const path = join(parent, "receipt.json");
    const release = { sha256: fixture.expected };
    await Promise.all([publishVerifiedReceipt(path, release), publishVerifiedReceipt(path, release)]);
    assert.deepEqual(JSON.parse(await readFile(path, "utf8")), release);
    await assert.rejects(publishVerifiedReceipt(path, { sha256: "1".repeat(64) }), /different/u);
    assert.deepEqual(JSON.parse(await readFile(path, "utf8")), release);
  } finally { await rm(parent, { recursive: true, force: true }); }
});

test("refuses a receipt alias even when its target has identical bytes", { skip: process.platform === "win32" }, async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  try {
    const receipt = { sha256: fixture.expected };
    const original = join(parent, "original.json"), alias = join(parent, "alias.json");
    await publishVerifiedReceipt(original, receipt);
    await symlink("original.json", alias);
    await assert.rejects(publishVerifiedReceipt(alias, receipt), /stable regular file/u);
    assert.deepEqual(JSON.parse(await readFile(original, "utf8")), receipt);
  } finally { await rm(parent, { recursive: true, force: true }); }
});

test("seals the complete staged tree and detects changes and late additions", async () => {
  const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
  try {
    await Promise.all(fixture.entries.map(async ([name, text]) => {
      const file = join(parent, name);
      await mkdir(dirname(file), { recursive: true });
      await writeFile(file, text);
    }));
    const capture = "1".repeat(64);
    const seal = await snapshotSite(parent, capture);
    assert.equal(seal.sha256, fixture.expected);
    assert.equal(seal.files, 3);
    await verifySiteSeal(parent, capture, seal);
    await assert.rejects(verifySiteSeal(parent, "2".repeat(64), seal), /capture/u);
    await writeFile(join(parent, "index.html"), "two");
    await assert.rejects(verifySiteSeal(parent, capture, seal), /inventory/u);
    await writeFile(join(parent, "index.html"), "one");
    await writeFile(join(parent, "new.js"), "");
    await assert.rejects(verifySiteSeal(parent, capture, seal), /inventory/u);
    await rm(join(parent, "new.js"));
    if (process.platform !== "win32") {
      await symlink("index.html", join(parent, "alias.html"));
      await assert.rejects(verifySiteSeal(parent, capture, seal), /regular/u);
    }
  } finally { await rm(parent, { recursive: true, force: true }); }
});

test("browser admission retains physical custody across byte-identical snapshots", async () => {
  const { admitAcceptanceSite, verifyAcceptanceSite } = await import("./static-site-seal.mjs");
  const { rename } = await import("node:fs/promises");
  const { basename } = await import("node:path");
  for (const [mode, retained] of fixture.custody) {
    const parent = await mkdtemp(fileURLToPath(new URL("./🗑️generated/site-seal-", import.meta.url)));
    try {
      const file = join(parent, "index.html"), extra = join(parent, "other.html");
      await writeFile(file, "one");
      const seal = { site: basename(parent), ...await snapshotSite(parent, "1".repeat(64)) };
      const admitted = await admitAcceptanceSite(parent, seal);
      await admitted.assertUnchanged();
      await delay(30);
      if (mode === "restored-content") {
        await writeFile(file, "two");
        await writeFile(file, "one");
      } else if (mode === "identical-replacement") {
        await writeFile(extra, "one");
        await rename(extra, file);
      } else if (mode === "transient-extra") {
        await writeFile(extra, "transient");
        await rm(extra);
      }
      assert.deepEqual(await verifyAcceptanceSite(parent, seal), admitted.identity, mode);
      if (retained) await admitted.assertUnchanged();
      else await assert.rejects(admitted.assertUnchanged(), /changed during browser acceptance/u, mode);
    } finally { await rm(parent, { recursive:true, force:true }); }
  }
});
