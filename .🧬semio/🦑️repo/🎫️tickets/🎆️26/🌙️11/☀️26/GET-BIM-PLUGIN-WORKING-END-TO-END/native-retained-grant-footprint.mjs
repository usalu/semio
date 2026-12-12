import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const extended = process.argv.includes("--extended");
const reservation = 384;
const allocationMiB = 96;
const grantId = process.env.SEMIO_HOST_CAPACITY_GRANT;
assert.ok(grantId, "A real capacity run grant is required");

const sampler = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts")).href);
const repo = Bun.which("repo");
assert.ok(repo, "The registered repo tool is required");
const pages = Buffer.alloc(allocationMiB * 1048576, 7);

function liveGrant() {
  const observation = spawnSync(repo, ["capacity", "status", "--json"], {encoding: "utf8", maxBuffer: 8 * 1048576, timeout: 5000});
  assert.equal(observation.status, 0, observation.stderr);
  const grant = JSON.parse(observation.stdout).grants.find(row => row.id === grantId);
  assert.ok(grant, "The exact grant must still be live");
  assert.equal(grant.operation, "command");
  assert.equal(grant.retainReservation, true);
  assert.equal(grant.reservedMegabytes, reservation);
  return grant;
}

const first = liveGrant();
const independentMiB = await sampler.observeTreeMegabytesV1(first.pid);
assert.ok(independentMiB >= allocationMiB, "Independent owner-tree sample must contain the retained allocation");

if (extended) console.log(JSON.stringify({version: 1, kind: "native-retained-command-diagnostic", pid: first.pid, startMs: first.startMs, repo}));
const observations = [];
for (let sample = 0; sample < (extended ? 24 : 8); sample++) {
  await Bun.sleep(1250);
  assert.equal(pages[sample * 4096], 7);
  const current = liveGrant();
  assert.equal(current.pid, first.pid);
  assert.equal(current.startMs, first.startMs);
  observations.push(current.observedMegabytes ?? null);
  if (current.observedMegabytes >= allocationMiB) break;
}
console.log(JSON.stringify({version: 1, kind: "native-retained-command-footprint", pid: first.pid, reservation, independentMiB, observations}));
assert.ok(observations.some(mib => mib >= allocationMiB), "Live native grant never observed its resident owner tree");
