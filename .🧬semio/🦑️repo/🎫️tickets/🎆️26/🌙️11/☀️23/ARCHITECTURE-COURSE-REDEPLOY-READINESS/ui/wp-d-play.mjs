/** 🎮 WP-D play: signs in anonymously and plays quiz <quiz> at <challenge>: node wp-d-play.mjs <WxH> <light|dark> <quiz> <challenge> → shots of quiz page, every task, confirm, results, board, badges */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../../../../../..");
const out = join(here, "../🗑️generated/wp-d/shots");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const [vp = "375x812", scheme = "light", quiz = "physics", challenge = "Mittel", only = ""] = process.argv.slice(2);
const [width, height] = vp.split("x").map(Number);
const phone = width < 768;
const tag = `${vp}-${scheme}-${quiz}-${challenge}`;
const browser = await chromium.launch({ channel: "chromium" });
const context = await browser.newContext({ viewport: { width, height }, hasTouch: width < 1200, isMobile: phone, userAgent: phone ? UA : undefined, locale: "de-DE", colorScheme: scheme });
context.setDefaultTimeout(30000);
const page = await context.newPage();
await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 200)));
const snap = async (name, full = false) => { await page.waitForTimeout(900); await page.screenshot({ path: join(out, `${tag}-${name}.png`), fullPage: full }); };
const run = async (name, fn) => { try { await fn(); } catch (e) { console.log(name, "ERR", String(e).split("\n")[0].slice(0, 200)); } };
await page.goto("http://127.0.0.1:6069/?preview=1", { waitUntil: "domcontentloaded" });
await page.waitForTimeout(2500);
await run("identity", async () => {
  await page.evaluate(() => { location.hash = "learner"; });
  await page.waitForTimeout(1200);
  await page.getByText("Anonym", { exact: true }).first().click();
  await page.getByRole("button", { name: "Weiter" }).first().click();
  await page.waitForTimeout(1500);
  for (let i = 0; i < 4 && (await page.getByRole("dialog").count()) > 0; i++) {
    await page.getByRole("dialog").getByRole("button").last().click();
    await page.waitForTimeout(1500);
  }
  await snap("signed-in");
});
await run("quiz", async () => {
  await page.evaluate((q) => { location.hash = q; }, quiz);
  await page.waitForTimeout(1500);
  await page.getByText(challenge, { exact: true }).first().click();
  await snap("quiz");
  await page.getByRole("button", { name: /Starten/ }).first().click();
  await page.waitForTimeout(2500);
  await snap("after-start");
  await page.waitForSelector('[data-card="run"]', { timeout: 60000 });
  await snap("run-1");
});
const steps = page.locator('[data-card="run"] .course-step');
const count = await steps.count();
console.log("tasks", count);
for (let t = 0; t < count; t++) await run(`task${t}`, async () => {
  await steps.nth(t).click();
  await page.waitForTimeout(800);
  if (only === "answer") {
    for (const select of await page.locator('[data-card="task"] select.course-select').all()) { const options = await select.locator("option").count(); if (options > 1) await select.selectOption({ index: 1 }).catch(() => {}); }
  }
  await snap(`task-${t + 1}`, true);
});
await run("submit", async () => {
  await page.getByRole("button", { name: /abgeben|Quiz abgeben/i }).first().click();
  await page.waitForTimeout(700);
  await snap("confirm");
  await page.getByRole("alertdialog").getByRole("button", { name: /abgeben/i }).click();
  await page.waitForSelector('[data-card="results"]', { timeout: 60000 });
  await snap("results", true);
});
for (const h of ["board", "badges"]) await run(h, async () => { await page.evaluate((x) => { location.hash = x; }, h); await page.waitForTimeout(1500); await snap(h, true); });
await browser.close();
