/** 🔬️ Proves openCommandForm: three consecutive forms (addLayer, combineBoolean, editSelection) plus a repeat of addLayer, then closes nothing. Usage: bun prove-command-forms-28.mjs [en|de] [baseUrl] */
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { openCommandForm } from "./command-panel-28.mjs";
const { chromium } = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))("playwright");
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: process.argv[2] ?? "en", viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.goto(`${process.argv[3] ?? process.env.SEMIO_DRAW_URL}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(6000);
for (const id of ["addLayer", "combineBoolean", "editSelection", "addLayer", "deleteSelection", "addLayer"]) {
  try { const f = await openCommandForm(page, id); console.log(`PASS ${id} execute visible=${await f.execute.isVisible()} direct=${f.direct ?? false}`); }
  catch (e) { console.log(`FAIL ${id}: ${String(e).slice(0, 300)}`); }
}
await browser.close();
