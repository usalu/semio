/** 🩺️ Headless boot trace: polls the Layout page state with a bounded evaluate every 5 s to tell a blocked main thread from a slow boot.
 * Usage: bun claude-layout-boot-trace.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH, SEMIO_TRACE_SECONDS, SEMIO_TRACE_ARGS space-separated, SEMIO_TRACE_HEADED=1, SEMIO_TRACE_CHANNEL=chromium)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6079/?plugin=layout";
const seconds = Number(process.env.SEMIO_TRACE_SECONDS ?? 180);
const t0 = Date.now();
const out = (m) => console.log(`${((Date.now() - t0) / 1000).toFixed(1)}s ${m}`);
const args = (process.env.SEMIO_TRACE_ARGS ?? "--enable-unsafe-webgpu --ignore-gpu-blocklist --enable-unsafe-swiftshader").split(" ").filter(Boolean);
const browser = await chromium.launch({ headless: process.env.SEMIO_TRACE_HEADED !== "1", args, ...(process.env.SEMIO_TRACE_CHANNEL ? { channel: process.env.SEMIO_TRACE_CHANNEL } : {}) });
out(`args=${args.join(" ")} headed=${process.env.SEMIO_TRACE_HEADED === "1"}`);
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
await page.addInitScript(() => {
  const tell = (what) => console.debug(`[sync-call] ${what} ${new Error().stack.split("\n").slice(2, 9).map((l) => l.trim().replace(/https?:\/\/[^/]+/, "")).join(" <- ")}`);
  const open = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (m, u, a) { if (a === false) tell(`sync-xhr ${m} ${String(u).slice(-120)}`); return open.apply(this, arguments); };
  for (const k of ["getItem", "setItem", "removeItem", "key", "clear"]) { const f = Storage.prototype[k]; Storage.prototype[k] = function () { tell(`storage.${k}`); return f.apply(this, arguments); }; }
  const d = Object.getOwnPropertyDescriptor(Document.prototype, "cookie");
  Object.defineProperty(Document.prototype, "cookie", { get() { tell("cookie.get"); return d.get.call(this); }, set(v) { tell("cookie.set"); d.set.call(this, v); }, configurable: true });
});
page.on("console", (m) => out(`console.${m.type()} ${m.text().slice(0, 300)}`));
page.on("pageerror", (e) => out(`pageerror ${String(e).slice(0, 600)}`));
page.on("requestfailed", (r) => out(`requestfailed ${r.url().slice(-140)} ${r.failure()?.errorText}`));
page.on("crash", () => out("page crash"));
const pending = new Map();
page.on("request", (r) => pending.set(r, Date.now()));
for (const ev of ["requestfinished", "requestfailed"]) page.on(ev, (r) => pending.delete(r));
await page.goto(url, { waitUntil: "domcontentloaded" });
out("domcontentloaded");
const probe = () => page.evaluate(() => {
  const h = document.documentElement;
  return { ready: h.getAttribute("data-semio-os-ready"), error: h.getAttribute("data-semio-os-error"), hosts: [...document.querySelectorAll("[data-surface-id]")].map((e) => e.getAttribute("data-surface-id")), status: [...document.querySelectorAll('[role="status"]')].map((e) => e.innerText.trim()).filter(Boolean).slice(0, 4) };
});
while (Date.now() - t0 < seconds * 1000) {
  const s = await Promise.race([probe(), new Promise((r) => setTimeout(() => r("evaluate timed out after 5 s (main thread blocked)"), 5000))]).catch((e) => `evaluate failed ${e}`);
  out(JSON.stringify(s));
  if (typeof s === "string") out(`pending ${[...pending].map(([r, t]) => `${r.method()} ${r.resourceType()} ${r.url().slice(-160)} ${Math.round((Date.now() - t) / 1000)}s`).join(" | ").slice(0, 3000)}`);
  if (s?.ready === "layout" && s.hosts.length) break;
  await new Promise((r) => setTimeout(r, 5000));
}
await browser.close();
