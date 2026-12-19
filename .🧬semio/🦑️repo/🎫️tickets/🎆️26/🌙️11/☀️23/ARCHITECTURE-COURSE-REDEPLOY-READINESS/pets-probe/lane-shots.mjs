import { createRequire } from "node:module";
const require = createRequire("/Users/ueli/Documents/semio/node_modules/");
const { chromium } = require("playwright-core");
const out = process.argv[2];
const browser = await chromium.launch({ channel: "chrome" });
for (const [w, h] of [[390, 844], [1024, 768], [1440, 900]]) {
  const context = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
  await context.addInitScript(() => { try { localStorage.setItem("semio.course.architecture.introduced", "true"); } catch {} });
  const page = await context.newPage();
  await page.goto("http://127.0.0.1:6103/#prefs");
  await page.waitForTimeout(500);
  const body = await page.evaluate(() => document.body.innerText.slice(0, 120));
  await page.waitForSelector(".pet-layer svg.pet", { timeout: 40000 }).catch(() => undefined);
  await page.waitForTimeout(2500);
  for (const hash of ["prefs", "quizzes"]) {
    await page.evaluate((id) => (window.location.hash = id), hash);
    await page.waitForTimeout(1500);
    const info = await page.evaluate(() => {
      const main = document.querySelector("#course-main")?.getBoundingClientRect();
      const footer = document.querySelector(".course-app > footer")?.getBoundingClientRect();
      return { lane: document.querySelector(".course-app")?.hasAttribute("data-pets-lane"), laneHeight: footer && main ? footer.top - main.bottom : null, pets: [...document.querySelectorAll(".pet-layer svg.pet")].map((p) => p.getAttribute("data-pet") + ":" + p.getAttribute("data-pet-footing")) };
    });
    console.log(w, hash, JSON.stringify(info), body.replace(/\n/g, " ").slice(0, 60));
    await page.screenshot({ path: `${out}/${w}-${hash}.png` });
  }
  await context.close();
}
await browser.close();
