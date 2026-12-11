/** 🖼️ Reuses the exact publication verified by the completed clock pair after its source lease expired. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { closeSync, openSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { fileSha256 } from "./layout-publication-proof.mjs";

const [output, mode] = process.argv.slice(2);
assert.match(output ?? "", /^[a-z0-9-]{1,28}$/);
assert.ok(mode === undefined || mode === "--verify-only");
const ticket = import.meta.dirname;
const root = resolve(ticket, "../../../../../../..");
const generated = join(ticket, "🗑️generated");
const modules = join(root, ".cache/b/p/m/browser/prototype/modules");
const layout = join(modules, "📏️layout");
const readJson = path => JSON.parse(readFileSync(path, "utf8"));
const paired = readJson(join(generated, "clock-ab-diag-vendor-20261210-comparison.json"));
const alternate = readJson(join(generated, "clock-hybrid-vendor-20261210/payload/diagnostic.json"));
const { baseline } = alternate;
const standard = paired.records.standard;
assert.equal(paired.diagnostic, true);
assert.equal(paired.rawHash, "9ca70025e71edc8e247ec949b868c8a42706896666fd9e766facda0b5455c4bc");
assert.equal(paired.rawHash, alternate.rawHash);
assert.equal(paired.rawHash, baseline.wasm);
assert.equal(paired.workerHash, alternate.workerHash);
assert.equal(standard.media.sha256, paired.records.hybrid.media.sha256);
assert.equal(standard.media.media.valid, true);
assert.deepEqual(standard.observed.failures, []);
const receipt = readJson(join(layout, "🧾️receipt.json"));
assert.equal(receipt.wasmSha256, baseline.wasm);
assert.equal(receipt.sourceTreeDigest, baseline.sourceTree);
assert.equal(receipt.semanticDescriptorSha256, baseline.semanticDescriptor);
assert.equal(receipt.pluginId, "layout");
assert.equal(receipt.profile, "prototype");
assert.equal(fileSha256(join(layout, "🛂️.descriptor.semio")), baseline.semanticDescriptor);
assert.equal(fileSha256(join(modules, "🧵️shard", "🟨️shard-worker.js")), paired.workerHash);

for (const [file, sha] of Object.entries(baseline.files)) {
  assert.equal(file, basename(file));
  assert.match(sha, /^[a-f0-9]{64}$/);
  assert.equal(fileSha256(join(layout, file)), sha, file);
}
if (mode === "--verify-only") {
  console.log(JSON.stringify({ raw: paired.rawHash, worker: paired.workerHash, verifiedBrowserFiles: Object.keys(baseline.files).length }));
  process.exit(0);
}
const proof = join(generated, output + "-module.json");
writeFileSync(proof, JSON.stringify(baseline.files, null, 2) + "\n", { flag: "wx" });
writeFileSync(join(generated, output + "-publication.json"), JSON.stringify({ ...baseline, worker: paired.workerHash }, null, 2) + "\n", { flag: "wx" });
const serverLog = output + "-serve.log";
const repo = process.env.SEMIO_LAYOUT_REPO ?? "repo";
const environment = { ...process.env, SEMIO_PROBE_OUT: output, SEMIO_JOURNEY_DRIVERS: "viewer-drawing",
  SEMIO_JOURNEY_REQUIRE_HMR_OFF: "1", SEMIO_JOURNEY_EXPECTED_WORKER_SHA256: paired.workerHash,
  SEMIO_JOURNEY_EXPECTED_MODULE_PROOF: proof, SEMIO_JOURNEY_SERVER_LOG: serverLog };
function start(tool, file, log) {
  const descriptor = openSync(join(generated, log), "wx");
  try {
    const child = spawn(repo, ["tools", "exec", "--light", tool, "--", join(ticket, file)], { cwd: root, env: environment, stdio: ["ignore", descriptor, descriptor] });
    const done = new Promise((resolve, reject) => {
      child.once("error", reject);
      child.once("exit", code => resolve(code ?? 1));
    });
    return { child, done };
  } finally { closeSync(descriptor); }
}
const server = start("bun", "serve-existing-layout.ts", serverLog);
let browser;
const stop = child => { if (child?.exitCode === null && child.signalCode === null) child.kill(); };
const interrupt = () => { stop(browser?.child); stop(server.child); };
process.once("SIGTERM", interrupt);
process.once("SIGINT", interrupt);
try {
  browser = start("python", "react-worker-wait.py", output + "-chromium.log");
  const result = await Promise.race([browser.done, server.done.then(code => code || 1)]);
  process.exitCode = result;
} finally {
  stop(browser?.child);
  stop(server.child);
  await Promise.allSettled([browser?.done, server.done]);
  process.off("SIGTERM", interrupt);
  process.off("SIGINT", interrupt);
}
