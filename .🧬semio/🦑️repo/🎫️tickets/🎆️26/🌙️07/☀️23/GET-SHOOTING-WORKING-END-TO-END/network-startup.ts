import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
import { strict as assert } from "node:assert";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: network-startup.ts <url>");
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
const start = performance.now();
const elapsed = () => Math.round(performance.now() - start);
const samples: { ms: number; text: string; visible: number; progress: string[] }[] = [];
try {
  const navigation = page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  for (let i = 0; i < 10; i++) {
    await page.waitForTimeout(1000);
    const sample = await page.evaluate(() => ({
      text: document.body?.innerText?.slice(0, 800) || "",
      visible: [...document.querySelectorAll("body *")].filter(element => {
        const rect = element.getBoundingClientRect(), style = getComputedStyle(element);
        return rect.width > 0 && rect.height > 0 && style.visibility !== "hidden" && style.display !== "none";
      }).length,
      progress: [...document.querySelectorAll('[role="progressbar"], progress, [role="status"], [aria-busy="true"]')].map(element => `${element.tagName} ${element.textContent?.trim() || ""} ${element.getAttribute("aria-valuenow") || ""}`),
    })).catch(() => ({ text: "<navigation>", visible: 0, progress: [] }));
    samples.push({ ms: elapsed(), ...sample });
    if (await page.getByRole("menuitem", { name: "File", exact: true }).isVisible().catch(() => false)) break;
  }
  const response = await navigation;
  assert(response?.ok(), `Page HTTP ${response?.status()}`);
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.locator("canvas").first().waitFor({ state: "visible", timeout: 120000 });
  const controlsMs = elapsed();
  const preview = page.locator(".semio-icon-render-host img").first();
  await preview.waitFor({ state: "visible", timeout: 120000 });
  const dimensions = await preview.evaluate(async element => {
    const image = element as HTMLImageElement;
    await image.decode();
    return { width: image.naturalWidth, height: image.naturalHeight };
  });
  const previewMs = elapsed();
  assert(dimensions.width > 0 && dimensions.height > 0);
  const network = await page.evaluate(() => {
    const entries = [performance.getEntriesByType("navigation")[0], ...performance.getEntriesByType("resource")] as PerformanceResourceTiming[];
    return { responses: entries.length, encodedBytes: entries.reduce((sum, entry) => sum + entry.encodedBodySize, 0), transferBytes: entries.reduce((sum, entry) => sum + entry.transferSize, 0) };
  });
  assert(samples.some(sample => sample.text.includes("Loading") && sample.progress.length > 0), "No visible loading status was sampled");
  assert.deepEqual(errors, []);
  assert.deepEqual(external, []);
  const programDownloadSamples = samples.filter(sample => {
    const bytes = /([\d.]+) MB of ([\d.]+) MB downloaded/.exec(sample.text);
    return /Preparing the program/.test(sample.text) && bytes !== null && Number(bytes[1]) > 0 && Number(bytes[1]) < Number(bytes[2]);
  });
  const staleStageCompletionMs = programDownloadSamples.filter(sample => /100\s*%/.test(sample.text)).map(sample => sample.ms);
  console.log(JSON.stringify({ controlsMs, previewMs, dimensions, samples, programDownloadSamples: programDownloadSamples.map(sample => sample.ms), staleStageCompletionMs, network, errors, external }, null, 2));
  if (process.env.NETWORK_REQUIRE_NO_STALE_COMPLETION === "1") {
    assert(programDownloadSamples.length > 0, "No positive, incomplete program download progress was sampled");
    assert.deepEqual(staleStageCompletionMs, [], "The completed bootstrap indicator remained visible during program download");
  }
} finally {
  await browser.close();
}
