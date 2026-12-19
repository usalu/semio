/** 🎮 WP-D idiom play: node wp-d2-play.mjs <WxH> <light|dark> <quiz> <challenge> [de|en] → signs in anonymously, plays the quiz to results and shoots quiz, run, tasks, confirm, results, board, badges into 🗑️generated/wp-d2 */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = join(dirname(fileURLToPath(import.meta.url)), "../../ui");
const T = join(here, "..");
const root = join(here, "../../../../../../../..");
const out = dirname(fileURLToPath(import.meta.url));
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium } = createRequire(join(root, "node_modules") + "/")("playwright-core");
const UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
const [vp = "375x812", scheme = "light", quiz = "physics", challenge = "Mittel", lang = "de"] = process.argv.slice(2);
const [width, height] = vp.split("x").map(Number);
const phone = width < 768;
const de = lang === "de";
const tag = `${vp}-${scheme}-${lang}-${quiz}-${challenge}`;
const browser = await chromium.launch({ channel: "chromium" });
const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: process.env.CLIP ? 2 : 1, hasTouch: width < 1200, isMobile: phone, userAgent: phone ? UA : undefined, locale: de ? "de-DE" : "en-US", colorScheme: scheme });
context.setDefaultTimeout(30000);
const page = await context.newPage();
await page.addInitScript(() => window.localStorage?.setItem("semio.course.architecture.introduced", "true"));
page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 200)));
const snap = async (name, full = false) => { await page.waitForTimeout(900); if (process.env.NUDGE) { await page.evaluate(() => window.dispatchEvent(new Event("resize"))); await page.waitForTimeout(600); } await page.screenshot({ path: join(out, `${tag}-${name}.png`), fullPage: full }); };
const run = async (name, fn) => { try { await fn(); } catch (e) { console.log(name, "ERR", String(e).split("\n")[0].slice(0, 200)); } };
await page.goto("http://127.0.0.1:6061/", { waitUntil: "domcontentloaded" });
await page.waitForTimeout(2500);
if (!de && !phone) await run("en", async () => { await page.getByText("EN", { exact: true }).first().click(); await page.waitForTimeout(800); });
await run("identity", async () => {
  await page.evaluate(() => { location.hash = "learner"; });
  await page.waitForTimeout(1200);
  await page.getByText(/^(Anonym|Anonymous)$/).first().click();
  await page.getByRole("button", { name: /^(Weiter|Next|Continue)/ }).first().click();
  await page.waitForTimeout(1500);
  for (let i = 0; i < 4 && (await page.getByRole("dialog").count()) > 0; i++) { await page.getByRole("dialog").getByRole("button").last().click(); await page.waitForTimeout(1500); }
});
await run("quiz", async () => {
  await page.evaluate((q) => { location.hash = q; }, quiz);
  await page.waitForTimeout(1500);
  const LEVEL = { Easy: /^(Leicht|Easy)$/, Medium: /^(Mittel|Medium)$/, Hard: /^(Schwer|Hard)$/, Expert: /^(Experte|Expert)$/ };
  await page.getByText(LEVEL[challenge] ?? challenge, { exact: !LEVEL[challenge] }).first().click();
  await snap("quiz");
  await page.getByRole("button", { name: /Starten|Start/ }).first().click();
  await page.waitForSelector('[data-card="run"]', { timeout: 90000 });
  await snap("run-1");
});
if (process.env.PROBE) console.log(await page.evaluate(process.env.PROBE));
if (process.env.CLIP) { const [x, y, w, h] = process.env.CLIP.split(",").map(Number); await page.screenshot({ path: "/private/tmp/claude-501/s/742790127951/scratchpad/crop.png", clip: { x, y, width: w, height: h } }); }
if (process.env.STOP === "run") { await browser.close(); process.exit(0); }
const steps = page.locator('[data-card="run"] [data-run-step], [data-card="run"] .course-step');
const count = await steps.count();
console.log("tasks", count);
for (let t = 0; t < count; t++) await run(`task${t}`, async () => {
  await steps.nth(t).click();
  await page.waitForTimeout(800);
  for (const select of await page.locator('[data-card="task"] select').all()) { const options = await select.locator("option").count(); if (options > 1) await select.selectOption({ index: 1 }).catch(() => {}); }
  await snap(`task-${t + 1}`);
});
await run("submit", async () => {
  await page.getByRole("button", { name: /abgeben|submit/i }).first().click();
  await page.waitForTimeout(700);
  await snap("confirm");
  await page.getByRole("alertdialog").getByRole("button", { name: /abgeben|submit/i }).click();
  await page.waitForSelector('[data-card="results"]', { timeout: 60000 });
  await snap("results");
  await snap("results-full", true);
});
for (const h of ["board", "badges", "learner", "prefs", ""]) await run(h, async () => { await page.evaluate((x) => { location.hash = x; }, h); await page.waitForTimeout(1500); await snap(h || "overview"); });
if (process.env.PROBE_END) console.log(JSON.stringify(await page.evaluate(process.env.PROBE_END), null, 1));
if (process.env.PROBE_END) console.log(JSON.stringify(await page.evaluate(process.env.PROBE_END), null, 1));
await browser.close();
