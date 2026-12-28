import { resolve, sep } from "node:path";
import { chromium } from "playwright";
const root = resolve(process.argv[2] ?? "");
const mobile = process.argv[3] === "mobile";
if (!process.argv[2]) throw Error("Site root required");
const responses = [];
const startedAt = performance.now();
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, async fetch(request) {
  const url = new URL(request.url), name = decodeURIComponent(url.pathname), file = resolve(root, "." + name, ...(name.endsWith("/") ? ["index.html"] : []));
  if (!file.startsWith(root + sep)) return new Response("Forbidden", { status: 403 });
  const body = Bun.file(file);
  if (!(await body.exists())) return new Response("Not found", { status: 404 });
  const row = { path: name, bytes: body.size, sentBytes: 0, completed: false, requestMs: Math.round(performance.now()-startedAt) };
  responses.push(row);
  const stream = body.stream().pipeThrough(new TransformStream({ transform(chunk, controller) { row.sentBytes += chunk.byteLength; controller.enqueue(chunk); }, flush() { row.completed = true; } }));
  return new Response(stream, { headers: { "content-type": body.type || "application/octet-stream", "content-length": String(body.size) } });
}});
const browser = await chromium.launch({ channel: process.env.PLAYWRIGHT_BROWSER_CHANNEL || "chrome" }).catch((error) => {
  server.stop(true);
  throw error;
});
try {
  const context = await browser.newContext(mobile ? { locale: "de-DE", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true } : { locale: "en-US", viewport: { width: 1440, height: 900 } });
  try {
    const page = await context.newPage();
    const started = performance.now();
    await page.goto(server.url.href, { waitUntil: "domcontentloaded", timeout: 120000 });
    if (mobile) {
      await page.getByRole("button", { name: "Regelknoten hinzufügen", exact: true }).first().waitFor({ state: "visible", timeout: 120000 });
      await page.getByRole("tab", { name: "Nachher", exact: true }).click();
      await page.getByText("Nach 1 Schritt beendet.", { exact: true }).waitFor({ state: "visible", timeout: 120000 });
    } else {
      await page.getByText("Finished after 1 step.", { exact: true }).waitFor({ state: "visible", timeout: 120000 });
      const apply = page.getByRole("button", { name: "Apply to graph", exact: true });
      await apply.waitFor({ state: "visible", timeout: 120000 });
      if (!(await apply.isEnabled())) throw Error("Apply disabled");
    }
    const timing = await page.evaluate(() => { const entries = performance.getEntriesByType("resource"); return { total: entries.reduce((sum, entry) => sum + entry.transferSize, 0) + (performance.getEntriesByType("navigation")[0]?.transferSize ?? 0), coreEntries: entries.filter(entry => entry.name.includes("semio_hub_trinity_component.core.wasm.gz")).length }; });
    console.log(JSON.stringify({ profile: mobile ? "mobile" : "desktop", browser: browser.version(), readyMs: Math.round(performance.now()-started), resourceTiming: timing.total, pageCoreEntries: timing.coreEntries, serverSentBytes: responses.reduce((sum, row) => sum + row.sentBytes, 0), requests: responses.sort((a,b)=>b.bytes-a.bytes) }));
  } finally { await context.close(); }
} finally {
  try { await browser.close(); } finally { server.stop(true); }
}
