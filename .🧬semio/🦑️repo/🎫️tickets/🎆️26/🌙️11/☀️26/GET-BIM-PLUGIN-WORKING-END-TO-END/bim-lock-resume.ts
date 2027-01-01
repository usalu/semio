import assert from "node:assert/strict";
import { mkdirSync, readFileSync, readdirSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { isAbsolute, join, relative, sep } from "node:path";
import { gunzipSync } from "node:zlib";

type Lifetime = { startedAtMs: number; finishedAtMs: number };
type Child = Lifetime & { command: string; state: string; exitCode: number };
type Checkpoint = { path: string; hash: string };
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const safeLock = (path: string) => path.endsWith("/Cargo.lock") &&
  path.split("/").every(part => !!part && part !== "." && part !== ".." && !/[\\:\u0000-\u001f]/u.test(part));

export function verifyLockRunSequence<T extends Child>(parent: Lifetime, planned: readonly string[], progress: readonly string[], children: readonly T[], prefix: string) {
  assert.equal(children.length, progress.length, "Expected one governed child per observed workspace");
  let previous = parent.startedAtMs;
  const completed: { path: string; child: T }[] = [];
  for (const [index, path] of progress.entries()) {
    assert.equal(path, planned[index], "Workspace is outside the reviewed ordered prefix");
    assert.ok(safeLock(path), "Invalid workspace lock path");
    const child = children[index]!;
    const expected = prefix + path.slice(0, -"Cargo.lock".length) + "Cargo.toml";
    assert.ok(child.command === expected || Buffer.byteLength(child.command) >= 196 && expected.startsWith(child.command),
      "Unexpected governed child command");
    assert.ok(child.startedAtMs >= previous && child.finishedAtMs >= child.startedAtMs &&
      child.finishedAtMs <= parent.finishedAtMs, "Governed child ran outside its resolver");
    previous = child.finishedAtMs;
    if (child.state === "finished" && child.exitCode === 0) completed.push({ path, child });
    else assert.equal(index + 1, children.length, "A failed child cannot precede resolver progress");
  }
  return completed;
}

export function retainedLockIsCurrent(mtime: number, run: Lifetime, sameBase: boolean) {
  return mtime <= run.finishedAtMs && (mtime >= run.startedAtMs || sameBase);
}

function physicalBytes(root: string, path: string) {
  const resolved = realpathSync(join(root, path));
  assert.equal(relative(root, resolved).split(sep).join("/"), path, "Physical lock escaped its workspace");
  const before = statSync(resolved);
  assert.ok(before.isFile() && before.size <= 16 * 1024 * 1024, "Invalid physical lock: " + path);
  const bytes = readFileSync(resolved);
  const after = statSync(resolved);
  assert.deepEqual([after.ino, after.size, after.mtimeMs, after.ctimeMs],
    [before.ino, bytes.length, before.mtimeMs, before.ctimeMs], "Physical lock changed while being captured");
  return { bytes, mtime: before.mtimeMs };
}

/** 📦️ Captures completed, physically retained locks from the abandoned owned resolver. */
export function captureAbandonedLocks(workspace: string, generated: string, output: string) {
  const resolver = "20261230T160755434Z-88724-v4z5k0";
  const pool = realpathSync(join(workspace, "..", "..", ".l", "5512", "pool-0"));
  const holder = pool + ".holder.json";
  const held = readFileSync(holder);
  const owner = JSON.parse(held.toString("utf8"));
  assert.equal(owner.holder, "pid 88734");
  assert.equal(owner.stage, join(generated, "am", "01"));
  assert.throws(() => process.kill(88734, 0), { code: "ESRCH" });
  const runs = join(workspace, ".cache", "f", "runs");
  const run = join(runs, resolver);
  const terminal = readFileSync(join(run, "run.json"));
  const parent = JSON.parse(terminal.toString("utf8"));
  assert.equal(parent.id, resolver);
  assert.equal(parent.state, "abandoned");
  assert.equal(parent.reason, "owner-gone");
  const receipt = readFileSync(join(generated, "anw-source.json"));
  const anchorPin = sha(receipt);
  assert.equal(anchorPin, "6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf");
  const anchor = JSON.parse(receipt.toString("utf8"));
  const readback = readFileSync(join(generated, "bim-native-lock-plan-readback-1744.json"));
  assert.equal(sha(readback), "914d8e83be51730d5b8a409d4d6e7bff963ceea321132628bf735393352f6b0d");
  const plan = JSON.parse(readback.toString("utf8"));
  assert.equal(plan.resolveId, resolver);
  assert.equal(plan.anchorPin, anchorPin);
  const log = gunzipSync(readFileSync(join(run, "output.log.gz")), { maxOutputLength: 4 * 1024 * 1024 }).toString("utf8");
  const progress = [...log.matchAll(/^\[stage\] \((\d+)\/(\d+)\) locking (.+)$/gm)].map((match, index) => {
    assert.equal(+match[1]!, index + 1);
    assert.equal(+match[2]!, plan.locks.regenerate.length);
    return match[3] + "/Cargo.lock";
  });
  const prefix = "repo tools exec --cwd " + workspace + " cargo -- update --workspace --manifest-path " + pool + "/";
  const parentDay = resolver.slice(0, 8);
  const lastDay = new Date(parent.finishedAtMs).toISOString().slice(0, 10).replaceAll("-", "");
  const children = readdirSync(runs).filter(name => /^\d{8}T/u.test(name) && name.slice(0, 8) >= parentDay && name.slice(0, 8) <= lastDay)
    .flatMap(name => {
      const file = join(runs, name, "run.json");
      try {
        const bytes = readFileSync(file);
        const child = JSON.parse(bytes.toString("utf8"));
        if (child.id === name && child.command?.startsWith(prefix) && child.startedAtMs >= parent.startedAtMs &&
            child.startedAtMs <= parent.finishedAtMs) return [{ ...child, recordHash: sha(bytes) }];
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      }
      return [];
    }).sort((a, b) => a.startedAtMs - b.startedAtMs);
  const completed = verifyLockRunSequence(parent, plan.locks.regenerate, progress, children, prefix);
  mkdirSync(output);
  const records = [];
  const stored = new Set<string>();
  for (const { child, path } of completed) {
    const { bytes, mtime } = physicalBytes(pool, path);
    let sameBase = false;
    if (mtime < child.startedAtMs) {
      try { sameBase = bytes.equals(physicalBytes(anchor.snapshot, path).bytes); } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
      }
    }
    if (!bytes.length || !retainedLockIsCurrent(mtime, child, sameBase)) continue;
    const hash = sha(bytes);
    if (!stored.has(hash)) {
      writeFileSync(join(output, hash), bytes, { flag: "wx" });
      stored.add(hash);
    }
    records.push({ path, hash, child: child.id, recordHash: child.recordHash });
  }
  assert.ok(readFileSync(holder).equals(held), "Retained pool holder changed during capture");
  const manifest = Buffer.from(JSON.stringify({ schema: "semio.bim.lock-resume/v1", anchorPin, sourceCut: anchor.sourceCut,
    resolver, terminalPin: sha(terminal), records }, null, 2) + "\n");
  writeFileSync(join(output, "locks.json"), manifest, { flag: "wx" });
  return { pin: sha(manifest), observed: completed.length, captured: records.length };
}

