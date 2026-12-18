/** 🏃️ Runs the browser side of the Semio idiom acceptance test against the dev page (the proctor's shared server, never started here): per viewport and scheme every screen of the course is audited, the cells are re-measured with Playwright's `boundingBox` and the text contrast is re-judged by axe-core, and the introduction is walked step by step. The test (`🌐️browser.test.ts`) asserts the result, `ticket/ui/idiom-audit.mjs` prints it.
 *
 * @see ./📐️audit.mjs
 * @see https://playwright.dev/docs/api/class-locator#locator-bounding-box
 * @see https://github.com/dequelabs/axe-core
 */

import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import cases from "./🧬️idiom.cases.json" with { type: "json" };
import { audit } from "./📐️audit.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${join(root, "node_modules")}/`);
const MOBILE = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
export const geometry = cases.geometry;
export const base = () => process.env.IDIOM_BASE ?? geometry.base;
export const launch = () => require("playwright-core").chromium.launch({ channel: "chromium" });

const select = (all, env) => { const only = process.env[env]?.split(","); return only ? all.filter((one) => only.includes(typeof one === "string" ? one : one.name)) : all; };
export const viewports = () => select(geometry.viewports, "IDIOM_VIEWPORTS");
export const schemes = () => select(geometry.schemes, "IDIOM_SCHEMES");
export const screens = () => process.env.IDIOM_SCREENS?.split(",") ?? geometry.screens;

async function open(browser, vp, scheme, introduced) {
  const context = await browser.newContext({ viewport: { width: vp.width, height: vp.height }, hasTouch: vp.class !== "desktop", isMobile: vp.class === "phone", userAgent: vp.class === "phone" ? MOBILE : undefined, locale: geometry.locale, colorScheme: scheme });
  context.setDefaultTimeout(150000);
  if (introduced) await context.addInitScript(([key]) => localStorage.setItem(key, "true"), [geometry.introducedKey]);
  const page = await context.newPage();
  await page.goto(base(), { waitUntil: "domcontentloaded" });
  return { context, page };
}

async function axeJudgement(page) {
  let path;
  try { path = require.resolve("axe-core/axe.min.js"); } catch { return null; }
  await page.addScriptTag({ path });
  return page.evaluate(async () => {
    const run = await window.axe.run(document, { runOnly: { type: "rule", values: ["color-contrast"] }, resultTypes: ["violations", "passes"] });
    const state = (nodes) => nodes.map((node) => document.querySelector(node.target[0])?.getAttribute("data-idiom-contrast") ?? null);
    const failed = state(run.violations.flatMap((rule) => rule.nodes)), passed = state(run.passes.flatMap((rule) => rule.nodes));
    return { axeFailOursPass: failed.filter((one) => one === "pass").length, axePassOursFail: passed.filter((one) => one === "fail").length, axeFail: failed.length, judged: failed.filter(Boolean).length + passed.filter(Boolean).length };
  });
}

async function settle(page) {
  let last = "";
  for (let round = 0; round < 40; round += 1) {
    await page.waitForTimeout(250);
    const now = await page.evaluate((cells) => [...document.querySelectorAll(`${cells},[data-slot^="scroll-area"]`)].slice(0, 80).map((e) => { const r = e.getBoundingClientRect(); return `${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.width)},${Math.round(r.height)},${e.scrollTop}`; }).join("|"), geometry.cells);
    if (now === last && round > 3) return;
    last = now;
  }
}

/** 🏃️ Audits every screen of one viewport and scheme; one entry per screen. */
export async function measure(browser, vp, scheme, list = screens()) {
  const { context, page } = await open(browser, vp, scheme, true);
  await page.waitForSelector("[data-course-grid], #course-main");
  const found = [];
  for (const screen of list) {
    await page.evaluate((hash) => { location.hash = hash; }, screen);
    await settle(page);
    const result = await page.evaluate(audit, geometry);
    const twin = [];
    for (const cell of result.cells) {
      const box = await page.locator(`[${geometry.scroll.tag}="${cell.i}"]`).first().boundingBox();
      if (!box || [box.x - cell.x, box.y - cell.y, box.width - cell.w, box.height - cell.h].some((d) => Math.abs(d) > geometry.tolerance.boundingBox)) twin.push(`cell ${cell.i}: ours ${Math.round(cell.x)},${Math.round(cell.y)} ${Math.round(cell.w)}x${Math.round(cell.h)}, boundingBox ${box ? `${Math.round(box.x)},${Math.round(box.y)} ${Math.round(box.width)}x${Math.round(box.height)}` : "none"}`);
    }
    const { cells, ...rest } = result;
    found.push({ viewport: vp.name, scheme, screen: screen || "overview", ...rest, cellCount: cells.length, boundingBoxMismatch: twin, axe: await axeJudgement(page) });
  }
  await context.close();
  return found;
}

const area = (a, b) => Math.max(0, Math.min(a.right, b.right) - Math.max(a.left, b.left)) * Math.max(0, Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top));

/** 🏃️ Walks the introduction of a fresh learner; one entry per step with the overlap (px squared) of the callout and its target. */
export async function introduction(browser, vp, scheme) {
  const { context, page } = await open(browser, vp, scheme, false);
  const { callout, target, next, steps } = geometry.intro;
  const found = [];
  const shown = await page.waitForSelector(callout, { timeout: 90000 }).catch(() => null);
  for (let step = 1; shown && step <= steps; step += 1) {
    await page.waitForTimeout(1500);
    const read = await page.evaluate(([c, t]) => {
      const rect = (e) => { const r = e.getBoundingClientRect(); return { left: r.left, top: r.top, right: r.right, bottom: r.bottom, width: r.width, height: r.height }; };
      const box = [...document.querySelectorAll(c)].find((e) => e.getBoundingClientRect().width > 0);
      return box ? { box: rect(box), targets: [...document.querySelectorAll(t)].filter((e) => !box.contains(e) && !e.contains(box) && e.getBoundingClientRect().width > 0).map(rect) } : null;
    }, [callout, target]);
    if (!read) break;
    found.push({ viewport: vp.name, scheme, step, overlap: Math.round(Math.max(0, ...read.targets.map((one) => area(read.box, one)))), targets: read.targets.length });
    const button = page.locator(callout).first().locator("button").filter({ hasText: new RegExp(next) }).first();
    if (!(await button.count())) break;
    await button.click();
  }
  await context.close();
  return found;
}

/** 📋️ The counts of one result, as `rule N` words, empty when the screen is clean. */
export const counts = (entry) => ["radius", "shadow", "gap", "target", "scroll", "overlay", "contrast"].filter((rule) => entry[`${rule}Count`] > 0).map((rule) => `${rule} ${entry[`${rule}Count`]}`).concat(entry.boundingBoxMismatch?.length ? [`boundingBox ${entry.boundingBoxMismatch.length}`] : []).join(", ");
