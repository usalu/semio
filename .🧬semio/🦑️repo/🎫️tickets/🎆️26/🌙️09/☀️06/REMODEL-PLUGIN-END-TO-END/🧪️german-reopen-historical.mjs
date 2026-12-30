import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { Readable } from "node:stream";
import { createGunzip } from "node:zlib";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const base = "http://127.0.0.1:51705/";
const root = new URL("./🗑️generated/28/c5/", import.meta.url);
const out = resolve(process.argv[2]);
const expectedCore = "fd50b3853c0736cebd1cceda01eb999c2fe4da47ead8e3f5643135b7815d80c1";
const indexSha = "efbec579cc16361f4ea9336aa15e734576a65a939594d7c9988d03e2c1f4909d";
const workerSha = "e854417c7366d023f9fcdd846a17ce4ae5f7dd41f2e590e2298fcee57dd93e9b";
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const worker = ["🔌️plugin-modules", "🧵️shard", "🟨️shard-worker.js"].map(encodeURIComponent).join("/");
async function pin(path, expected) {
  const response = await fetch(new URL(path, base), { signal: AbortSignal.timeout(10000) });
  assert.equal(response.status, 200);
  assert.equal(sha(Buffer.from(await response.arrayBuffer())), expected);
}
await pin("", indexSha);
await pin(worker, workerSha);
const manifest = JSON.parse(readFileSync(new URL("🧾️packed.json", root)));
assert.equal(manifest.files.length, 1);
const core = manifest.files[0];
assert.equal(core.sha256, expectedCore);
assert.equal(core.bytes, 114947080);
assert.equal(core.parts.length, 4);
async function* parts() {
  for (const part of core.parts) {
    const url = part.path.split("/").map(encodeURIComponent).join("/");
    const response = await fetch(new URL(url, base), { signal: AbortSignal.timeout(30000) });
    assert.equal(response.status, 200);
    const hash = createHash("sha256"); let size = 0;
    for await (const chunk of response.body) { hash.update(chunk); size += chunk.length; yield chunk; }
    assert.equal(size, part.bytes);
    assert.equal(hash.digest("hex"), part.sha256);
  }
}
const hash = createHash("sha256"); let bytes = 0;
for await (const chunk of Readable.from(parts()).pipe(createGunzip())) { hash.update(chunk); bytes += chunk.length; }
assert.equal(bytes, core.bytes);
assert.equal(hash.digest("hex"), expectedCore);
console.log("Historical core, index and worker verified", bytes, expectedCore);
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
process.argv.push("--url", base, "--out", out);
const { steps } = await import("./🧪️remodel-live-journey/📜️journey.mjs");
const { chromium } = createRequire(process.cwd() + "/package.json")("@playwright/test");
const browser = await chromium.launch({ args: ["--enable-unsafe-swiftshader"] });
const state = { browser, session: null, results: {} };
const step = steps.find(row => row.id === "shell-reopen-finished-german");
assert.ok(step);
const report = { diagnostic: true, base, indexSha, workerSha, coreSha: expectedCore, bytes, step: step.id, status: "running" };
try {
  report.details = await step.run(state);
  await state.session?.healthy();
  report.status = "passed";
} catch (error) {
  report.status = "failed";
  report.reason = String(error.stack ?? error);
  report.text = await state.session?.text().catch(() => "");
  await state.session?.page.screenshot({ path: `${out}/failure.png` }).catch(() => {});
  process.exitCode = 1;
} finally {
  report.console = state.session?.console;
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2));
  await browser.close();
}
console.log(JSON.stringify({ status: report.status, reason: report.reason, details: report.details }));
