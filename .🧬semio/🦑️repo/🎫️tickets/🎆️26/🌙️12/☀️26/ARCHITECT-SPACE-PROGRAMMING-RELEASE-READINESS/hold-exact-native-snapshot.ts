import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { basename, isAbsolute, join, resolve } from "node:path";
import { withExistingCheckoutSnapshotV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [runId, sourceRoot, digest] = process.argv.slice(2);
assert.ok(runId && /^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u.test(runId));
assert.ok(digest && /^[a-f0-9]{64}$/u.test(digest));
assert.ok(sourceRoot && isAbsolute(sourceRoot) && basename(sourceRoot) === digest.slice(0, 12));
const workspace = resolve(import.meta.dir, "../../../../../../..");
const release = join(import.meta.dir, "🗑️generated", `hold-${digest.slice(0, 12)}.release`);
const receipt = join(workspace, ".cache", "f", "runs", runId, "run.json");
const readRun = async () => JSON.parse(await readFile(receipt, "utf8"));
const initial = await readRun();
assert.ok(initial.command?.startsWith("repo tools exec --light repo -- dev browser-describe architect"));
assert.ok(!existsSync(release), "The snapshot hold was already released.");

const controller = new AbortController();
const stop = () => controller.abort();
const expires = Date.now() + 4 * 60 * 60 * 1000;
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try {
  await withExistingCheckoutSnapshotV1(workspace, sourceRoot, controller.signal, async snapshot => {
    assert.equal(snapshot.digest, digest);
    console.log(JSON.stringify({ held: snapshot.root, digest: snapshot.digest, pid: process.pid }));
    while (!controller.signal.aborted && Date.now() < expires && !existsSync(release)) {
      const result = await readRun().catch(() => undefined);
      if (result?.state === "finished" && result.exitCode === 0) break;
      await Bun.sleep(8000);
    }
    console.log(JSON.stringify({ releasing: snapshot.digest }));
  });
} finally {
  process.removeListener("SIGINT", stop);
  process.removeListener("SIGTERM", stop);
}
