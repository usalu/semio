import { existsSync, readFileSync, mkdirSync } from "node:fs";
import { launch, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { audit } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
const [vp, scheme, quiz = "physics", tag = "run"] = process.argv.slice(2);
const [w, h] = vp.split("x").map(Number);
const phone = w < 768;
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const browser = await launch();
const context = await browser.newContext({ storageState: JSON.parse(readFileSync("state.json", "utf8")), viewport: { width: w, height: h }, hasTouch: w < 1200, isMobile: phone, userAgent: phone ? UA : undefined, locale: "de-DE", colorScheme: scheme });
context.setDefaultTimeout(40000);
const page = await context.newPage();
const snap = async (name) => { await page.waitForTimeout(process.env.WAIT ? +process.env.WAIT : 900); await page.screenshot({ path: `${tag}-${vp}-${scheme}-${quiz}-${name}.png` }); const r = await page.evaluate(audit, geometry); const hits = ["radius", "shadow", "gap", "inset", "frame", "track", "target", "scroll", "overlay", "contrast"].filter((k) => r[`${k}Count`]).map((k) => `${k} ${r[`${k}Count`]}: ${r[k].slice(0, 3).join(" | ")}`); console.log(name, hits.join("; ") || "clean"); };
await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await page.waitForSelector("#course-main");
await page.evaluate((q) => { location.hash = q; }, quiz);
await page.waitForTimeout(1500);
await page.getByText(/^(Mittel|Medium)$/).first().click();
await page.getByRole("button", { name: /Starten|Start|Nochmal|Fortsetzen/ }).first().click();
await page.waitForSelector('[data-card="run"]');
await snap("run");
if (process.env.EXPR_RUN) { console.log(JSON.stringify(await page.evaluate(process.env.EXPR_RUN), null, 1)); await browser.close(); process.exit(0); }
const steps = page.locator('[data-card="run"] [data-run-step], [data-card="run"] .course-step');
const n = await steps.count();
for (let t = 0; t < n; t++) try {
  await steps.nth(t).click();
  await page.waitForTimeout(600);
  if (!process.env.NOSELECT) for (const s of await page.locator('[data-card="task"] select').all()) if ((await s.locator("option").count()) > 1) await s.selectOption({ index: 1 }).catch(() => {});
  await snap(`task${t + 1}`);
} catch (e) { console.log(`task${t + 1} ERR`, String(e).split("\n")[0].slice(0, 120)); }
await page.getByRole("button", { name: /abgeben|submit/i }).first().click();
await page.waitForTimeout(600);
await page.getByRole("alertdialog").getByRole("button", { name: /abgeben|submit/i }).click();
await page.waitForSelector('[data-card="results"]');
await snap("results");
if (process.env.EXPR) console.log(JSON.stringify(await page.evaluate(process.env.EXPR), null, 1));
await browser.close();
