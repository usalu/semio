/** 🚶️ First visit, sign-in, then one quiz at one challenge played offline up to its results; screenshots and audit per state. Usage: node flow.mjs <viewport> <quiz> <challenge> [tag] — env LOCALE SCHEME MOTION FORCED ZOOM */
import { launch, open, VIEWPORTS, audit, out } from "./lib.mjs";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
const [vpName = "390x844", quiz = "physics", challenge = "medium", tag = "flow"] = process.argv.slice(2);
const vp = VIEWPORTS.find(v => v[0] === vpName);
const zoom = process.env.ZOOM === "2";
const v = zoom ? [vp[0], Math.round(vp[1] / 2), Math.round(vp[2] / 2), vp[3]] : vp;
const browser = await launch();
const { page, logs, context } = await open(browser, v, { locale: process.env.LOCALE ?? "de-DE", scheme: process.env.SCHEME ?? "light", reducedMotion: process.env.MOTION, forcedColors: process.env.FORCED, dpr: zoom ? 2 : 1 });
const result = {};
const snap = async name => {
  await page.waitForTimeout(1200);
  await page.screenshot({ path: join(out, `${tag}-${vpName}-${quiz}-${challenge}-${name}.png`), timeout: 60000 }).catch(() => {});
  result[name] = (await page.evaluate(audit)).issues;
};
const step = async (name, fn) => { try { await fn(); } catch (e) { result[name + "-ERROR"] = [String(e).split("\n")[0].slice(0, 200)]; } };
if (!process.env.INTRO) await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
await page.goto("http://127.0.0.1:6061/?preview=1", { waitUntil: "domcontentloaded", timeout: 120000 });
const box = '[data-slot="introduction-info-box"]';
if (process.env.INTRO) await page.waitForSelector(box, { timeout: 90000 });
else await page.waitForSelector("[data-course-grid]", { timeout: 90000 });
for (let i = 1; i <= (process.env.INTRO ? 8 : 0); i++) {
  await step(`intro-${i}`, async () => {
    await snap(`intro-${i}`);
    const r = await page.evaluate(b => { const e = document.querySelector(b).getBoundingClientRect(); return [e.left, e.top, e.right, e.bottom, innerWidth, innerHeight]; }, box);
    if (r[0] < 0 || r[1] < 0 || r[2] > r[4] + 0.5 || r[3] > r[5] + 0.5) result[`intro-${i}`].push(`intro box outside viewport ${r.map(Math.round)}`);
  });
  const next = page.locator(`${box} button`).filter({ hasText: /Weiter|Next|Fertig|Done|Finish/ }).first();
  if (!(await page.$(box))) break;
  if (/Fertig|Done|Finish/.test((await next.textContent()) ?? "")) { await next.click(); break; }
  await next.click();
  await page.waitForTimeout(500);
}
await step("overview-after-intro", () => snap("overview-after-intro"));
await step("identity", async () => {
  await page.evaluate(() => { location.hash = "learner"; });
  await page.waitForTimeout(1500);
  await page.locator('[data-layered-pane="learner"] [data-overview-card-action="primary"]').first().click({ timeout: 10000 });
  await page.waitForSelector('[role="dialog"]');
  await snap("identity");
  await page.locator('input[type="radio"][value="pseudonym"]').locator("xpath=ancestor::label[1]").click();
  await snap("identity-pseudonym");
  await page.locator('input[type="radio"][value="anonymous"]').locator("xpath=ancestor::label[1]").click();
  await page.locator('[role="dialog"] [data-overview-card-action="primary"]').click();
  await page.waitForTimeout(1500);
});
await step("signed-in", async () => { await page.evaluate(() => { location.hash = "learner"; }); await snap("learner-page"); });
await step("quiz-page", async () => {
  await page.evaluate(q => { location.hash = q; }, quiz);
  await page.waitForTimeout(1500);
  await page.locator(`[data-layered-pane="${quiz}"] input[type="radio"][value="${challenge}"]`).locator("xpath=ancestor::label[1]").click();
  await snap("quiz-page");
});
await step("start", async () => {
  await page.locator(`[data-layered-pane="${quiz}"] [data-card="quiz-challenge"] [data-overview-card-action="primary"]`).click();
  const discard = page.getByRole("alertdialog");
  await page.waitForSelector('#course-main [data-card="run"]', { timeout: 15000 }).catch(() => {});
  if (await discard.isVisible().catch(() => false)) await discard.locator('[data-overview-card-action="primary"]').click();
  await page.waitForSelector('#course-main [data-card="run"]');
  await snap("run");
});
const count = await page.locator('#course-main [data-card="run"] nav button').count().catch(() => 0);
for (let t = 0; t < count; t++) {
  await step(`task-${t + 1}`, async () => {
    await page.locator('#course-main [data-card="run"] nav button').nth(t).click();
    await page.waitForTimeout(1500);
    await snap(`task-${t + 1}`);
    const task = page.locator('#course-main [data-card="task"]');
    const clock = task.locator('[data-clock="closed"] button').first();
    if (await clock.count()) { await clock.click(); await page.waitForTimeout(800); await snap(`task-${t + 1}-clock`); }
    for (const keep of await task.getByRole("button", { name: /Reihenfolge übernehmen|Keep this order/ }).all()) await keep.click().catch(() => {});
    for (const sel of await task.locator("select").all()) {
      const val = await sel.evaluate(s => { const o = [...s.options].find(o => o.value && !o.disabled); return o?.value ?? ""; });
      if (val) await sel.selectOption(val).catch(() => {});
    }
    for (const input of await task.locator('input[type="text"],input:not([type])').all()) { await input.fill("100 W").catch(() => {}); await input.press("Enter").catch(() => {}); }
    await snap(`task-${t + 1}-answered`);
  });
}
await step("submit", async () => {
  const run = page.locator('#course-main [data-card="run"]');
  await run.locator('[data-overview-card-action="primary"]').last().click();
  await page.waitForTimeout(1000);
  const confirm = page.getByRole("alertdialog");
  if (await confirm.isVisible().catch(() => false)) { await snap("submit-confirm"); await confirm.locator('[data-overview-card-action="primary"]').click(); }
  await page.waitForSelector('#course-main [data-card="results"]', { timeout: 15000 });
  await snap("results");
});
result.console = [...new Set(logs)];
writeFileSync(join(out, `${tag}-${vpName}-${quiz}-${challenge}.json`), JSON.stringify(result, null, 1));
for (const [k, vv] of Object.entries(result)) if (vv.length) console.log(k, vv.length, "\n  " + vv.slice(0, Number(process.env.TOP ?? 8)).join("\n  "));
await browser.close();
