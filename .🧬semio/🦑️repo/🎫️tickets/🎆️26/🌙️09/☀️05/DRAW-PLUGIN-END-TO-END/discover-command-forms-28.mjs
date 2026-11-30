/** 🔎️ Read-only: prints the form ids of addLayer, combineBoolean, deleteSelection, importSvg from the served Command panel. Usage: PLAYWRIGHT_BROWSERS_PATH=… repo tools exec --light bun -- discover-command-forms-28.mjs [en|de] [baseUrl] */
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { discoverCommandForms } from "./command-panel-28.mjs";
const { chromium } = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"))("playwright");
const base = process.argv[3] ?? process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:60231/";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale: process.argv[2] ?? "en", viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.goto(`${base}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(6000);
console.log(JSON.stringify(await discoverCommandForms(page), null, 1));
await browser.close();
