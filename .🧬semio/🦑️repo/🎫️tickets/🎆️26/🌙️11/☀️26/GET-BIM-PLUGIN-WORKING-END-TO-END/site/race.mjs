/** 🏁️ The law of a site the public may draw on: after the drawing crashes 25 (wheel over the plan while a line is typed) and 30 (quick walls with Escape and W) the editor goes on:
 * its windows stay, the walls drawn before are there, a further wall is accepted and the restart is said. In English and German, at full speed, in the installed Chrome.
 * For a component in which the crashes are fixed (`fixed`): the same provocations, and the law is that none of them crashes anything and drawing goes on.
 * usage from the repository root: bun race.mjs <url> [runs per crash] [en,de] [expected|fixed]; exit 1 when (`expected`, the default) a crash was not survived or a crash kind never happened (then the law proved
 * nothing about it), when (`fixed`) any run crashed, or its walls were not drawn, or no further wall was accepted. */
import { createRequire } from "node:module";
import { createDriver } from "../bim-editor-driver.ts";

const [url, runs = "2", languages = "en,de", mode = "expected"] = process.argv.slice(2), { chromium } = createRequire(process.cwd() + "/package.json")("playwright");
if (!["expected", "fixed"].includes(mode)) throw new Error(`race.mjs: the mode is expected or fixed, not ${mode}`);
const RESTARTED = { en: /editor was restarted/iu, de: /Editor wurde neu gestartet/iu };
const CRASH = /semio-plugin panic|actor-poll\.terminal|presence publication became stale|cold quote|guest of actor .* is dead/u;
const browser = await chromium.launch({ channel: "chrome", args: ["--enable-gpu", "--use-angle=metal"] });
const seen = { "25": 0, "30": 0 };
let failures = 0;
for (const language of languages.split(",")) for (const crash of ["25", "30"]) for (let run = 1; run <= Number(runs); run += 1) {
  const context = await browser.newContext({ viewport: { width: 1600, height: 1000 }, locale: language === "de" ? "de-DE" : "en-GB" }), page = await context.newPage(), lines = [];
  page.setDefaultTimeout(8000);
  page.on("console", (line) => lines.push(line.text().slice(0, 200)));
  const driver = createDriver(page, url, "/private/tmp", language);
  const death = () => lines.find((line) => CRASH.test(line)), kind = () => /cold quote/u.test(death() ?? "") ? "30" : /stale before commit/u.test(death() ?? "") ? "25" : "other";
  const label = `${language} provoke ${crash} run ${run}`;
  try {
    await page.goto(url); await page.locator("[data-semio-os-ready]").first().waitFor({ state: "attached", timeout: 90000 }); await page.waitForTimeout(6000); await driver.show("plan");
    await page.evaluate((pattern) => { window.__restarted = false; new MutationObserver(() => { if (new RegExp(pattern, "iu").test(document.body.innerText)) window.__restarted = true; }).observe(document.body, { subtree: true, childList: true, characterData: true }); }, RESTARTED[language].source);
    let kept = (await driver.counts()).wall;
    await driver.idle(); await driver.makeRoom(); await driver.arm("w"); await driver.enter("0, -3"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(5000);
    if (!death()) kept = (await driver.counts()).wall;
    try {
      if (!death()) await driver.arm("w");
      if (crash === "25" && !death()) {
        const box = await driver.surface("plan").boundingBox(); await driver.enter("0, -5"); await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
        for (let turn = 0; turn < 30 && !death(); turn += 1) { await page.keyboard.type("3"); await page.mouse.wheel(0, turn % 2 ? 60 : -60); await page.waitForTimeout(80); }
      } else for (let wall = 0; wall < 12 && !death(); wall += 1) { await driver.enter(`1, ${wall - 6}`); await driver.enter("3<0"); await page.keyboard.press("Escape"); await driver.arm("w"); }
    } catch (error) { if (!death()) throw error; }
    await page.waitForTimeout(1500);
    if (!death() && mode === "fixed") {
      await driver.show("plan"); await driver.idle(); const walls = (await driver.counts()).wall;
      await driver.arm("w"); await driver.enter("0, -7"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(3000);
      const further = (await driver.counts()).wall, holds = !death() && (crash !== "30" || walls > kept) && further === walls + 1;
      if (!holds) failures += 1;
      console.log(`${label}: ${holds ? "ok, no crash" : death() ? `FAILED: crash ${kind()} while drawing on` : "FAILED: no crash, but the walls were not drawn"} (walls ${kept} before, ${walls} after the provocation, ${further} after a new one)`);
      await context.close(); continue;
    }
    if (!death()) { console.log(`${label}: no crash`); await context.close(); continue; }
    const crashed = kind(), at = Date.now();
    seen[crashed] = (seen[crashed] ?? 0) + 1;
    await page.waitForTimeout(20000);
    const notice = await page.evaluate(() => window.__restarted), windows = await page.locator('[data-surface-id^="window:"]').count();
    let walls = -1, further = -1;
    if (windows > 0) {
      await page.waitForTimeout(Math.max(0, 32000 - (Date.now() - at)));
      await driver.show("plan"); walls = (await driver.counts()).wall;
      lines.length = 0; await driver.idle(); await driver.arm("w"); await driver.enter("0, -7"); await driver.enter("4<0"); await driver.idle(); await page.waitForTimeout(3000); further = (await driver.counts()).wall;
    }
    const holds = windows > 0 && walls >= kept && further === walls + 1 && notice;
    if (!holds || mode === "fixed") failures += 1;
    if (!holds && process.env.RACE_SAY) { await page.screenshot({ path: `${process.env.RACE_SAY}/race-failed.png` }); console.log("tool line:", await page.evaluate(() => [...document.querySelectorAll('[data-slot="window-tool-announcement"], [data-slot="window-search-body"] input')].map((element) => element.value ?? element.innerText).join(" | ")), "crashes since:", lines.filter((line) => CRASH.test(line)).length); }
    if (!holds && process.env.RACE_SAY) console.log(lines.filter((line) => /refus|panic|dead|InvariantViolated|guard|stopped/iu.test(line)).slice(0, 6).join("\n"));
    console.log(`${label}: ${mode === "fixed" ? "FAILED: " : ""}crash ${crashed} ${holds ? "survived" : "NOT SURVIVED"}: windows ${windows}, walls ${kept} before, ${walls} after, ${further} after a new one, notice ${notice ? "shown" : "missing"}`);
  } catch (error) {
    failures += 1;
    console.log(`${label}: FAILED ${String(error.message).split("\n")[0].slice(0, 120)}${death() ? ` (crash ${kind()})` : ""}`);
  }
  await context.close();
}
await browser.close();
for (const [crash, count] of Object.entries(seen)) if (mode === "expected" && count === 0) { failures += 1; console.log(`crash ${crash} never happened: nothing proven`); }
process.exit(failures ? 1 : 0);
