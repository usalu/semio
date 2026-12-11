/** 🖼️ Opens the real Viewer browser gate only after the owned painted archive producer succeeds. */
import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileSha256 } from "./layout-publication-proof.mjs";

const [runId, cut, output] = process.argv.slice(2);
assert.match(runId ?? "", /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/);
assert.match(output ?? "", /^[a-z0-9-]{1,28}$/);
const ticket = import.meta.dirname;
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const receiptPath = join(root, ".cache/f/runs", runId, "run.json");
const producerLog = join(generated, "viewer-painted-governed-rebuild.log");
assert.ok(readFileSync(producerLog, "utf8").includes("Run " + runId + ":"), "Expected the owned painted archive command");
const start = performance.now();

for (;;) {
  const receipt = JSON.parse(readFileSync(receiptPath, "utf8"));
  assert.equal(receipt.id, runId);
  assert.match(receipt.command, /\bcargo -- test -j 1 --manifest-path .*layout\/Cargo\.toml -p /u);
  if (receipt.state === "finished") {
    assert.equal(receipt.exitCode, 0, "Painted archive producer failed");
    break;
  }
  assert.equal(receipt.state, "running");
  assert.ok(performance.now() - start < 4 * 60 * 60 * 1000, "Painted archive producer exceeded the gate deadline");
  await Bun.sleep(5000);
}

const archive = join(generated, "viewer-painted.semio-archive");
const file = statSync(archive);
assert.ok(file.isFile() && file.size > 32, "Expected the actual producer archive");
console.log(JSON.stringify({ bytes: file.size, sha256: fileSha256(archive) }));
const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
const child = Bun.spawn([repo, "capacity", "run", "--memory=3328", "--cpu=2", "--", repo, "tools", "exec", "--light", "node", "--",
  join(ticket, "layout-published-browser.mjs"), cut, "performance", output], {
  cwd: root, env: { ...process.env, SEMIO_JOURNEY_DRIVERS: "viewer-drawing" }, stdout: "inherit", stderr: "inherit",
});
const stop = () => child.kill();
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
try { process.exitCode = await child.exited; }
finally { process.off("SIGINT", stop); process.off("SIGTERM", stop); }
