/** 🔬️ Probe: import a PNG through the Add Layer command, press the trace utility on it, and print what the guest was asked (hop measures of `canvasPointerDown` continuations), the layer count over time and every console line that mentions trace, selection or a fault. No source instrumentation. */
import { createRequire } from "node:module";
import { resolve, join } from "node:path";
import { deflateSync, crc32 } from "node:zlib";
import { openCommandForm } from "./command-panel-28.mjs";
const { chromium } = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))("playwright");
const base = process.argv[2] ?? process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:60231/";
const png = (() => { const size = 8, chunk = (t, d) => { const b = Buffer.concat([Buffer.from(t), d]), o = Buffer.alloc(b.length + 8); o.writeUInt32BE(d.length, 0); b.copy(o, 4); o.writeUInt32BE(crc32(b) >>> 0, b.length + 4); return o; }; const h = Buffer.alloc(13); h.writeUInt32BE(size, 0); h.writeUInt32BE(size, 4); h[8] = 8; h[9] = 6; const rows = Buffer.alloc((size * 4 + 1) * size); for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) { const o = y * (size * 4 + 1) + 1 + x * 4; rows[o] = 220; rows[o + 1] = 50; rows[o + 2] = 50; rows[o + 3] = 255; } return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", h), chunk("IDAT", deflateSync(rows)), chunk("IEND", Buffer.alloc(0))]); })();
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
const lines = [];
page.on("crash", () => console.log("PAGE CRASHED"));
page.on("close", () => console.log("PAGE CLOSED"));
const stage = t => console.log(`[stage] ${t}`);
const keep = t => /trace|selection lost|source|geometry|pointer|fault|refus/i.test(t);
page.on("console", m => { const t = m.text(); if (keep(t) && !t.startsWith("[DEBUG]")) lines.push(`page ${m.type()} ${t.slice(0, 260)}`); });
page.on("worker", w => w.on("console", m => { const t = m.text(); if (keep(t)) lines.push(`worker ${m.type()} ${t.slice(0, 260)}`); }));
await page.goto(`${base}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(8000);
const layers = () => page.evaluate(() => (document.querySelector('[id="drawing-composite"] [data-slot="engagement-status"]')?.textContent ?? "").match(/(\d+) (?:layers?|Ebenen?)/)?.[1] ?? null);
const engagement = page.locator('[id^="framework.window."][id$=".engagement.toggle"]').first();
await engagement.click({ timeout: 15000 }).catch(() => {});
stage("open command");
const form = await openCommandForm(page, "addLayer");
await form.arg("kind").click({ timeout: 15000 });
await page.getByRole("option", { name: "Image", exact: true }).click({ timeout: 15000 });
const chooser = page.waitForEvent("filechooser", { timeout: 30000 });
await form.execute.click({ timeout: 15000 });
await (await chooser).setFiles({ name: "probe.png", mimeType: "image/png", buffer: png });
stage("imported file set");
const series = [];
for (let i = 0; i < 20; i++) { await page.waitForTimeout(1000); series.push(await layers()); }
console.log("layers after import (1 s steps):", series.join(","));
await page.locator('[id^="framework.window."][id$=".utilityBar.unfold"]').first().click({ timeout: 15000 }).catch(() => {});
for (const g of ["Drawing", "Select", "Combine"]) { await page.locator(`[id^="ui.utilities."][id$=".group.group:${g}"]`).first().click({ timeout: 4000 }).catch(() => {}); if (await page.locator('[id="trace"]').first().isVisible().catch(() => false)) break; }
await page.locator('[id="trace"]').first().click({ timeout: 15000 });
await page.evaluate(() => performance.clearMeasures());
const canvas = page.locator('[data-surface-role="editor"] [data-ui-node-key="drawing.play.composite"] canvas').first();
const box = await canvas.boundingBox();
await page.mouse.click(box.x + box.width * 0.5, box.y + box.height * 0.5);
const after = [];
for (let i = 0; i < 25; i++) { await page.waitForTimeout(1000); after.push(await layers()); }
console.log("layers after the trace press (1 s steps):", after.join(","));
const invoked = await page.evaluate(() => performance.getEntriesByType("measure").filter(m => /invoke$/.test(m.name)).map(m => `${m.detail?.actionId}@${Math.round(m.startTime)}+${Math.round(m.duration)}`));
console.log("guest invocations after the press:", invoked.join(" "));
console.log(lines.slice(0, 40).join("\n"));
await browser.close();
