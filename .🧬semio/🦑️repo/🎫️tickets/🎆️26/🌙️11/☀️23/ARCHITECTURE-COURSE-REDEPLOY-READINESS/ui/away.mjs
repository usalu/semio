/** 📡️ Shows the proctor-away banner: opens the page against the live proctor, waits for it to be connected, then the caller stops the proctor (touch the file `stop`) — node away.mjs <viewport> */
import { launch, open, VIEWPORTS, out, audit } from "./lib.mjs";
import { writeFileSync, existsSync } from "node:fs";
import { join } from "node:path";
const vp = VIEWPORTS.find(v => v[0] === process.argv[2]);
const browser = await launch();
const { page } = await open(browser, vp, {});
await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
await page.goto("http://127.0.0.1:6061/#quizzes", { waitUntil: "domcontentloaded", timeout: 180000 });
await page.waitForSelector("[data-course-grid]", { timeout: 60000 });
await page.waitForTimeout(3000);
await page.screenshot({ path: join(out, `away-${vp[0]}-before.png`) });
writeFileSync(join(out, "away.ready"), "1");
for (let i = 0; i < 120 && !existsSync(join(out, "away.stopped")); i++) await page.waitForTimeout(500);
await page.waitForTimeout(8000);
console.log(JSON.stringify(await page.evaluate(audit)));
console.log(await page.evaluate(() => document.querySelector(".course-connection")?.textContent));
await page.screenshot({ path: join(out, `away-${vp[0]}-after.png`) });
await browser.close();
