import assert from "node:assert/strict";
import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { checkoutSnapshotBaseV1, checkoutStageAbandonedV1, checkoutPidNamespaceV1, pruneAbandonedCheckoutStagesV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { processPidLivenessV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🫀️pid-existence/🟦️.ts";
import { architectBrowserDescriptorRunV1 } from "./browser-describe-receipt.ts";

const [run, stage] = process.argv.slice(2);
assert.ok(run && /^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u.test(run));
assert.ok(stage);
const workspace = resolve(import.meta.dir, "../../../../../../..");
const record = JSON.parse(readFileSync(join(workspace, ".cache", "f", "runs", run, "run.json"), "utf8"));
assert.ok(architectBrowserDescriptorRunV1(record.command) && record.state === "failed" && record.exitCode === 137);
assert.equal(record.terminator?.by, "warden");
assert.ok(stage.startsWith(`.t${record.terminator.pid}-`));
const base = checkoutSnapshotBaseV1(workspace);
const initial = lstatSync(base, { bigint: true });
assert.ok(initial.isDirectory());
const pidNamespace = checkoutPidNamespaceV1();
const absent = (name: string) => checkoutStageAbandonedV1(name, process.platform, pidNamespace, processPidLivenessV1);
assert.ok(absent(stage), "The recorded stage owner is still live or cannot be verified.");
const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const removed = await pruneAbandonedCheckoutStagesV1(workspace, process.env, observed => {
    const current = lstatSync(observed, { bigint: true, throwIfNoEntry: false });
    return observed === base && current?.isDirectory() === true && current.dev === initial.dev && current.ino === initial.ino &&
      readdirSync(observed, { withFileTypes: true }).every(entry => !entry.isDirectory() || !absent(entry.name) || entry.name === stage);
  }, controller.signal);
  assert.ok(removed.length <= 1 && removed.every(name => name === stage));
  assert.equal(lstatSync(join(base, stage), { throwIfNoEntry: false }), undefined, "The exact stage remains.");
  console.log(JSON.stringify({ run, base, removed }));
} finally {
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
