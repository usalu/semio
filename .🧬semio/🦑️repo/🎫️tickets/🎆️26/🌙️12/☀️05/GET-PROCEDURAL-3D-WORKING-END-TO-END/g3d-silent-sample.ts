/** 🔬️ Prints a sample of the silent typed-operation diagnostic lines while the default example converges; usage: bun g3d-silent-sample.ts [seconds] [every]. */
import { chromium } from "/Users/ueli/Documents/semio/.cache/b/d/m/j/82816453106c24a5663a/node_modules/playwright/index.mjs";
const seconds = Number(process.argv[2] ?? "40"), every = Number(process.argv[3] ?? "200");
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1600, height: 1000 } });
let seen = 0;
const attach = (w: { on: Function }) => w.on("console", (m: { text(): string }) => { const t = m.text(); if (/typed-operation silent/.test(t) && seen++ % every === 0) console.log(Date.now() % 1000000, t.slice(t.indexOf(" op "), t.indexOf(" op ") + 1800)); });
page.on("worker", attach);
await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
await page.goto("http://127.0.0.1:6018/");
await page.waitForSelector("[id='framework.panel.artifact']", { timeout: 120000 });
await page.waitForTimeout(8000);
const skip = page.locator("[id='ui.introduction.skip']"); if (await skip.count()) await skip.click().catch(() => {});
await page.locator("[id='framework.panel.artifact']").click();
await page.waitForTimeout(seconds * 1000);
console.log("lines", seen);
await browser.close();
