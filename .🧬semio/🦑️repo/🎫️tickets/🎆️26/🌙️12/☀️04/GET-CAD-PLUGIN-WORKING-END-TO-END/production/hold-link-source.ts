import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { basename, dirname, resolve } from "node:path";
import { snapshotLeaseGuardV1 } from "../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const [root, digest, run] = process.argv.slice(2);
assert.match(run, /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
assert.match(digest, /^sha256:[a-f0-9]{64}$/);
const report = resolve(".cache/f/runs", run, "run.json");
const schema = ["receipt", "execution", "lane"];

async function sourceRecords() {
  const files = await Promise.all(schema.map(part => Bun.file(root + "." + part + ".json").bytes()));
  const receipt = JSON.parse(new TextDecoder().decode(files[0]));
  assert.equal(receipt.snapshotRoot, root);
  assert.equal(receipt.digest, digest);
  return files.map(bytes => createHash("sha256").update(bytes).digest("hex"));
}

await snapshotLeaseGuardV1(dirname(root), basename(root), ".lock", async () => {
  const original = await sourceRecords();
  let status = await Bun.file(report).json();
  console.log("Held " + root + " for run " + run);
  while (status.state === "running") {
    await Bun.sleep(4000);
    status = await Bun.file(report).json();
  }
  assert.deepEqual(await sourceRecords(), original);
  console.log("Verified the held snapshot records through " + status.state + " (" + status.exitCode + ")");
});
