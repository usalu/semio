/** 🖼️ PNG export trace: runs Command > Transfer > Export Png and prints page and worker console output, network failures, downloads and WebGPU availability for a bounded time.
 * Usage: bun claude-layout-png-trace.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH, SEMIO_TRACE_SECONDS)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const seconds = Number(process.env.SEMIO_TRACE_SECONDS ?? 60);
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const browser = await chromium.launch({ logger: { isEnabled: () => true, log: (name, severity, message) => { if (/crash|exit|killed|signal|GPU|fatal/i.test(String(message))) console.log(`[pw ${name}] ${String(message).slice(0, 300)}`); } }, channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 }, acceptDownloads: true })).newPage();
page.on("console", (m) => { if (!/React DevTools|\[vite\]/.test(m.text())) out(`page.${m.type()} ${m.text().slice(0, 700)}`); });
page.on("pageerror", (e) => out(`pageerror ${String(e.stack ?? e).slice(0, 800)}`));
page.on("worker", (w) => w.on("console", (m) => { out(`worker.${m.type()} ${m.text().slice(0, 700)}`); }));
page.on("crash", () => out("PAGE CRASH"));
page.on("close", () => out("PAGE CLOSE"));
browser.on("disconnected", () => out("BROWSER DISCONNECTED"));
page.on("download", (d) => out(`download ${d.suggestedFilename()}`));
page.on("requestfailed", (r) => out(`requestfailed ${r.url().slice(-120)} ${r.failure()?.errorText}`));
page.on("request", (r) => { if (/operation-settle\/.*tasks|job-ledger/.test(decodeURIComponent(r.url()))) globalThis.__urls = [...(globalThis.__urls ?? []), r.url()]; });
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
out(`webgpu ${await page.evaluate(async () => { try { const a = await navigator.gpu?.requestAdapter(); return a ? `adapter ${a.info?.vendor ?? ""}/${a.info?.architecture ?? ""}` : "no adapter"; } catch (e) { return `error ${e}`; } })}`);
await page.locator('[data-tab-id="framework.category.command"]:visible, [id="framework.category.command"]').first().click({ force: true });
await page.waitForTimeout(800);
await page.locator('[id="command.category.transfer"]').first().click({ force: true });
await page.waitForTimeout(800);
out("clicking exportPng");
await page.locator('[id$="#editor.exportPng"]').first().click({ force: true });
const tasksText = () => page.evaluate(() => [...document.querySelectorAll('[id*="task-manager"],[data-tab-id*="task"],[aria-label*="ask"]')].map((e) => `${e.id || e.getAttribute("data-tab-id")}: ${(e.innerText || "").replace(/\s+/g, " ").slice(0, 300)}`).join(" | "));
out(`tab candidates ${await page.evaluate(() => [...document.querySelectorAll("[data-tab-id]")].map((e) => e.getAttribute("data-tab-id")).join(","))}`);
await page.locator('[data-tab-id="os.task-manager"]:visible, [data-tab-id*="task"]:visible').first().click({ force: true }).catch((e) => out(`no tasks tab ${e.message.slice(0, 100)}`));
while (Date.now() - t0 < seconds * 1000) {
  await page.waitForTimeout(10000);
  const snap = await page.evaluate(async (urls) => { const r = {}; for (const u of urls) { const m = await import(u); for (const k of Object.keys(m)) if (/SnapshotV1$/.test(k)) r[k] = JSON.stringify(m[k]()).slice(0, 300); } return r; }, globalThis.__urls ?? []);
  out(`snap ${JSON.stringify(snap)}`);
}
await browser.close();
