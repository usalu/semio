import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: network-cancel.ts <url>");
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
  await page.getByRole("button", { name: "Cancel", exact: true }).click({ timeout: 5000 });
  observations.cancelClickedMs = elapsed();
  const retry = page.getByRole("button", { name: "Try again", exact: true });
  const offeredRetry = await retry.waitFor({ state: "visible", timeout: 10000 }).then(() => true, () => false);
  observations.afterCancel = { ms: elapsed(), text: await page.locator("body").innerText(), offeredRetry };
  if (offeredRetry) {
    await retry.click({ timeout: 5000 });
    observations.recovery = "in-app Try again";
  } else {
    observations.recovery = "browser reload fallback";
    await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
  }
  const retryMs = elapsed();
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ state: "visible", timeout: 120000 });
  await page.locator("canvas").first().waitFor({ state: "visible", timeout: 120000 });
  const preview = page.locator(".semio-icon-render-host img").first();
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
  if (process.env.NETWORK_REQUIRE_IN_APP_RETRY === "1") assert(offeredRetry, "Cancelling the program download did not offer the in-app retry");
} finally {
  console.log(JSON.stringify({ observations, errors, external }, null, 2));
  await browser.close();
}
