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
await page.goto(url, { waitUntil: "domcontentloaded", timeout: 170000 });
await page.waitForTimeout(8000);
const seconds2 = Number(process.env.SEMIO_PROFILE_SECONDS ?? 20);
const sessions = [];
const root = await page.context().newCDPSession(page);
await root.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: false, flatten: true }).catch(() => {});
const main = root;
await main.send("Profiler.enable"); await main.send("Profiler.setSamplingInterval", { interval: 1000 }); await main.send("Profiler.start");
const workers = [];
for (const w of page.workers()) { try { const s = await page.context().newCDPSession(w); await s.send("Profiler.enable"); await s.send("Profiler.setSamplingInterval", { interval: 1000 }); await s.send("Profiler.start"); workers.push([w.url().slice(-60), s]); } catch (e) { out(`worker cdp ${e.message.slice(0, 80)}`); } }
out(`workers ${page.workers().length}`);
await page.locator('[data-tab-id="framework.category.command"]:visible, [id="framework.category.command"]').first().click({ force: true });
await page.waitForTimeout(800);
await page.locator('[id="command.category.transfer"]').first().click({ force: true });
await page.waitForTimeout(800);
out("clicking exportPng");
await page.locator('[id$="#editor.exportPng"]').first().click({ force: true });
await page.waitForTimeout(seconds2 * 1000);
const top = (profile) => { const self = new Map(); const byId = new Map(profile.nodes.map((n) => [n.id, n])); const dt = profile.timeDeltas; profile.samples.forEach((id, k) => { const n = byId.get(id); const key = `${n.callFrame.functionName || "(anon)"} ${n.callFrame.url.split("/").slice(-2).join("/")}:${n.callFrame.lineNumber}`; self.set(key, (self.get(key) ?? 0) + (dt[k] ?? 0)); }); const total = [...self.values()].reduce((a, b) => a + b, 0); return [total, [...self.entries()].sort((a, b) => b[1] - a[1]).slice(0, 14)]; };
for (const [name, s] of [["main", main], ...workers]) { const { profile } = await s.send("Profiler.stop"); const [total, rows] = top(profile); out(`PROFILE ${name} total=${(total / 1e6).toFixed(1)}s`); for (const [k, v] of rows) out(`  ${(v / 1e6).toFixed(2)}s ${k}`); }
await browser.close();
