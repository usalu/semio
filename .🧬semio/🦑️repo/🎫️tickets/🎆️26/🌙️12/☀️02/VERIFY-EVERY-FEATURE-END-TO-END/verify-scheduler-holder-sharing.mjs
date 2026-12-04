import { spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, readdir, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createInterface } from "node:readline";
import assert from "node:assert/strict";

const generated = resolve(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const root = await mkdtemp(join(generated, "holder-sharing-"));
const [rustc, queueModule] = process.argv.slice(2);
const binary = join(root, "hold-file.exe");
const compilation = spawnSync(rustc, ["--edition=2021", "-C", "debuginfo=0", "-o", binary, join(import.meta.dir, "hold-scheduler-file.rs")], { stdio: "inherit" });
if (compilation.status !== 0) throw compilation.error ?? new Error("Cannot compile the native file-handle probe");
const { writeLockHolderV1, removeLockHolderV1, joinLockQueueV1, listLockQueueV1, leaveLockQueueV1, ownTokenV1 } = await import(pathToFileURL(resolve(queueModule)).href);
const holder = join(root, "holder.json");
await rm(holder, { force: true });
const original = { pid: process.pid, token: "probe", operation: "before", since: 1, heartbeat: 1 };
writeLockHolderV1(root, original);

async function holdWhile(operation, duration = "160", path = holder, sharing = "1") {
  const child = spawn(binary, [path, duration, sharing], { stdio: ["ignore", "pipe", "inherit"] });
  const reader = createInterface({ input: child.stdout });
  const finished = once(child, "exit");
  try {
    assert.equal((await once(reader, "line"))[0], "held");
    await operation();
  } finally {
    reader.close();
    assert.deepEqual(await finished, [0, null]);
  }
}

await holdWhile(() => {
  const changed = { ...original, operation: "after", heartbeat: 2 };
  writeLockHolderV1(root, changed);
  return readFile(holder, "utf8").then(text => assert.deepEqual(JSON.parse(text), changed));
});
await holdWhile(async () => {
  assert.throws(() => writeLockHolderV1(root, original), { code: "EPERM" });
  assert.equal(JSON.parse(await readFile(holder, "utf8")).operation, "after");
  assert.equal((await readdir(root)).filter(name => /holder\.json\..*\.tmp$/.test(name)).length, 0);
}, "1200");
await holdWhile(() => removeLockHolderV1(root));
assert.equal((await readdir(root)).filter(name => name.startsWith("holder.json")).length, 0);
const queueName = joinLockQueueV1(root, { pid: process.pid, token: ownTokenV1(), operation: "queued" });
await holdWhile(() => {
  assert.deepEqual(listLockQueueV1(root), [{ name: queueName, alive: true }]);
}, "1200", join(root, "queue", queueName), "0");
leaveLockQueueV1(root, queueName);
assert.deepEqual(listLockQueueV1(root), []);
console.log("Windows holder replacement, removal, and contested queue read passed");
