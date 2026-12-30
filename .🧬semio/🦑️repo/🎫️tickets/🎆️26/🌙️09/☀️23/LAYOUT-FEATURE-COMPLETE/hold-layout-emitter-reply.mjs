/** 🔒️ Keeps an exact emitter reply available across a failed guest compilation and its restart. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { acquireResourceLease } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { machinePathV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { UNIT_CACHE_POLICY_V1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import { descriptorEmitterReleaseLeaseV1, descriptorEmitterPredecessorArtifactRequestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🤝️release-handoff/🟦️.ts";

const [runId, source] = process.argv.slice(2);
assert.match(runId, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u);
assert.match(source, /^\/Users\/ueli\/\.l\/3f08\/c\/[a-f0-9]{12}$/u);
const workspace = process.cwd();
const ledger = join(workspace, ".cache/f/runs", runId);
const products = repositoryCachePartitionRootDataV1(workspace, "products");
const controller = new AbortController();
const abort = () => controller.abort();
const json = async path => JSON.parse(await readFile(path, "utf8"));
const runRecord = () => json(join(ledger, "run.json"));
const wait = () => delay(5000, undefined, { signal: controller.signal });
let hold;

process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try {
  while (true) {
    const record = await runRecord();
    assert.ok(record.id === runId && record.command.includes("stage-layout-catalog.ts publish-layout-release-component"));
    if (record.state !== "running") break;
    const raw = await readFile(join(ledger, "output.log"), "utf8");
    const cut = raw.split("\n").find(line => line.startsWith("[snapshot] source root "));
    if (cut) {
      assert.ok(cut.startsWith("[snapshot] source root " + source + " digest "));
      const observed = [...raw.matchAll(/artifact-capture:[^"\n]*\/eh\/([a-f0-9]{32})"/gu)].at(-1)?.[1];
      if (observed) {
        const reply = descriptorEmitterPredecessorArtifactRequestV1(products, observed);
        const evidence = async () => {
          try {
            const [handoff, receipt] = await Promise.all([json(join(reply.path, "handoff.json")), json(join(reply.path, "compilation/receipt.json"))]);
            return handoff.request.id === observed && receipt.cwd === source && receipt.status === 0 &&
              /^[a-f0-9]{64}$/u.test(handoff.evidence.binarySha256) ? handoff.evidence.binarySha256 : undefined;
          } catch (error) {
            if (error.code === "ENOENT") return undefined;
            throw error;
          }
        };
        const digest = await evidence();
        if (digest) {
          hold = await acquireResourceLease({
            directory: machinePathV1(workspace, ".cache/b/l/m/data"),
            resource: descriptorEmitterReleaseLeaseV1(products, observed), mode: "shared", signal: controller.signal,
          });
          assert.equal(await evidence(), digest);
          console.log(JSON.stringify({ heldPredecessor: observed, sha256: digest, source, nativeRun: runId }));
          while ((await runRecord()).state === "running") await wait();
          if ((await runRecord()).exitCode !== 0) {
            await delay(UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds, undefined, { signal: controller.signal });
          }
          break;
        }
      }
    }
    await wait();
  }
} catch (error) {
  if (!controller.signal.aborted) throw error;
} finally {
  hold?.release();
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
