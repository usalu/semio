import { chromium } from "playwright";
import { assertStartupRequestOrder, observeCadStartup, startupRequestPaths } from "./cad-startup-request-order.mjs";

const url = process.argv[2];
if (!url) throw new Error("Usage: cad-startup-resources.mjs <candidate-url>");
const browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true, args: ["--enable-gpu", "--ignore-gpu-blocklist"] });

try {
  const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
  const network = await observeCadStartup(page, url);

  async function startup(warm) {
    await page.waitForFunction(() => window.cadStartupMeasurements.scene !== null, undefined, { timeout: 120000 });
    const data = await page.evaluate(async () => {
      const response = await fetch("/semio-site.json");
      if (!response.ok) throw Error("Candidate release manifest unavailable");
      const manifest = await response.json();
      const { timeOrigin, renderer, scene, longTasks } = window.cadStartupMeasurements;
      const sceneAt = scene - timeOrigin;
      const throughScene = performance.getEntriesByType("resource").filter(entry => entry.responseEnd <= sceneAt);
      const groups = new Map();
      for (const entry of throughScene) {
        const path = decodeURIComponent(new URL(entry.name).pathname);
        const key = path.includes("/🔌️plugin-modules/") ? "plugin" : path.includes("/🧩️extension-modules/") ? "extension" : path.includes("/semio-parts/") ? "wasm-parts" : /\.wasm(?:$|\/)/u.test(path) ? "engine" : path.includes("/assets/") ? "assets" : "other";
        const row = groups.get(key) ?? { requests: 0, transferred: 0, encoded: 0 };
        row.requests += 1;
        row.transferred += entry.transferSize;
        row.encoded += entry.encodedBodySize;
        groups.set(key, row);
      }
      const tasks = longTasks.filter(([start]) => start <= sceneAt);
      return {
        manifest,
        boundaries: { timeOrigin, renderer, scene },
        sceneMs: Math.round(sceneAt),
        longTasksMs: Math.round(tasks.reduce((sum, [,duration]) => sum + duration, 0)),
        worstTaskMs: Math.round(Math.max(0, ...tasks.map(([,duration]) => duration))),
        groups: Object.fromEntries(groups),
        largest: throughScene.sort((a,b) => b.encodedBodySize-a.encodedBodySize).slice(0,5).map(entry => ({
          path: decodeURIComponent(new URL(entry.name).pathname),
          bytes: entry.encodedBodySize,
          transferred: entry.transferSize,
          durationMs: entry.duration < 0 ? null : Math.round(entry.duration),
        })),
      };
    });
    const { manifest, boundaries, ...metrics } = data;
    const requests = network.requests();
    if (!requests.some(row => row.at >= boundaries.timeOrigin && row.at <= boundaries.scene && decodeURIComponent(row.path).includes("/🔌️plugin-modules/"))) throw Error("Missing CAD plugin network timings");
    const startupTraffic = assertStartupRequestOrder(startupRequestPaths(manifest, page.url()), requests, boundaries, warm);
    return { release: manifest.release, ...metrics, ...startupTraffic };
  }

  await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  const cold = await startup(false);
  network.reset();
  await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
  const warm = await startup(true);
  if (!cold.release || cold.release !== warm.release) throw Error("The same release must load through both navigations");
  if (process.env.CAD_EXPECTED_RELEASE && cold.release !== process.env.CAD_EXPECTED_RELEASE) throw Error("The site serves a different release: " + cold.release);
  console.log(JSON.stringify({ cold, warm }, null, 2));
} finally {
  await browser.close();
}
