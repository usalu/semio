/** 🐢️ Measures first actionable Forms authoring under a repeatable, cold Chromium link profile. */
import { createRequire } from "node:module";
import { resolve } from "node:path";

const root = resolve(import.meta.dir, "../../../../../../..");
const origin = new URL(process.argv[2] ?? "http://127.0.0.1:59890").origin;
const acceptance = resolve(root, "🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance");
const labels = (await Bun.file(resolve(acceptance, "🧫️fixtures/📋️forms/🗺️journeys/🔣️.json")).json()).labels;
const require = createRequire(resolve(acceptance, "📋️forms-journeys/🟦️.ts"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = require("@playwright/test") as typeof import("@playwright/test");

const browser = await chromium.launch();
try {
  const page = await browser.newPage({ locale: "en-US", viewport: { width: 1440, height: 900 }, serviceWorkers: process.argv.includes("--block-services") ? "block" : "allow" });
  const devtools = await page.context().newCDPSession(page);
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.stack ?? error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  const latencyMs = 40, downloadMbps = 20, uploadMbps = 5;
  await devtools.send("Network.enable");
  await devtools.send("Network.setCacheDisabled", { cacheDisabled: true });
  await devtools.send("Network.emulateNetworkConditions", {
    offline: false, latency: latencyMs, downloadThroughput: downloadMbps * 125_000, uploadThroughput: uploadMbps * 125_000,
  });
  const requests = new Map<string, string>();
  const completed: { path: string; bytes: number }[] = [];
  devtools.on("Network.responseReceived", event => requests.set(event.requestId, event.response.url));
  devtools.on("Network.loadingFinished", event => {
    const url = requests.get(event.requestId);
    if (url?.startsWith(origin + "/")) completed.push({ path: new URL(url).pathname, bytes: event.encodedDataLength });
  });

  const start = performance.now();
  await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 45_000 });
  await page.locator('[data-surface-id="window:forms-blueprint"]').getByRole("button", { name: labels.addStep.en, exact: true })
    .first().click({ trial: true, timeout: 45_000 });
  const milliseconds = Math.round(performance.now() - start);
  const sections = completed.filter(request => request.path.includes("/semio-parts/")).sort((a, b) => b.bytes - a.bytes);
  console.log(JSON.stringify({
    latencyMs, downloadMbps, uploadMbps, milliseconds, completedRequests: completed.length,
    networkBytes: completed.reduce((sum, request) => sum + request.bytes, 0), corePartBytes: sections.slice(0, 2).map(request => request.bytes), errors,
  }));
  if (errors.length || sections.length < 2) throw Error("The cold Forms page did not start cleanly from its split core.");
} finally {
  await browser.close();
}