/** 🔏️ Reopens the exact selected lock payloads for the previously pinned source. */
export function readLockCheckpoint(directory: string, pin: string, anchorPin: string, sourceCut: string) {
  const physical = realpathSync(directory);
  const manifest = physicalBytes(physical, "locks.json").bytes;
  assert.equal(sha(manifest), pin, "Retained lock checkpoint changed");
  const data = JSON.parse(manifest.toString("utf8"));
  assert.equal(data.schema, "semio.bim.lock-resume/v1");
  assert.equal(data.anchorPin, anchorPin);
  assert.equal(data.sourceCut, sourceCut);
  const rows = new Map<string, string>();
  for (const { path, hash } of data.records as Checkpoint[]) {
    assert.ok(safeLock(path) && /^[a-f0-9]{64}$/u.test(hash) && !rows.has(path), "Invalid retained lock entry");
    rows.set(path, hash);
  }
  return (manifestPath: string) => {
    assert.ok(!isAbsolute(manifestPath) && manifestPath.endsWith("/Cargo.toml"), "Invalid requested lock manifest");
    const hash = rows.get(manifestPath.slice(0, -"Cargo.toml".length) + "Cargo.lock");
    if (!hash) return;
    const { bytes } = physicalBytes(physical, hash);
    assert.equal(sha(bytes), hash, "Retained lock object changed");
    return bytes;
  };
}

if (import.meta.main) {
  const [output] = process.argv.slice(2);
  assert.ok(output && /^[a-z0-9-]+$/u.test(output));
  const generated = join(import.meta.dirname, "🗑️generated");
  console.log(captureAbandonedLocks(process.cwd(), generated, join(generated, output)));
}
