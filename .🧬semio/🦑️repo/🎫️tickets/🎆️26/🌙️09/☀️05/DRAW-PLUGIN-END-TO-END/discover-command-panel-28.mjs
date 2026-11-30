/** 🔎️ Read-only discovery: opens the Draw editor, opens the footer Command panel, expands each category tab and prints every DOM id that names a command row, an argument input or an execute control. Changes nothing in the document.
 * Usage: PLAYWRIGHT_BROWSERS_PATH=… repo tools exec --light bun -- discover-command-panel-28.mjs [en|de] [baseUrl] */
import { createRequire } from "node:module";
import { resolve } from "node:path";
const require = createRequire(resolve("✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🟦️.mjs"));
const { chromium } = require("playwright");
const locale = process.argv[2] ?? "en";
const base = process.argv[3] ?? process.env.SEMIO_DRAW_URL ?? "http://127.0.0.1:61586/";
const browser = await chromium.launch({ headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
const page = await (await browser.newContext({ locale, viewport: { width: 1600, height: 1000 } })).newPage();
await page.routeWebSocket(a => a.searchParams.has("token"), () => undefined);
await page.goto(`${base}?plugin=draw`, { waitUntil: "domcontentloaded", timeout: 60000 });
await page.waitForFunction(() => document.documentElement.dataset.semioOsReady || document.documentElement.dataset.semioOsError, undefined, { timeout: 120000 });
await page.waitForTimeout(6000);
const ids = pattern => page.evaluate(source => [...document.querySelectorAll("[id]")].map(e => `${e.id}|dim=${e.getAttribute("data-dim")}|role=${e.getAttribute("role")}`).filter(line => new RegExp(source, "i").test(line)).slice(0, 120), pattern.source);
console.log("== before opening the command panel");
console.log((await ids(/command|ombine|addLayer|deleteSelection|exportDocument/)).join("\n"));
await page.getByRole("button", { name: /^(Command|Befehl)/ }).first().click({ timeout: 15000 }).catch(error => console.log("no Command button:", String(error).slice(0, 120)));
await page.waitForTimeout(1000);
console.log("== categories");
const categories = await page.evaluate(() => [...document.querySelectorAll('[id^="command.category."]')].map(e => e.id));
console.log(categories.join("\n"));
for (const category of categories) {
  await page.locator(`[id="${category}"]`).first().click({ timeout: 5000 }).catch(() => {});
  await page.waitForTimeout(600);
  console.log(`== after ${category}`);
  console.log((await ids(/addLayer|combineBoolean|deleteSelection|exportDocument|command\.|\.execute|\.arg\./)).join("\n"));
}
await browser.close();
