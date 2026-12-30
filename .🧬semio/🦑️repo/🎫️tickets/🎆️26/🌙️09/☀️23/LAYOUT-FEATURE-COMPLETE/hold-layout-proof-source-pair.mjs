/** 🔒️ Keeps the approved source pair available while the exact release pipeline runs. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [nativeRun, installerRun, ...inputs] = process.argv.slice(2);
const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
assert.ok(runId.test(nativeRun) && runId.test(installerRun) && inputs.length === 4);
const workspace = process.cwd();
const inputsByCut = [[inputs[0], inputs[1]], [inputs[2], inputs[3]]];
const stopped = new AbortController();
const abort = () => stopped.abort();
const status = async id => {
  const run = JSON.parse(await readFile(join(workspace, ".cache/f/runs", id, "run.json"), "utf8"));
  assert.equal(run.id, id);
  assert.ok(["running", "finished", "failed"].includes(run.state));
  return run.state;
};
const hold = async index => {
  const entry = inputsByCut[index];
  if (entry) {
    const [root, digest] = entry;
    assert.ok(/^[a-f0-9]{64}$/u.test(digest));
    return withExistingCheckoutSnapshotV1(workspace, resolve(root), stopped.signal, async snapshot => {
      assert.equal(snapshot.digest, digest);
      console.log("Pinned Layout release checkout " + digest);
      await hold(index + 1);
    });
  }
  while (!stopped.signal.aborted) {
    const [native, installer] = await Promise.all([status(nativeRun), status(installerRun)]);
    console.log(JSON.stringify({ nativeRun, native, installerRun, installer }));
    if (installer !== "running" || native === "failed") return;
    await delay(60_000, undefined, { signal: stopped.signal });
  }
};
process.once("SIGTERM", abort);
process.once("SIGINT", abort);
try { await hold(0); }
catch (error) { if (!stopped.signal.aborted) throw error; }
finally {
  process.off("SIGTERM", abort);
  process.off("SIGINT", abort);
}
