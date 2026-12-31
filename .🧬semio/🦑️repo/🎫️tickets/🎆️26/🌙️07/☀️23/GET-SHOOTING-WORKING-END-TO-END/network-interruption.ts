import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: network-interruption.ts <url>");
const origin = new URL(url).origin;
const browser = await launchBrowserV1({ headless: true, ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}), args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: "en-US", serviceWorkers: "block" });
const page = await context.newPage();
const errors: string[] = [], external: string[] = [];
page.on("pageerror", error => errors.push(error.message));
await context.route("**/*", route => {
  const target = new URL(route.request().url());
  if (["http:", "https:"].includes(target.protocol) && target.origin !== origin) {
    external.push(target.href);
    return route.abort();
  }
  return route.continue();
});
const cdp = await context.newCDPSession(page);
await cdp.send("Network.enable");
await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
await cdp.send("Network.emulateNetworkConditions", { offline: false, latency: 50, downloadThroughput: 2_500_000, uploadThroughput: 2_500_000 });
const requests = new Map<string, { url: string; received: number }>();
const failures: { url: string; received: number; error: string }[] = [];
cdp.on("Network.requestWillBeSent", e => requests.set(e.requestId, { url: e.request.url, received: 0 }));
cdp.on("Network.dataReceived", e => { const request = requests.get(e.requestId); if (request) request.received += e.dataLength; });
cdp.on("Network.loadingFailed", e => { const request = requests.get(e.requestId); if (request) failures.push({ ...request, error: e.errorText }); });
const started = performance.now();
const elapsed = () => Math.round(performance.now() - started);
const observations: Record<string, unknown> = {};
try {
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  assert(response?.ok(), `Page HTTP ${response?.status()}`);
  await page.waitForFunction(() => {
    const text = document.body?.innerText || "";
    const match = text.match(/([\d.]+) MB of ([\d.]+) MB downloaded/);
    return text.includes("Preparing the program") && !!match && Number(match[1]) > 0 && Number(match[1]) < Number(match[2]);
  }, null, { timeout: 60000 });
  observations.partial = { ms: elapsed(), text: await page.locator("body").innerText() };
  const cut = await page.evaluate(async () => (await fetch("/__interrupt")).json()) as { path: string; sent: number; size: number }[];
  observations.cut = { ms: elapsed(), requests: cut };
  assert(cut.some(item => /semio_hub_shooting_component\.core\.wasm\.gz\.00[012]/.test(item.path) && item.sent > 0 && item.sent < item.size), "No active partially sent packed core part was cut");
  await page.waitForTimeout(2200);
  observations.events = await page.evaluate(async () => (await fetch("/__events")).json());
  const retry = page.getByRole("button", { name: "Try again", exact: true });
  const preview = page.locator(".semio-icon-render-host img").first();
  await Promise.race([retry.waitFor({ state: "visible", timeout: 120000 }), preview.waitFor({ state: "visible", timeout: 120000 })]);
  const offeredRetry = await retry.isVisible().catch(() => false);
  observations.afterOutage = { ms: elapsed(), text: await page.locator("body").innerText(), offeredRetry };
  if (offeredRetry) {
    await retry.click({ timeout: 5000 });
    observations.recovery = "in-app Try again";
  } else observations.recovery = "automatic";
  const retryMs = elapsed();
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ state: "visible", timeout: 120000 });
  await page.locator("canvas").first().waitFor({ state: "visible", timeout: 120000 });
  await preview.waitFor({ state: "visible", timeout: 120000 });
  const dimensions = await preview.evaluate(async element => {
    const image = element as HTMLImageElement;
    await image.decode();
    return { width: image.naturalWidth, height: image.naturalHeight };
  });
  observations.ready = { ms: elapsed(), sinceRetryMs: elapsed() - retryMs, dimensions };
  assert(dimensions.width > 0 && dimensions.height > 0);
  assert.deepEqual(external, []);
  assert.deepEqual(errors, []);

} finally {
  console.log(JSON.stringify({ observations, errors, external }, null, 2));
  await browser.close();
}
