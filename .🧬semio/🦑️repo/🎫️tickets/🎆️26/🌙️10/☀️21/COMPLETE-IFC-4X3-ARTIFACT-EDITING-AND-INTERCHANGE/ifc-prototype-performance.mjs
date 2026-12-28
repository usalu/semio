/** ⏱️ Measures import and actual canvas callbacks on a checked-in IFC asset. */
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { performance } from "node:perf_hooks";
import { chromium } from "playwright";

const [site, fixture] = process.argv.slice(2);
assert.ok(site && fixture);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(resolve(site));
let browser;
const results = [];

try {
  browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } });
  page.setDefaultTimeout(20000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  for (let attempt = 0; attempt < 4; attempt++) {
    const start = performance.now();
    await page.locator("#file").setInputFiles(fixture);
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Ready") && !document.querySelector("#export").disabled);
    const importMs = performance.now() - start;
    const orbitMs = await page.evaluate(async () => {
      const request = window.requestAnimationFrame;
      await new Promise(resolve => request(() => request(resolve)));
      const samples = [];
      try {
        for (let index = 0; index < 12; index++) {
          const elapsed = new Promise((resolve, reject) => {
            window.requestAnimationFrame = callback => request(timestamp => {
              const start = performance.now();
              try { callback(timestamp); resolve(performance.now() - start); }
              catch (error) { reject(error); }
            });
          });
          document.querySelector("#right").click();
          samples.push(await elapsed);
        }
      } finally {
        window.requestAnimationFrame = request;
      }
      return samples;
    });
    if (attempt) results.push({ importMs, orbitMs });
  }
  const summarize = (values) => {
    const sorted = values.toSorted((a, b) => a - b);
    return { median: Number(sorted[Math.floor(sorted.length / 2)].toFixed(2)), maximum: Number(sorted.at(-1).toFixed(2)) };
  };
  console.log(JSON.stringify({ importMs: summarize(results.map(result => result.importMs)), orbitCallbackMs: summarize(results.flatMap(result => result.orbitMs)), retainedRuns: results.length }));
} finally {
  await browser?.close();
  await closeStaticSite(server);
}
