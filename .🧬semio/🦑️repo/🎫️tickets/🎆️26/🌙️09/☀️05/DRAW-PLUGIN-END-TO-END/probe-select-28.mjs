/** 🔬️ Read-only probe: one selection gesture as the FIRST action on a fresh page (marquee | lasso | direct) with guest diagnostics, printing the guest invocations (hop measures), the typed-operation rows (stage, rej, session) seen while it ran, selection lines and the final status. Usage: bun probe-select-28.mjs <marquee|lasso|direct> [baseUrl] */
import { createRequire } from "node:module";
import { resolve } from "node:path";
const { chromium } = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))("playwright");
const kind = process.argv[2] ?? "marquee";
const base = process.argv[3] ?? process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:60231/";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
const lines = []; let armed = false;
const keep = t => /typed-operation|selection lost|interaction|canvasPointer|Select|select|refus|fault|rej=|Worker|AwaitingAck/i.test(t) && !/reactor more-work|crossing|hot|vite/i.test(t);
page.on("console", m => { if (armed) { const t = m.text(); if (keep(t)) lines.push(`page   ${t.slice(0, 520)}`); } });
page.on("worker", w => w.on("console", m => { if (armed) { const t = m.text(); if (keep(t)) lines.push(`worker ${t.slice(0, 520)}`); } }));
await page.goto(`${base}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(10000);
const status = () => page.evaluate(() => { const t = document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? ""; const m = t.match(/(\d+) (?:layers?|Ebenen?) · (\d+) (?:selected|ausgewählt)/); return m ? `${m[1]} layers, ${m[2]} selected` : `(status unread: ${t.slice(0, 60)})`; });
await page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first().click({ timeout: 15000 }).catch(() => {});
await page.waitForTimeout(1000);
console.log("status before:", await status());
await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click({ timeout: 15000 }).catch(() => {});
const id = { marquee: "selectMarquee", lasso: "selectLasso", direct: "selectDirect" }[kind];
for (const g of ["Select"]) await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 8000 }).catch(() => {});
await page.locator(`[id="${id}"]`).first().click({ timeout: 15000 });
await page.waitForTimeout(1500);
const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const box = await canvas.boundingBox();
const at = (fx, fy) => [box.x + box.width * fx, box.y + box.height * fy];
await page.evaluate(() => performance.clearMeasures()); armed = true;
if (kind === "direct") { const [x, y] = at(0.5, 0.5); await page.mouse.click(x, y); }
else {
  const pts = kind === "marquee" ? [[0.02, 0.02], [0.98, 0.98]] : [[0.02, 0.02], [0.98, 0.02], [0.98, 0.98], [0.02, 0.98], [0.02, 0.04]];
  const [x0, y0] = at(...pts[0]); await page.mouse.move(x0, y0); await page.mouse.down();
  for (const p of pts.slice(1)) { const [x, y] = at(...p); await page.mouse.move(x, y, { steps: 10 }); }
  await page.mouse.up();
}
const series = [];
for (let i = 0; i < 20; i++) { await page.waitForTimeout(1000); series.push((await status()).replace(/ layers?, /, "L/").replace(" selected", "S")); }
console.log(`${kind}: status each second after release:`, series.join(" | "));
console.log("guest invocations:", (await page.evaluate(() => performance.getEntriesByType("measure").filter(m => /invoke$/.test(m.name)).map(m => `${m.detail?.actionId}[${Math.round(m.startTime)}+${Math.round(m.duration)}]`))).join(" "));
const rows = lines.filter(l => /typed-operation|selection lost|rej=/.test(l));
console.log(`diagnostic lines kept: ${lines.length}; typed-operation/selection rows: ${rows.length}`);
for (const l of [...new Set(rows.map(r => r.replace(/units=\d+ /, "")))].slice(0, 14)) console.log(l.slice(0, 480));
await browser.close();
