/** 🔬️ Probes the Viewer wheel zoom: samples the orange extent and the page after each wheel step. */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { setTimeout as delay } from "node:timers/promises";
const fixtureDir = resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser");
const require = createRequire(join(fixtureDir, "🟦️.mjs"));
const { chromium } = require("playwright");
const { paintExtent } = await import(pathToFileURL(resolve(import.meta.dir, "viewer-paint-26.mjs")).href);
const [origin, outDir] = process.argv.slice(2);
const color = { color: [250, 149, 0], tolerance: 24 };
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: "en", viewport: { width: 1600, height: 1000 }, serviceWorkers: "block" })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.goto(`${origin}?plugin=draw&lang=en`, { waitUntil: "domcontentloaded" });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady, undefined, { timeout: 300000 });
await page.locator('[id="playground.navbar.roles.viewer"]').click();
const surface = page.locator('[data-surface-role="viewer"]:visible').filter({ has: page.locator("canvas:visible") });
await surface.waitFor({ timeout: 60000 });
const canvas = surface.locator("canvas:visible").first();
const sample = async label => console.log(label, JSON.stringify(await paintExtent(await canvas.screenshot({ animations: "disabled" }), color)), JSON.stringify(await canvas.boundingBox()));
await delay(3000);
await sample("baseline");
const box = await canvas.boundingBox();
await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
await page.mouse.wheel(0, -500);
for (let i = 0; i < 8; i++) { await delay(700); await sample(`in+${i}`); }
await page.screenshot({ path: join(outDir, "probe-zoomed.png") });
await page.mouse.wheel(0, 1000);
for (let i = 0; i < 6; i++) { await delay(700); await sample(`out+${i}`); }
await browser.close();
