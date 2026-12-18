/** 📸 Design review sweep: every screen/state per viewport and scheme into 🗑️generated/design/shots. Usage: node design-shots.mjs <vp,vp|all> <light|dark|both> [parts: intro,static,flow] */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/design/shots");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const VPS = { "375x812": [375, 812, "phone"], "430x932": [430, 932, "phone"], "768x1024": [768, 1024, "tablet"], "1024x1366": [1024, 1366, "tablet"], "1366x768": [1366, 768, "desktop"], "1440x900": [1440, 900, "desktop"], "1920x1080": [1920, 1080, "desktop"], "2560x1440": [2560, 1440, "desktop"] };
const [vpArg = "all", schemeArg = "light", partsArg = "intro,static,flow"] = process.argv.slice(2);
const names = vpArg === "all" ? Object.keys(VPS) : vpArg.split(",");
const schemes = schemeArg === "both" ? ["light", "dark"] : [schemeArg];
const parts = partsArg.split(",");
const BASE = "http://127.0.0.1:6061/";
for (const name of names) for (const scheme of schemes) {
  const [width, height, cls] = VPS[name];
  const browser = await chromium.launch({ channel: "chromium" });
  const mk = async introduced => {
    const context = await browser.newContext({ viewport: { width, height }, hasTouch: cls !== "desktop", isMobile: cls === "phone", userAgent: cls === "phone" ? UA : undefined, locale: "de-DE", colorScheme: scheme });
    context.setDefaultTimeout(150000);
    const page = await context.newPage();
    if (introduced) await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
    return { context, page };
  };
  const tag = `${name}-${scheme}`;
  const snap = async (page, state) => { await page.waitForTimeout(1100); await page.screenshot({ path: join(out, `${tag}-${state}.png`), timeout: 60000 }).catch(e => console.log("shot fail", state, String(e).slice(0, 80))); };
  const step = async (n, fn) => { try { await fn(); } catch (e) { console.log(tag, n, "ERR", String(e).split("\n")[0].slice(0, 160)); process.exitCode = 3; } };
  if (parts.includes("intro")) await step("intro", async () => {
    const { context, page } = await mk(false);
    await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 150000 });
    const box = '[data-slot="introduction-info-box"]';
    await page.waitForSelector(box, { timeout: 150000 });
    for (let i = 1; i <= 6; i++) {
      await page.waitForTimeout(1500);
      await snap(page, `intro-${i}`);
      if (!(await page.$(box))) break;
      await page.locator(`${box} button`).filter({ hasText: /Weiter|Next|Fertig|Done/ }).first().click({ timeout: 5000 }).catch(() => {});
    }
    await context.close();
  });
  if (parts.includes("static")) await step("static", async () => {
    let { context, page } = await mk(true);
    await page.goto(BASE + "?preview=1", { waitUntil: "domcontentloaded", timeout: 150000 });
    await page.waitForSelector("[data-course-grid]", { timeout: 150000 });
    await page.waitForTimeout(1500);
    await snap(page, "offline-overview");
    await context.close();
    ({ context, page } = await mk(true));
    await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 150000 });
    await page.waitForSelector("[data-course-grid]", { timeout: 150000 });
    for (const s of ["", "quizzes", "energy", "ai", "parametric", "physics", "assignments", "clips", "board", "badges", "prefs", "learner", "clip-physical-fundamentals"]) {
      await page.evaluate(h => { location.hash = h; }, s);
      await snap(page, `s-${s || "overview"}`);
    }
    await context.close();
  });
  if (parts.includes("flow")) await step("flow", async () => {
    const { context, page } = await mk(true);
    await page.goto(BASE, { waitUntil: "domcontentloaded", timeout: 150000 });
    await page.waitForSelector("[data-course-grid]", { timeout: 150000 });
    await page.waitForTimeout(1200);
    await step("identity", async () => {
      await page.evaluate(() => { location.hash = "learner"; });
      await page.waitForTimeout(1500);
      await page.locator('[data-layered-pane="learner"] [data-overview-card-action="primary"]').first().click({ timeout: 10000 });
      await page.waitForSelector('[role="dialog"]');
      await snap(page, "f-identity-dialog");
      await page.locator('input[type="radio"][value="pseudonym"]').locator("xpath=ancestor::label[1]").click();
      await snap(page, "f-identity-pseudonym");
      await page.locator('input[type="radio"][value="anonymous"]').locator("xpath=ancestor::label[1]").click();
      await page.locator('[role="dialog"] [data-overview-card-action="primary"]').click();
      await page.waitForTimeout(1500);
      await page.evaluate(() => { location.hash = "learner"; });
      await snap(page, "f-signed-in");
    });
    await step("quiz", async () => {
      await page.evaluate(() => { location.hash = "physics"; });
      await page.waitForTimeout(1500);
      await page.locator('[data-layered-pane="physics"] input[type="radio"][value="medium"]').locator("xpath=ancestor::label[1]").click();
      await snap(page, "f-quiz-chooser");
      await page.locator('[data-layered-pane="physics"] [data-card="quiz-challenge"] [data-overview-card-action="primary"]').click();
      await page.waitForSelector('#course-main [data-card="run"]', { timeout: 150000 });
      await snap(page, "f-run");
    });
    const count = await page.locator('#course-main [data-card="run"] nav button').count().catch(() => 0);
    for (let t = 0; t < Math.min(count, 12); t++) await step(`task${t}`, async () => {
      await page.locator('#course-main [data-card="run"] nav button').nth(t).click();
      await snap(page, `f-task-${t + 1}`);
    });
    await step("submit", async () => {
      await page.locator('#course-main [data-card="run"] [data-overview-card-action="primary"]').last().click();
      await page.waitForTimeout(800);
      const c = page.getByRole("alertdialog");
      if (await c.isVisible().catch(() => false)) { await snap(page, "f-submit-confirm"); await c.locator('[data-overview-card-action="primary"]').click(); }
      await page.waitForSelector('#course-main [data-card="results"]', { timeout: 150000 });
      await snap(page, "f-results");
      await page.evaluate(() => { document.querySelector("#course-main")?.scrollBy(0, 900); });
      await snap(page, "f-results-2");
    });
    await step("after", async () => {
      for (const s of ["board", "badges"]) { await page.evaluate(h => { location.hash = h; }, s); await snap(page, `f-${s}-after`); }
    });
    await context.close();
  });
  await browser.close();
}
