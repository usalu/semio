import { createRequire } from "node:module";
import { join } from "node:path";
import { played } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import cases from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🧬️idiom.cases.json" with { type: "json" };
const root = "/Users/ueli/Documents/semio";
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${root}/node_modules/`);
const g = cases.geometry;
const [mode = "select", width = "1440", headed = "0", level = "^(Leicht|Easy)$"] = process.argv.slice(2);
const browser = await require("playwright-core").chromium.launch({ channel: "chromium", headless: headed !== "1" });
const w = Number(width), h = w < 800 ? 844 : 900;
const storageState = await played(browser);
const ctx = await browser.newContext({ storageState, viewport: { width: w, height: h }, locale: g.locale, hasTouch: w < 800, isMobile: w < 800 });
ctx.setDefaultTimeout(120000);
await ctx.addInitScript(([key]) => localStorage.setItem(key, "true"), [g.introducedKey]);
const page = await ctx.newPage();
page.on("pageerror", (e) => console.log("pageerror", e.message));
const t0 = Date.now(); const T = (s) => console.log(`[${((Date.now() - t0) / 1000).toFixed(1)}s]`, s);
await page.goto(g.base, { waitUntil: "domcontentloaded" });
await page.waitForSelector("[data-course-grid], #course-main");
await page.evaluate(() => { location.hash = "heating"; });
await page.waitForTimeout(1500);
await page.getByText(new RegExp(level)).first().click();
await page.waitForTimeout(1000); await page.getByRole("button", { name: new RegExp(g.play.start) }).first().click(); await page.waitForTimeout(1500); console.log("clicked start", await page.evaluate(() => [...document.querySelectorAll("[data-card]")].map((e) => e.dataset.card).join(",")));
await page.waitForSelector(g.play.run, { timeout: 60000 }).catch(async () => { console.log("NO RUN", await page.evaluate(() => location.hash + " :: " + document.body.innerText.slice(-500))); process.exit(2); });
T("run open");
const selects = page.locator(`${g.play.run} select`);
const lag = () => page.evaluate(() => new Promise((r) => { const s = performance.now(); requestAnimationFrame(() => r(performance.now() - s)); }));
const taskCount = async () => page.locator(`${g.play.run} [role=tab], ${g.play.run} [data-task]`).count();
let worst = 0, total = 0;
for (let task = 0; task < 6; task++) {
  await page.waitForTimeout(3500);
  const heading = await page.evaluate((r) => document.querySelector(r)?.innerText.slice(0, 80).replace(/\n/g, " | "), g.play.run);
  T(`task ${task}: ${heading}; selects ${await selects.count()}`);
  for (let pass = 0; pass < 4; pass++) for (let i = 0; i < (await selects.count()); i++) {
    const sel = selects.nth(i);
    const options = await sel.locator("option:not([disabled])").evaluateAll((os) => os.map((o) => o.value));
    const current = await sel.inputValue();
    const pick = options.filter((v) => v !== "")[0];
    if (current !== "" || pick === undefined) continue;
    const s0 = Date.now();
    if (mode === "select") await sel.selectOption(pick, { timeout: 60000 });
    else if (mode === "keyboard") { await sel.focus(); await page.keyboard.press("ArrowDown"); }
    else if (mode === "mouse") { await sel.click({ timeout: 60000 }); await page.keyboard.press("ArrowDown"); await page.keyboard.press("Enter"); }
    const act = Date.now() - s0; total++;
    const l = await Promise.race([lag(), new Promise((r) => setTimeout(() => r("FROZEN > 30s"), 30000))]);
    worst = Math.max(worst, act);
    if (act > 500 || typeof l !== "number") T(`select ${i}: action ${act} ms, next frame ${l}`);
    if (typeof l !== "number") { await browser.close(); process.exit(3); }
  }
  const next = page.getByRole("button", { name: /Nächste Aufgabe|Next task/ }).first();
  if (!(await next.count()) || (await next.getAttribute("aria-disabled")) === "true" || (await next.isDisabled())) break;
  await next.click();
}
T(`filled ${total} selects, worst action ${worst} ms`);
await page.getByRole("button", { name: new RegExp(g.play.submit, "i") }).first().click();
await page.getByRole("alertdialog").getByRole("button", { name: new RegExp(g.play.submit, "i") }).click();
await page.waitForSelector(g.play.results, { timeout: 60000 });
T("results: " + (await page.evaluate((r) => document.querySelector(r).innerText.replace(/\n+/g, " | ").slice(0, 300), g.play.results)));
await browser.close();
