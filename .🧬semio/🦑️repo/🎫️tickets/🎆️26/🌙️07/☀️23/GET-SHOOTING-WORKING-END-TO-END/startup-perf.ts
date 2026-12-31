import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const [url] = process.argv.slice(2);
if (!url) throw new Error("Usage: startup-perf.ts <base-url>");
const browser = await launchBrowserV1({
  headless: true,
  ...(process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : {}),
  args: ["--enable-unsafe-swiftshader"],
});
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, locale: "en-US" });
  const start = performance.now();
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  if (!response?.ok()) throw new Error(`Page HTTP ${response?.status()}`);
  await page.getByRole("menuitem", { name: "File", exact: true }).waitFor({ timeout: 120000 });
  await page.locator("canvas").first().waitFor({ timeout: 120000 });
  const controlsMs = performance.now() - start;
  const preview = page.locator(".semio-icon-render-host img").first();
  await preview.waitFor({ timeout: 120000 });
  await preview.evaluate((element) => {
    if (!(element instanceof HTMLImageElement)) throw new Error("Preview must be an image");
    return element.decode();
  });
  const previewMs = performance.now() - start;
  const network = await page.evaluate(() => {
    const resources = performance.getEntriesByType("resource") as PerformanceResourceTiming[];
    const navigation = performance.getEntriesByType("navigation")[0] as PerformanceNavigationTiming;
    const entries = [navigation, ...resources].filter(entry => new URL(entry.name).origin === location.origin);
    return {
      responses: entries.length,
      transferBytes: entries.reduce((sum, entry) => sum + entry.transferSize, 0),
      encodedBodyBytes: entries.reduce((sum, entry) => sum + entry.encodedBodySize, 0),
      largest: entries.sort((a, b) => b.encodedBodySize - a.encodedBodySize).slice(0, 10).map(entry => ({
        path: new URL(entry.name).pathname,
        transferBytes: entry.transferSize,
        encodedBodyBytes: entry.encodedBodySize,
      })),
    };
  });
  console.log(JSON.stringify({ controlsMs: Math.round(controlsMs), previewMs: Math.round(previewMs), network }, null, 2));
} finally {
  await browser.close();
}
