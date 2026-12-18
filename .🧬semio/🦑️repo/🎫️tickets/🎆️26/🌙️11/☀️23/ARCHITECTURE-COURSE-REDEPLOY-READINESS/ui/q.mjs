/** 🔎️ Runs a snippet in the page: node q.mjs <viewport> <hash> <js file or expression> */
import { launch, open, VIEWPORTS, out } from "./lib.mjs";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
const [vpName, hash = "", code, shot] = process.argv.slice(2);
const browser = await launch();
const { page } = await open(browser, VIEWPORTS.find(v => v[0] === vpName), { locale: process.env.LOCALE, scheme: process.env.SCHEME });
if (!process.env.INTRO) await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
await page.goto("http://127.0.0.1:6061/#" + hash, { waitUntil: "domcontentloaded", timeout: 180000 });
await page.waitForSelector("[data-course-grid]", { timeout: 60000 });
await page.waitForTimeout(2500);
console.log(JSON.stringify(await page.evaluate(existsSync(code) ? readFileSync(code, "utf8") : code), null, 1));
if (shot) await page.screenshot({ path: join(out, shot + ".png") });
await browser.close();
