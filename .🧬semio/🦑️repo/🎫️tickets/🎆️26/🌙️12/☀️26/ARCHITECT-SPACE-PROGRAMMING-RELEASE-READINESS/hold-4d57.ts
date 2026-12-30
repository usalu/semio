import assert from "node:assert/strict";
import { join, resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const root = "/Users/ueli/.l/3f08/c/4d57e3d48165";
const expected = "4d57e3d48165ad45943aca5defc994e29fcdd80a9a13d8d6c5b19faa693a9c01";
const release = Bun.file(join(import.meta.dir, "🗑️generated", "hold-4d57.release"));
const native = Bun.file(join(workspace, ".cache", "f", "runs", "20261228T202059130Z-29219-g02tqc", "run.json"));
const controller = new AbortController();
const stop = () => controller.abort();
const expires = Date.now() + 4 * 60 * 60 * 1000;
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  assert.equal(await release.exists(), false, "The snapshot hold was already released.");
  await withExistingCheckoutSnapshotV1(workspace, root, controller.signal, async snapshot => {
    assert.equal(snapshot.digest, expected);
    console.log(JSON.stringify({ held: snapshot.root, digest: snapshot.digest, pid: process.pid }));
    while (!controller.signal.aborted && Date.now() < expires && !(await release.exists())) {
      const result = await native.json().catch(() => undefined);
      if (result?.state === "finished" && result.exitCode === 0) break;
      await Bun.sleep(8000);
    }
    console.log(JSON.stringify({ releasing: snapshot.digest }));
  });
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
