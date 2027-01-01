import { resolve, sep } from "node:path";
import { chromium } from "playwright";

const directory = process.argv[2];
if (!directory) throw Error("Site root required");
const root = resolve(directory);
const mobile = process.argv[3] === "mobile";
const responses = [];
const startedAt = performance.now();
let phase = "cold";
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const requestedDuring = phase;
    const url = new URL(request.url);
    const path = decodeURIComponent(url.pathname);
    const file = resolve(root, "." + path, ...(path.endsWith("/") ? ["index.html"] : []));
    if (!file.startsWith(root + sep)) return new Response("Forbidden", { status: 403 });
    const body = Bun.file(file);
    if (!(await body.exists())) return new Response("Not found", { status: 404 });
    const headers = { "content-type": body.type || "application/octet-stream", "content-length": String(body.size) };
    const row = {
      phase: requestedDuring,
      path,
      status: 200,
      range: request.headers.get("range"),
      cacheControl: headers["cache-control"] ?? null,
      bytes: body.size,
      sentBytes: 0,
      completed: false,
      requestMs: Math.round(performance.now() - startedAt),
    };
    responses.push(row);
    const stream = body.stream().pipeThrough(new TransformStream({
      transform(chunk, controller) {
        row.sentBytes += chunk.byteLength;
        controller.enqueue(chunk);
      },
      flush() {
        row.completed = true;
      },
    }));
    return new Response(stream, { headers });
  },
});

async function ready(page) {
  if (mobile) {
    await page.getByRole("button", { name: "Regelknoten hinzufügen", exact: true }).first().waitFor({ state: "visible", timeout: 120000 });
    await page.getByRole("tab", { name: "Nachher", exact: true }).click();
    await page.getByText("Nach 1 Schritt beendet.", { exact: true }).waitFor({ state: "visible", timeout: 120000 });
    return;
  }
  await page.getByText("Finished after 1 step.", { exact: true }).waitFor({ state: "visible", timeout: 120000 });
  const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
  await apply.waitFor({ state: "visible", timeout: 120000 });
  if (!(await apply.isEnabled())) throw Error("Apply disabled");
}

async function observe(page, started) {
  const readyMs = Math.round(performance.now() - started);
  return page.evaluate(async (elapsed) => {
    const entries = performance.getEntriesByType("resource");
    const resourceTiming = entries.reduce((sum, entry) => sum + entry.transferSize, 0)
      + (performance.getEntriesByType("navigation")[0]?.transferSize ?? 0);
    const pageCoreEntries = entries.filter(entry => entry.name.includes("semio_hub_trinity_component.core.wasm.gz")).length;
    let cacheStorage;
    try {
      if (typeof caches !== "undefined") {
        cacheStorage = await Promise.all((await caches.keys()).map(async name => {
          const cache = await caches.open(name);
          return { name, paths: (await cache.keys()).map(request => new URL(request.url).pathname).sort() };
        }));
      }
    } catch (error) {
      cacheStorage = { error: String(error) };
    }
    return { readyMs: elapsed, resourceTiming, pageCoreEntries, cacheStorage: cacheStorage ?? null };
  }, readyMs);
}

function serverTransfer(rows) {
  return {
    serverSentBytes: rows.reduce((sum, row) => sum + row.sentBytes, 0),
    requests: rows.sort((a, b) => b.bytes - a.bytes || a.path.localeCompare(b.path)),
  };
}

let browser;
try {
  browser = await chromium.launch({ channel: process.env.PLAYWRIGHT_BROWSER_CHANNEL || "chrome" });
  const context = await browser.newContext(mobile
    ? { locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true }
    : { locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const coldStarted = performance.now();
    await page.goto(server.url.href, { waitUntil: "domcontentloaded", timeout: 120000 });
    await ready(page);
    const cold = await observe(page, coldStarted);

    phase = "warm";
    const warmStarted = performance.now();
    await page.reload({ waitUntil: "domcontentloaded", timeout: 120000 });
    await ready(page);
    const warm = await observe(page, warmStarted);

    console.log(JSON.stringify({
      profile: mobile ? "mobile" : "desktop",
      browser: browser.version(),
      siteRoot: root,
      cold: { ...cold, ...serverTransfer(responses.filter(row => row.phase === "cold")) },
      warm: { ...warm, ...serverTransfer(responses.filter(row => row.phase === "warm")) },
    }));
  } finally {
    await context.close();
  }
} finally {
  try {
    await browser?.close();
  } finally {
    server.stop(true);
  }
}
