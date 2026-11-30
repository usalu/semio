/** 🔬️ Read-only hop probe: one drag with selectMarquee vs shapeRect, DOM pointer events + every semio.hop.* measure. Usage: bun probe-hops-28.mjs <selectMarquee|shapeRect|selectLasso> [baseUrl]. (derived from) probe-select-28: one selection gesture as the FIRST action on a fresh page (marquee | lasso | direct) with guest diagnostics, printing the guest invocations (hop measures), the typed-operation rows (stage, rej, session) seen while it ran, selection lines and the final status. Usage: bun probe-select-28.mjs <marquee|lasso|direct> [baseUrl] */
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
const id = kind;
const group = kind === "shapeRect" ? "Drawing" : "Select";
await page.locator(`[id^="ui.utilities."][id$=".group.group:${group}"]`).first().click({ timeout: 8000 }).catch(() => {});
await page.locator(`[id="${id}"]`).first().click({ timeout: 15000 });
await page.waitForTimeout(1500);
const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const box = await canvas.boundingBox();
const at = (fx, fy) => [box.x + box.width * fx, box.y + box.height * fy];
await page.evaluate(() => { performance.clearMeasures(); window.__dom = []; for (const t of ["pointerdown","pointermove","pointerup","pointercancel","pointerleave","lostpointercapture"]) window.addEventListener(t, e => window.__dom.push(`${t}@${Math.round(performance.now())}:${e.target?.tagName ?? "?"}${e.target?.closest?.("[data-ui-node-key]")?.getAttribute("data-ui-node-key") ?? ""}`), true); });
armed = true;
{ const [x0, y0] = at(+(process.env.P0 ?? 0.3), +(process.env.P0 ?? 0.3)); await page.mouse.move(x0, y0); await page.mouse.down(); const [x, y] = at(+(process.env.P1 ?? 0.7), +(process.env.P1 ?? 0.7)); await page.mouse.move(x, y, { steps: 10 }); await page.mouse.up(); }
await page.waitForTimeout(6000);
const dom = await page.evaluate(() => window.__dom);
const cnt = (re) => dom.filter(d => re.test(d)).length;
console.log(`${kind} DOM: down=${cnt(/^pointerdown/)} move=${cnt(/^pointermove/)} up=${cnt(/^pointerup/)} cancel=${cnt(/cancel|lostpointer/)}; down/up targets: ${dom.filter(d => /^pointer(down|up)/.test(d)).join(" ")}`);
console.log("status:", await status());
const ms = await page.evaluate(() => performance.getEntriesByType("measure").filter(m => /^semio\.hop/.test(m.name)).map(m => `${m.name.replace("semio.hop.", "")}:${m.detail?.actionId ?? ""}@${Math.round(m.startTime)}`));
const by = {}; for (const m of ms) { const [st, rest] = m.split(":"); (by[st] ??= []).push(rest); }
for (const [st, v] of Object.entries(by)) { const c = {}; for (const r of v) c[r.replace(/@.*/, "")] = (c[r.replace(/@.*/, "")] ?? 0) + 1; console.log(`hop ${st}:`, JSON.stringify(c)); }
await browser.close();
