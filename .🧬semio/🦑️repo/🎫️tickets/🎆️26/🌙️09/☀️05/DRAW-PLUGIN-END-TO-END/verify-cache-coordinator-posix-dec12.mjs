/** 🧰️ Checks the exact coordinator's macOS unlink and per-owner refusal bodies in owned fixtures. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { chmod, lstat, mkdir, mkdtemp, rm, symlink, unlink } from "node:fs/promises";
import { join, resolve } from "node:path";

const [output] = process.argv.slice(2);
assert(process.platform !== "win32" && output && resolve(output).startsWith(resolve(import.meta.dir, "🗑️generated") + "/"));
const stage = ".cache/gcp2";
const { bases } = await Bun.file(join(stage, "stage.json")).json();
const runner = Object.keys(bases).find(file => file.includes("/🏃️runner/"));
const source = await Bun.file(join(stage, "tree", runner)).text();
assert.equal(new Bun.CryptoHasher("sha256").update(source).digest("hex"), "5bbc0ea83ae1a710852e85f34e72d2a638394c2b3efdc74570f7393d30884847");
const compile = body => new Bun.Transpiler({ loader: "ts" }).transformSync(body);
const begin = source.indexOf("async function unlinkPath(");
const end = source.indexOf("/** 🗑️ Removes one tree", begin);
assert(begin >= 0 && end > begin);
const remove = new Function("unlink", "chmod", "lstat", compile(source.slice(begin, end)) + ";return unlinkPath")(unlink, chmod, lstat);
const fixture = await mkdtemp(join(output, "peer-unlink-"));
const parent = join(fixture, "parent"), outside = join(fixture, "out"), path = join(parent, "link");
try {
  await mkdir(parent, { mode: 0o700 });
  await mkdir(outside, { mode: 0o700 });
  await symlink(outside, path, "dir");
  await chmod(parent, 0o500);
  await assert.rejects(remove(path), { code: "EACCES" });
  assert.equal((await lstat(outside)).mode & 0o777, 0o700);
  assert((await lstat(path)).isSymbolicLink());
  await chmod(parent, 0o700);
  await remove(path);
  await remove(path);
} finally {
  await chmod(parent, 0o700).catch(() => undefined);
  await rm(fixture, { recursive: true, force: true });
}

const delegateBegin = source.indexOf("  for(const row of deferred){");
const delegateEnd = source.indexOf("  const normalPlans=", delegateBegin);
assert(delegateBegin > end && delegateEnd > delegateBegin);
const delegate = new Function(compile("return async ({ ports, deferred, request, output, machine, text, failed, delegated, notes }) => {" + source.slice(delegateBegin, delegateEnd) + "}"))();
const calls = [];
const context = {
  ports: { signal: new AbortController().signal, delegate: async owner => {
    calls.push(owner);
    if (owner === "cargo") throw Object.assign(new Error("No space for the owner claim"), { code: "ENOSPC" });
    return "owner settled";
  } },
  deferred: [{ id: "rest", owner: "cargo", slot: 0 }, { id: "inner", owner: "nx", slot: 1 }],
  request: { dryRun: false, reclaimBytes: 4 * 1024 ** 3 },
  output: { language: "en" },
  machine: null,
  text: key => key,
  failed: [],
  delegated: [],
  notes: [],
};
await delegate(context);
assert.deepEqual(calls, ["cargo", "nx"]);
const sql = new Database(":memory:");
try {
  assert.deepEqual(sql.query("select json_extract(?, '$[0].target') as target, json_extract(?, '$[0].owner') as succeeded, case when json_array_length(?) > 0 then 1 else 0 end as exitCode").get(JSON.stringify(context.failed), JSON.stringify(context.delegated), JSON.stringify(context.failed)),
    { target: "rest", succeeded: "nx", exitCode: 1 });
} finally { sql.close(); }
assert.deepEqual(context.failed, [{ target: "rest", name: "cargo", message: "No space for the owner claim" }]);
assert.deepEqual(context.delegated, [{ owner: "nx", text: "owner settled" }]);
console.log("POSIX unlink and per-owner failure continuation passed on extracted exact coordinator functions");
