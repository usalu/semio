import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { join } from "node:path";

const started = Date.now();
const name = "semio_hub_stdio_pdf_1_7_editors_component.core.wasm";
const bytes = Buffer.from(Array.from({ length: 131072 }, (_, index) => (index * 37 + 11) % 256));
const hash = createHash("sha256").update(bytes).digest("hex");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "worker-proof-"));
const moduleDirectory = join(work, "instance", "modules", "📘️stdio-pdf");
await mkdir(moduleDirectory, { recursive: true });
await writeFile(join(moduleDirectory, name), bytes);
const server = createServer((request, response) => {
  response.setHeader("Cache-Control", "no-store");
  if (request.url === "/") { response.setHeader("Content-Type", "text/html"); response.end("<html></html>"); return; }
  if (request.url?.startsWith("/worker.js")) { response.setHeader("Content-Type", "text/javascript"); response.end(`fetch("/${name}${request.url.includes("bad") ? "?bad" : ""}").then(r => r.arrayBuffer()).then(b => postMessage(b.byteLength));`); return; }
  if (request.url?.startsWith(`/${name}`)) { const payload = request.url.includes("bad") ? Buffer.alloc(bytes.length, 7) : bytes; response.writeHead(200, { "Content-Type": "application/wasm" }); response.write(payload.subarray(0, 32768)); setTimeout(() => { response.write(payload.subarray(32768, 65536)); setTimeout(() => response.end(payload.subarray(65536)), 100); }, 100); return; }
  response.writeHead(404).end();
});
await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
const address = server.address();
assert.ok(address && typeof address !== "string");
const origin = `http://127.0.0.1:${address.port}`;
process.env.PDF_PANE_URL = origin;
process.env.PDF_OFFICIAL_INSTANCE = join(work, "instance");
const proof = join(work, "proof.json");
process.env.PDF_OFFICIAL_COMPONENT_PROOF = proof;
const { chromium, observeOfficialEditor, verdicts } = await import("./journey-kit.ts");
const browser = await chromium.launch();
try {
  for (const [label, expected, requested] of [["correct", hash, origin], ["wrong bytes", hash, origin], ["wrong hash", "0".repeat(64), origin], ["wrong origin", hash, "http://localhost:" + address.port]] as const) {
    await writeFile(proof, JSON.stringify({ files: { [name]: expected } }));
    const context = await browser.newContext();
    const page = await context.newPage();
    let rejected = false;
    try {
      const verify = await observeOfficialEditor(context, page, "en-US");
      await page.goto(requested);
      const length = await page.evaluate(async ({workerOrigin, bad}) => await new Promise((resolve, reject) => { const worker = new Worker(`${workerOrigin}/worker.js${bad ? "?bad" : ""}`); worker.onmessage = event => { worker.terminate(); resolve(event.data); }; worker.onerror = reject; }), {workerOrigin: requested, bad: label === "wrong bytes"});
      assert.equal(length, bytes.length);
      await verify?.();
      const verdict = verdicts.pop();
      assert.ok(verdict);
      assert.equal(verdict.pass, label === "correct", `${label}: ${JSON.stringify(verdict.evidence)}`);
      if (label === "correct") { const stats = verdict.evidence.streamStats as { bufferedBytes: number; streamedBytes: number }; assert.ok(stats.bufferedBytes > 0, JSON.stringify(stats)); assert.ok(stats.streamedBytes > 0, JSON.stringify(stats)); assert.equal(stats.bufferedBytes + stats.streamedBytes, bytes.length); }
      console.log(`${label}: ${verdict.pass ? "accepted" : "refused"} ${JSON.stringify({ served: verdict.evidence.served, streamStats: verdict.evidence.streamStats })}`);
    } catch (error) {
      if (label !== "wrong hash") throw error;
      assert.match(String(error), /official PDF instance must have the verified staged module/u);
      rejected = true;
      console.log(`wrong hash: rejected staged fingerprint ${String(error).slice(0, 120)}`);
    } finally { await context.close(); }
    if (label === "wrong hash") assert.ok(rejected);
  }
} finally {
  await browser.close();
  await new Promise<void>(resolve => server.close(() => resolve()));
  await rm(work, { recursive: true, force: true });
}
console.log(`elapsed ${Date.now() - started} ms`);
