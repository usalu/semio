import { strict as assert } from "node:assert";
import { createServer } from "node:http";
import { chromium } from "./journey-kit";

const payloads: Record<string, [string, string]> = {
  "/": ["text/html", "<!doctype html><title>worker response probe</title>"],
  "/frame-worker.js": ["text/javascript", "import('./artifact-module.js').then(async m => { const r = await fetch('/artifact.wasm'); postMessage([m.value, await r.text()]); });"],
  "/artifact-module.js": ["text/javascript", "export const value = 'worker module bytes';"],
  "/artifact.wasm": ["application/wasm", "worker binary bytes"],
};
const server = createServer((request, response) => {
  const entry = payloads[request.url ?? ""];
  response.writeHead(entry ? 200 : 404, { "content-type": entry?.[0] ?? "text/plain", "cache-control": "no-store" });
  response.end(entry?.[1] ?? "missing");
});
await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
const address = server.address();
assert.ok(address && typeof address !== "string");
const origin = `http://127.0.0.1:${address.port}`;
let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
try {
  browser = await chromium.launch({ headless: true });
  const context = await browser.newContext({ serviceWorkers: "block" });
  const page = await context.newPage();
  const observed: Record<string, { url: string; body?: string; error?: string }[]> = { page: [], context: [] };
  const pending: Promise<void>[] = [];
  for (const [label, target] of [["page", page], ["context", context]] as const) target.on("response", response => {
    if (!response.url().startsWith(origin)) return;
    pending.push((async () => {
      const row: { url: string; body?: string; error?: string } = { url: new URL(response.url()).pathname };
      try { row.body = (await response.body()).toString(); } catch (error) { row.error = String(error); }
      observed[label]!.push(row);
    })());
  });
  await page.goto(origin);
  const result = await page.evaluate(() => new Promise((resolve, reject) => {
    const worker = new Worker('/frame-worker.js', { type: 'module' });
    (window as any).probeWorker = worker;
    worker.onmessage = event => resolve(event.data);
    worker.onerror = event => reject(new Error(event.message));
  }));
  assert.deepEqual(result, ["worker module bytes", "worker binary bytes"]);
  await Promise.all(pending);
  for (const name of ["/artifact-module.js", "/artifact.wasm"]) {
    for (const label of ["page", "context"]) {
      const rows = observed[label]!.filter(row => row.url === name);
      assert.equal(rows.length, 1, `${label}: expected exactly one response for ${name}`);
      assert.ok(rows.every(row => row.body === payloads[name]![1]), `${label}: unexpected bytes for ${name}: ${JSON.stringify(rows)}`);
    }
  }
  console.log(JSON.stringify({ result, observed }));
  await page.evaluate(() => (window as any).probeWorker.terminate());
  await context.close();
} finally {
  await browser?.close();
  await new Promise<void>((resolve, reject) => server.close(error => error ? reject(error) : resolve()));
}
