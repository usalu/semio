/** 🔒️ Keeps the exact warm Layout lane while its replacement waits for a host grant. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { readLaneV1, extendGuardedLaneRestartHoldV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { acquireResourceLease } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { machinePathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { descriptorEmitterReleaseLeaseV1, descriptorEmitterPredecessorArtifactRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts";

const [runId, cache, laneId, snapshotRoot, agent, verifiedRun] = process.argv.slice(2);
assert.match(runId, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
assert.match(laneId, /^p[a-f0-9]{6}$/u);
const run = join(".cache/f/runs", runId, "run.json");
const initial = readLaneV1(cache, laneId);
assert.deepEqual(initial?.crates, ["semio-hub-layout-component"]);
assert.equal(initial.agent, agent);
assert.equal(JSON.parse(await readFile(join(cache, "l", laneId, "semio-snapshot-root.json"), "utf8")).root, snapshotRoot);

const stop = new AbortController();
process.once("SIGTERM", () => stop.abort());
process.once("SIGINT", () => stop.abort());
let emitter;
try {
  if (verifiedRun !== undefined) {
    assert.match(verifiedRun, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
    const proofRoot = join(".cache/f/runs", verifiedRun);
    const proof = JSON.parse(await readFile(join(proofRoot, "run.json"), "utf8"));
    assert.equal(proof.exitCode, 0);
    assert.ok(proof.command.includes("stage-layout-catalog.ts verify-layout-release-emitter-predeces"));
    const log = await readFile(join(proofRoot, "output.log"), "utf8");
    const evidence = JSON.parse(log.split("\n").find(line => line.startsWith('{"predecessor":')) ?? "null");
    assert.equal(evidence?.source, snapshotRoot);
    const workspace = process.cwd();
    const products = repositoryCachePartitionRootDataV1(workspace, "products");
    const artifact = descriptorEmitterPredecessorArtifactRequestV1(products, evidence.predecessor);
    emitter = await acquireResourceLease({ directory: machinePathV1(workspace, ".cache/b/l/m/data"),
      resource: descriptorEmitterReleaseLeaseV1(products, evidence.predecessor), mode: "shared", signal: stop.signal });
    const reply = JSON.parse(await readFile(join(artifact.path, "handoff.json"), "utf8"));
    assert.equal(reply.request.id, evidence.predecessor);
    assert.equal(reply.evidence.binarySha256, evidence.sha256);
    console.log(JSON.stringify({ heldPredecessor: evidence.predecessor, source: snapshotRoot }));
  }
  while (true) {
    const record = JSON.parse(await readFile(run, "utf8"));
    assert.equal(record.id, runId);
    assert.ok(record.command.includes("retry-layout-after-warden.mjs"));
    if (record.state !== "running") break;
    const current = readLaneV1(cache, laneId);
    assert.equal(current?.createdMs, initial.createdMs, "The original warm lane needs to survive until admission");
    assert.equal(current.session, initial.session);
    assert.equal(current.agent, initial.agent);
    const now = Date.now();
    if (current.holdUntilMs > now && current.holdUntilMs - now < 12 * 60_000) {
      const extended = extendGuardedLaneRestartHoldV1(cache, laneId, { ...current, snapshotRoot }, now);
      if (extended !== undefined) console.log(JSON.stringify({ lane: laneId, heldUntil: new Date(extended).toISOString() }));
    }
    await delay(20_000, undefined, { signal: stop.signal });
  }
} catch (error) {
  if (!stop.signal.aborted) throw error;
} finally {
  emitter?.release();
}
