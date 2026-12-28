import { chromium } from "playwright";

const url = process.argv[2];
if (!url) throw new Error("Usage: cad-startup-resources.mjs <candidate-url>");
const browser = await chromium.launch({ channel: process.env.CAD_BROWSER_CHANNEL ?? (process.platform === "darwin" ? "chrome" : undefined), headless: true, args: ["--enable-gpu", "--ignore-gpu-blocklist"] });
const page = await browser.newPage({ viewport: { width: 1400, height: 900 } });
await page.addInitScript(() => {
  performance.setResourceTimingBufferSize(5000);
  const measurements = { sceneAt: null, longTasks: [] };
  window.cadStartupMeasurements = measurements;
  const observer = new PerformanceObserver(list => {
    for (const entry of list.getEntries()) measurements.longTasks.push([entry.startTime, entry.duration]);
  });
  if (PerformanceObserver.supportedEntryTypes.includes("longtask")) observer.observe({type: "longtask", buffered: true});
  const sceneObserver = new MutationObserver(() => {
    const node = document.querySelector("#cad-play-shape [data-instances-json]");
    if (!node || !JSON.parse(node.getAttribute("data-instances-json") ?? "[]").length) return;
    measurements.sceneAt = performance.now();
    sceneObserver.disconnect();
  });
  sceneObserver.observe(document, {subtree: true, childList: true, attributes: true, attributeFilter: ["data-instances-json"]});
});

async function startup() {
  await page.waitForFunction(() => window.cadStartupMeasurements.sceneAt !== null, undefined, {timeout: 120000});
  return page.evaluate(async () => {
    const {release, files} = await fetch("/semio-site.json").then(response => response.json());
    const {sceneAt, longTasks} = window.cadStartupMeasurements;
    const throughScene = performance.getEntriesByType("resource").filter(entry => entry.responseEnd <= sceneAt);
    const expectedParts = [...new Set(files.filter(file => file.load !== "on-demand").flatMap(file => file.parts.map(part => new URL(part.path, location.href).pathname)))].sort();
    const loadedParts = throughScene.map(entry => new URL(entry.name)).filter(url => url.origin === location.origin && url.pathname.includes("/semio-parts/")).map(url => url.pathname).sort();
    const groups = new Map();
    for (const entry of throughScene) {
      const path = decodeURIComponent(new URL(entry.name).pathname);
      const key = path.includes("/🔌️plugin-modules/") ? "plugin" : path.includes("/🧩️extension-modules/") ? "extension" : path.includes("/semio-parts/") ? "wasm-parts" : /\.wasm(?:$|\/)/u.test(path) ? "engine" : path.includes("/assets/") ? "assets" : "other";
      const row = groups.get(key) ?? {requests: 0, transferred: 0, encoded: 0};
      row.requests += 1;
      row.transferred += entry.transferSize;
      row.encoded += entry.encodedBodySize;
      groups.set(key, row);
    }
    return {
      release,
      sceneMs: Math.round(sceneAt),
      longTasksMs: Math.round(longTasks.filter(([start]) => start <= sceneAt).reduce((sum, [,duration]) => sum + duration, 0)),
      worstTaskMs: Math.round(Math.max(0, ...longTasks.filter(([start]) => start <= sceneAt).map(([,duration]) => duration))),
      groups: Object.fromEntries(groups),
      expectedParts,
      loadedParts,
      largest: throughScene.sort((a,b) => b.encodedBodySize-a.encodedBodySize).slice(0,5).map(entry => ({
        path: decodeURIComponent(new URL(entry.name).pathname),
        bytes: entry.encodedBodySize,
        transferred: entry.transferSize,
        durationMs: entry.duration < 0 ? null : Math.round(entry.duration),
      })),
    };
  });
}

try {
  await page.goto(url, {waitUntil: "domcontentloaded", timeout: 120000});
  const cold = await startup();
  await page.reload({waitUntil: "domcontentloaded", timeout: 120000});
  const warm = await startup();
  if (!cold.release || cold.release !== warm.release) throw Error("The same release must load through both navigations");
  if (process.env.CAD_EXPECTED_RELEASE && cold.release !== process.env.CAD_EXPECTED_RELEASE) throw Error("The site serves a different release: " + cold.release);
  if (!cold.groups.plugin?.requests || !warm.groups.plugin?.requests) throw Error("Missing CAD plugin network timings");
  if (!cold.expectedParts.length || JSON.stringify(cold.loadedParts) !== JSON.stringify(cold.expectedParts)) {
    throw Error("Cold startup must fetch each startup Wasm part exactly once: " + JSON.stringify({ expected: cold.expectedParts, loaded: cold.loadedParts }));
  }
  if (warm.loadedParts.length) throw Error("Warm startup fetched cached Wasm parts: " + warm.loadedParts.join(", "));
  console.log(JSON.stringify({cold, warm}, null, 2));
} finally {
  await browser.close();
}
