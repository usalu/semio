import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import { packStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

const generated = join(import.meta.dirname, "..", "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "pause-site-"));
let browser, server;
try {
  const source = join(folder, "source");
  const stage = join(folder, "site");
  await mkdir(join(source, "extra"), { recursive: true });
  const input = Buffer.from("0061736d0100000000050161010203", "hex");
  await Promise.all([
    writeFile(join(source, "index.html"), '<!doctype html><html><body><script type="module" src="/entry.js"></script></body></html>'),
    writeFile(join(source, "entry.js"), 'document.body.dataset.entryStarted = "true"; const wasm = await fetch("/app.wasm").then(r => r.arrayBuffer()); document.body.dataset.loadedBytes = WebAssembly.validate(wasm) ? String(wasm.byteLength) : "invalid";'),
    writeFile(join(source, "app.wasm"), input),
    writeFile(join(source, "extra/optional.wasm"), Buffer.from("0061736d0100000000050161010204", "hex")),
  ]);
  const manifest = await packStaticSite({ source, out: stage, partBytes: 128, splitAboveBytes: 8, onDemandRoots: ["extra"] });
  assert.equal(manifest.files.length, 2);
  const required = manifest.files.find(file => file.path === "/app.wasm");
  const optional = manifest.files.find(file => file.path === "/extra/optional.wasm");
  assert.equal(required?.load, "startup");
  assert.equal(optional?.load, "on-demand");
  assert.equal(required.parts.length, 1);
  assert.equal(optional.parts.length, 1);
  const origin = await serveStaticSite(stage);
  server = origin.server;
  browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true });
  const page = await browser.newPage({ locale: "en-US" });
  page.setDefaultTimeout(10_000);
  const entry = new URL(manifest.entries[0], origin.origin).href;
  const entryDownloaded = page.waitForResponse(response => response.url() === entry && response.ok());
  let entryRequests = 0, optionalRequests = 0;
  const optionalUrl = new URL(optional.parts[0].path, origin.origin).href;
  page.on("request", request => {
    if (request.url() === entry) entryRequests++;
    if (request.url() === optionalUrl) optionalRequests++;
  });
  await page.addInitScript(part => {
    const fetch = window.fetch.bind(window);
    const state = window.partProbe = { requests: 0, delivered: false, cancellation: null };
    window.fetch = async (input, config) => {
      const url = new URL(input instanceof Request ? input.url : input, location.href);
      if (url.origin !== location.origin || url.pathname !== part || ++state.requests !== 1) return fetch(input, config);
      const response = await fetch(input, config);
      const payload = new Uint8Array(await response.arrayBuffer());
      const stream = new ReadableStream({
        start(controller) { controller.enqueue(payload.subarray(0, 1)); state.delivered = true; },
        cancel(reason) { state.cancellation = { name: reason?.name, message: reason?.message }; },
      });
      return new Response(stream, { status: response.status, headers: response.headers });
    };
  }, required.parts[0].path);
  await page.goto(origin.origin, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => window.partProbe.delivered);
  await entryDownloaded;
  assert.equal(await page.locator("body").getAttribute("data-entry-started"), null);
  await page.getByRole("button", { name: "Pause download", exact: true }).click();
  await page.getByRole("status").filter({ hasText: "Download paused" }).waitFor();
  assert.deepEqual(await page.evaluate(() => window.partProbe.cancellation), { name: "AbortError", message: "Download paused" });
  assert.equal(await page.locator("body").getAttribute("data-loaded-bytes"), null);
  await page.getByRole("button", { name: "Resume download", exact: true }).click();
  await page.locator(`body[data-loaded-bytes="${input.length}"]`).waitFor({ state: "attached" });
  await page.locator("#semio-loader").waitFor({ state: "detached" });
  assert.equal(await page.evaluate(() => window.partProbe.requests), 2);
  assert.equal(entryRequests, 1);
  assert.equal(optionalRequests, 0);
  const optionalStarts = await page.evaluate(async path => {
    const fetchProgram = async () => WebAssembly.validate(await fetch(path).then(response => response.arrayBuffer()));
    return [await fetchProgram(), await fetchProgram()];
  }, optional.path);
  assert.deepEqual(optionalStarts, [true, true]);
  assert.equal(optionalRequests, 1);
  console.log("Chrome preloaded the entry without running it. Trusted Pause cancelled the stalled part; Resume validated required Wasm. The optional program was fetched only upon demand and then reused.");
} finally {
  await browser?.close();
  if (server) await closeStaticSite(server);
  await rm(folder, { recursive: true, force: true });
}
