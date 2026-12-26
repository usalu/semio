/** ⏱️ Measures critical browser boot resources and time to the editor canvas. */
import { existsSync, readdirSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { repoPlaywrightBrowsersPath } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
const browsers = [repoPlaywrightBrowsersPath(root), join(homedir(), ".l/3f08/xlsx-work/browsers")];
process.env.PLAYWRIGHT_BROWSERS_PATH ??= browsers.find(folder => existsSync(folder) && readdirSync(folder).some(entry => entry.startsWith("chromium")));
const require = createRequire(join(root, "package.json"));
const { chromium } = require("playwright") as typeof import("playwright");
const url = new URL(process.argv[2] ?? "http://127.0.0.1:6093/");
const lang = process.argv[3] ?? "en";
if (lang !== "en" && lang !== "de") throw new Error("Choose en or de");
url.searchParams.set("lang", lang);
const output = join(import.meta.dir, "🗑️generated", `boot-${lang}-${url.port || "default"}.json`);
const browser = await chromium.launch({ args: ["--js-flags=--experimental-wasm-jspi", "--use-angle=swiftshader", "--in-process-gpu"] });
try {
  const page = await browser.newPage({ locale: lang, viewport: { width: 1280, height: 800 } });
  await page.addInitScript(() => performance.setResourceTimingBufferSize(512));
  const errors: string[] = [];
  const responses: Promise<{ path: string; resourceType: string; startMs: number; endMs: number; bodyBytes: number | null }>[] = [];
  const started = Date.now();
  page.context().on("requestfinished", request => {
    const resource = new URL(request.url());
    if (resource.origin !== url.origin) return;
    const timing = request.timing();
    const startMs = Math.round(timing.startTime - started);
    responses.push(request.sizes().then(sizes => sizes.responseBodySize, () => null).then(bodyBytes => ({
      path: decodeURIComponent(resource.pathname), resourceType: request.resourceType(), startMs,
      endMs: Math.round(startMs + timing.responseEnd), bodyBytes,
    })));
  });
  page.on("pageerror", error => errors.push(error.message));
  page.on("response", response => { if (response.status() >= 400) errors.push(response.status() + " " + response.url()); });
  page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
  await page.goto(url.href, { waitUntil: "domcontentloaded" });
  await page.locator('[data-surface-id="window:lowpoly-main"] canvas').first().waitFor({ timeout: 45_000 });
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => { requestAnimationFrame(resolve); })));
  const profile = await page.evaluate(() => ({
    canvasMountedFrameMs: Math.round(performance.now()),
    resources: (performance.getEntriesByType("resource") as PerformanceResourceTiming[])
      .map(entry => ({
        path: decodeURIComponent(new URL(entry.name).pathname),
        startMs: Math.round(entry.startTime),
        endMs: Math.round(entry.responseEnd),
        transferBytes: entry.transferSize,
      }))
      .sort((a, b) => a.startMs - b.startMs),
  }));
  await mkdir(dirname(output), { recursive: true });
  await writeFile(output, JSON.stringify({ ...profile, responses: await Promise.all(responses), errors }, null, 2) + "\n");
  console.log(profile.canvasMountedFrameMs + " ms; " + profile.resources.length + " resources; " + errors.length + " errors");
  if (errors.length) process.exitCode = 1;
} finally {
  await browser.close();
}
