/** 🧰️ Releases the owned descriptor compile lane after publication if the Layout guest still needs image space. */
import assert from "node:assert/strict";
import { readFile, statfs } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { readLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import { selectedLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🎯️selected/🟦️.ts";

const [runId, mount, descriptorId, guestId, sourceRoot, sourceDigest, minimum] = process.argv.slice(2);
assert.match(runId, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
assert.match(descriptorId, /^q[a-f0-9]{6}$/u);
assert.match(guestId, /^p[a-f0-9]{6}$/u);
assert.match(sourceDigest, /^[a-f0-9]{64}$/u);
const target = Number(minimum);
assert.ok(Number.isSafeInteger(target) && target > 0);
const run = join(".cache/f/runs", runId);
const cache = join(mount, "u");
const initial = readLaneV1(cache, descriptorId);
const guest = readLaneV1(cache, guestId);
assert.deepEqual(initial?.crates, ["semio-plugin-describe"]);
assert.deepEqual(guest?.crates, ["semio-hub-layout-component"]);
assert.equal(initial.agent, guest.agent);
assert.equal(initial.session, guest.session);
const marker = JSON.parse(await readFile(join(cache, "l", descriptorId, "semio-snapshot-root.json"), "utf8"));
assert.equal(marker.root, sourceRoot);
const guestMarker = JSON.parse(await readFile(join(cache, "l", guestId, "semio-snapshot-root.json"), "utf8"));
assert.equal(guestMarker.root, sourceRoot);

const deadline = Date.now() + 30 * 60_000;
const prefix = '{"version":1,"kind":"descriptor-emitter-prerequisite"';
while (Date.now() < deadline) {
  const receipt = JSON.parse(await readFile(join(run, "run.json"), "utf8"));
  assert.equal(receipt.id, runId);
  assert.ok(receipt.command.includes("stage-layout-catalog.ts publish-layout-release-component"));
  if (receipt.state !== "running") break;
  const log = await readFile(join(run, "output.log"), "utf8");
  assert.ok(log.includes(sourceDigest));
  const events = log.split("\n").filter(line => line.startsWith(prefix)).map(line => JSON.parse(line));
  const started = events.find(row => row.mode === "release" && row.stage === "started");
  if (started && events.some(row => row.attempt === started.attempt && row.stage === "complete")) {
    const current = readLaneV1(cache, descriptorId);
    if (!current) break;
    assert.equal(current.createdMs, initial.createdMs);
    assert.equal(current.session, initial.session);
    const before = await statfs(mount);
    if (before.bavail * before.bsize >= target) break;
    const plan = selectedLaneV1(cache, descriptorId, false);
    if (plan.status === "eligible") {
      const result = selectedLaneV1(cache, descriptorId, true);
      const after = await statfs(mount);
      console.log(JSON.stringify({ runId, result, freeBefore: before.bavail * before.bsize, freeAfter: after.bavail * after.bsize }));
      if (result.status === "removed" || result.status === "unavailable") break;
    }
  }
  await delay(5000);
}
