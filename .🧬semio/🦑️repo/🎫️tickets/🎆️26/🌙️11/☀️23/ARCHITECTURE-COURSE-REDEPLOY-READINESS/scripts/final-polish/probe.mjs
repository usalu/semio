import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { launch, played, geometry } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
const [vp = "1440x900", scheme = "light", hash = "", ...rest] = process.argv.slice(2);
const expr = process.env.EXPR;
const [w, h] = vp.split("x").map(Number);
const browser = await launch();
const phone = w < 768;
const context = await browser.newContext({ storageState: await (async () => { if (existsSync("state.json")) return JSON.parse(readFileSync("state.json", "utf8")); const st = await played(browser); writeFileSync("state.json", JSON.stringify(st)); return st; })(), viewport: { width: w, height: h }, hasTouch: w < 1200, isMobile: phone, deviceScaleFactor: process.env.DPR ? +process.env.DPR : 1, locale: "de-DE", colorScheme: scheme });
const page = await context.newPage();
await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await page.waitForSelector("#course-main");
await page.evaluate((x) => { location.hash = x; }, hash);
await page.waitForTimeout(2500);
if (process.env.CSS) await page.addStyleTag({ content: process.env.CSS });
if (expr) console.log(JSON.stringify(await page.evaluate(expr), null, 1));
if (process.env.SHOT) { const clip = process.env.CLIP ? Object.fromEntries(process.env.CLIP.split(",").map((v, i) => [["x", "y", "width", "height"][i], +v])) : undefined; await page.screenshot({ path: process.env.SHOT, clip }); }
await browser.close();
