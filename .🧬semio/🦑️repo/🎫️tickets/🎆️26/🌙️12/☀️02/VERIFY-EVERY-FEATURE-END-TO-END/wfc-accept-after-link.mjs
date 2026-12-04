import assert from "node:assert/strict";
import { stat } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { componentFileSha256 } from "./exact-component-input.mjs";

const [raw, previous, priorMtime, stagePrefix, waitArg = "3600000"] = process.argv.slice(2);
const digest = /^[a-f0-9]{64}$/u;
assert.match(previous ?? "", digest);
assert.match(stagePrefix ?? "", /^[a-z0-9-]+$/u);
const oldTime = Date.parse(priorMtime);
const wait = Number(waitArg);
assert.ok(Number.isFinite(oldTime) && Number.isSafeInteger(wait) && wait > 0);
const emitter = process.env.WFC_DESCRIPTOR_EMITTER;
const emitterSha = process.env.WFC_DESCRIPTOR_EMITTER_SHA256;
assert.ok(emitter);
assert.match(emitterSha ?? "", digest);

const deadline = performance.now() + wait;
let sha;
while (performance.now() < deadline) {
  const before = await stat(raw).catch(() => undefined);
  if (before?.isFile() && before.mtime.getTime() > oldTime) {
    const hash = await componentFileSha256(raw).catch(() => undefined);
    const after = await stat(raw).catch(() => undefined);
    if (hash && hash !== previous && before.size === after?.size &&
        before.mtimeMs === after.mtimeMs && before.ino === after.ino) {
      sha = hash;
      console.log(JSON.stringify({ linkedComponent: sha, bytes: after.size, linkedAt: after.mtime.toISOString() }));
      break;
    }
  }
  await Bun.sleep(Math.min(5000, Math.max(0, deadline - performance.now())));
}
assert.ok(sha, "No newly linked WFC component appeared before the watcher deadline");

const descriptor = stagePrefix + "-descriptor";
const path = name => fileURLToPath(new URL(name, import.meta.url));
const env = { ...process.env, WFC_DESCRIPTOR_DIRECTORY: descriptor };
const bun = (name, ...args) => Bun.spawn([process.execPath, path(name), ...args],
  { stdin: "ignore", stdout: "inherit", stderr: "inherit", env });

assert.equal(await bun("./describe-exact-component.mjs", emitter, raw, sha, descriptor, emitterSha).exited, 0,
  "The pinned emitter could not describe the newly linked component");
const outcomes = [];
for (const [variant, port] of [["wfc2d", "6190"], ["wfc3d", "6191"]]) {
  const label = stagePrefix + "-" + variant;
  const exitCode = await bun("./wfc-verified-browser-probe.mjs", raw, sha, label, port, variant).exited;
  outcomes.push({ variant, exitCode });
}
console.log(JSON.stringify({ component: sha, descriptor, outcomes }));
assert.ok(outcomes.every(row => row.exitCode === 0), "Current WFC acceptance failed");
