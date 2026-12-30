/** 🧹️ Retires redundant Layout watchers after the successor takes both kinds of custody. */
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = ".cache/f/runs";
const native = "20261228T063326400Z-9286-2uy1ek";
const successor = "20261228T073236350Z-7306-znnhe4";
const successorWatch = "20261228T073555033Z-16969-4ndfo8";
const reply = "293157ce63b9434c974ae791d5c90649";
const read = (id, name) => readFile(join(root, id, name), "utf8");
const record = async id => JSON.parse(await read(id, "run.json"));
const old = [
  ["20261228T063518389Z-14488-vc431x", 14517, "hold-layout-restart-lane.mjs", "20261228T063326065Z-9278-zftugt"],
  ["20261228T063633455Z-18696-daj98h", 18937, "hold-layout-emitter-reply.mjs", native],
];
for (const id of [native, successor, successorWatch]) assert.equal((await record(id)).state, "running");
const custody = JSON.parse((await read(successorWatch, "output.log")).split("\n").find(line => line.startsWith('{"heldPredecessor":')) ?? "null");
assert.equal(custody?.heldPredecessor, reply);
assert.equal(custody.source, "/Users/ueli/.l/3f08/c/89c8c7948982");
for (const [id, child, entry, owner] of old) {
  const run = await record(id);
  if (run.state !== "running") continue;
  const command = execFileSync("ps", ["-p", String(child), "-o", "ppid=,command="], { encoding: "utf8" }).trim();
  assert.ok(command.startsWith(`${run.pid} `) && command.includes(entry) && command.includes(owner));
  process.kill(child, "SIGTERM");
  console.log(JSON.stringify({ retired: id, successorWatch, child }));
}
