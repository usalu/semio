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
import { judge } from "./📏️seams.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../..");
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(`${join(root, "node_modules")}/`);
const MOBILE = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
export const geometry = cases.geometry;
export const judged = { ...cases.geometry, judge: judge.toString() };
export const base = () => process.env.IDIOM_BASE ?? geometry.base;
export const launch = () => require("playwright-core").chromium.launch({ channel: "chromium", headless: process.env.IDIOM_HEADED !== "1" });

const select = (all, env) => { const only = process.env[env]?.split(","); return only ? all.filter((one) => only.includes(typeof one === "string" ? one : one.name)) : all; };
export const viewports = () => select(geometry.viewports, "IDIOM_VIEWPORTS");
export const schemes = () => select(geometry.schemes, "IDIOM_SCHEMES");
export const screens = () => process.env.IDIOM_SCREENS?.split(",") ?? geometry.screens;

async function open(browser, vp, scheme, introduced, storageState) {
  const context = await browser.newContext({ storageState, viewport: { width: vp.width, height: vp.height }, hasTouch: vp.class !== "desktop", isMobile: vp.class === "phone", userAgent: vp.class === "phone" ? MOBILE : undefined, locale: geometry.locale, colorScheme: scheme });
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
    await page.evaluate(() => document.fonts.ready);
    const now = await page.evaluate((cells) => [...document.querySelectorAll(`${cells},[data-slot^="scroll-area"]`)].slice(0, 600).map((e) => { const r = e.getBoundingClientRect(); return `${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.width)},${Math.round(r.height)},${e.scrollTop}`; }).join("|"), geometry.cells);
    if (now === last && round > 3) return;
    last = now;
  }
}

let learner;
const word = (source) => new RegExp(source);

async function signedIn(browser) {
  const { play } = geometry;
  const { context, page } = await open(browser, geometry.viewports.find((vp) => vp.class === "desktop"), "light", true);
  await page.waitForSelector("[data-course-grid], #course-main");
  await page.evaluate((hash) => { location.hash = hash; }, play.profile);
  await page.getByText(word(play.anonymous)).first().click();
  await page.getByRole("button", { name: word(play.next) }).first().click();
  for (let round = 0; round < 4; round += 1) { await page.waitForTimeout(1500); if (!(await page.getByRole("dialog").count())) break; await page.getByRole("dialog").getByRole("button").last().click(); }
  await page.evaluate((hash) => { location.hash = hash; }, play.quiz);
  await page.getByText(word(play.challenge)).first().click();
  await page.getByRole("button", { name: word(play.start) }).first().click();
  await page.waitForSelector(play.run);
  await page.getByRole("button", { name: word(play.submit) }).first().click();
  await page.getByRole("alertdialog").getByRole("button", { name: word(play.submit) }).click();
  await page.waitForSelector(play.results);
  const state = await context.storageState();
  await context.close();
  return state;
}

/** 🎮️ The storage of a learner who signed in anonymously and played one quiz (the first call plays it, every later call reuses it), so that the profile, the leaderboard and the badges are measured with their own rows. */
export const played = (browser) => (learner ??= signedIn(browser));

/** 📏️ Audits the page as it stands: the rules in the page, the twin read of every cell through Playwright's boundingBox (re-read twice after the layout settled when they differ), and axe-core. */
async function audited(page, vp, scheme, name) {
  const take = async () => {
    const result = await page.evaluate(audit, judged);
    const twin = [], read = new Map();
    for (const cell of result.cells) {
      const box = await page.locator(`[${geometry.scroll.tag}="${cell.i}"]`).first().boundingBox();
      read.set(cell.i, box);
      if (!box || [box.x - cell.x, box.y - cell.y, box.width - cell.w, box.height - cell.h].some((d) => Math.abs(d) > geometry.tolerance.boundingBox)) twin.push(`cell ${cell.i}: ours ${Math.round(cell.x)},${Math.round(cell.y)} ${Math.round(cell.w)}x${Math.round(cell.h)}, boundingBox ${box ? `${Math.round(box.x)},${Math.round(box.y)} ${Math.round(box.width)}x${Math.round(box.height)}` : "none"}`);
    }
    const seen = judge(result.drawn.flatMap((one) => { const box = read.get(one.i); return box ? [{ ...one, x: box.x, y: box.y, w: box.width, h: box.height }] : []; }), result.pad, geometry.seams.flush, geometry.seams.double, geometry.tolerance.seam);
    if (seen.float.length !== result.floatCount) twin.push(`float: ours ${result.floatCount}, boundingBox ${seen.float.length}`);
    if (seen.double.length !== result.doubleCount) twin.push(`double: ours ${result.doubleCount}, boundingBox ${seen.double.length}`);
    return { result, twin };
  };
  let taken = await take();
  for (let again = 0; again < 2 && taken.twin.length; again += 1) { await settle(page); taken = await take(); }
  const { cells, drawn, ...rest } = taken.result;
  return { viewport: vp.name, scheme, screen: name, ...rest, cellCount: cells.length, boundingBoxMismatch: taken.twin, axe: await axeJudgement(page) };
}

/** 🏃️ Audits every screen of one viewport and scheme; one entry per screen. */
export async function measure(browser, vp, scheme, list = screens()) {
  const { context, page } = await open(browser, vp, scheme, true, await played(browser));
  await page.waitForSelector("[data-course-grid], #course-main");
  const found = [];
  const visits = [...list.map((screen) => ({ screen, name: screen || "overview" })), ...(process.env.IDIOM_SCREENS ? [] : geometry.states.map((state) => ({ ...state })))];
  for (const visit of visits) {
    const { screen } = visit;
    await page.evaluate((hash) => { location.hash = hash; }, screen);
    await settle(page);
    const clicks = [].concat(visit.click ?? []);
    let opened = true;
    for (const selector of clicks) { const target = page.locator(selector).first(); if (!(await target.count())) { opened = false; break; } await target.click(); await page.waitForTimeout(800); }
    if (!opened) { for (let n = 0; n < clicks.length; n += 1) await page.keyboard.press("Escape"); continue; }
    found.push(await audited(page, vp, scheme, visit.name));
    for (let n = 0; n < clicks.length; n += 1) { await page.keyboard.press("Escape"); await page.waitForTimeout(300); }
  }
  if (!process.env.IDIOM_SCREENS) found.push(...(await journeys(page, vp, scheme)));
  await context.close();
  return found;
}

/** 🎮️ Plays each quiz of `geometry.journeys` at the easy level and audits every task as it shows, the confirmation of the submit and the results: the task kinds of the course (classification, sorting, matching) in every state a learner meets them. */
async function journeys(page, vp, scheme) {
  const { select, play, journeys: plan } = geometry;
  const found = [];
  for (const quiz of plan.quizzes) {
    await page.evaluate((hash) => { location.hash = hash; }, quiz);
    await settle(page);
    const level = page.getByText(word(select.level)).first();
    if (!(await level.count())) continue;
    await level.click();
    await page.getByRole("button", { name: word(select.start) }).first().click();
    await page.waitForSelector(play.run);
    for (let task = 1; task <= plan.tasks; task += 1) {
      await settle(page);
      found.push(await audited(page, vp, scheme, `${quiz}-task-${task}`));
      const next = page.getByRole("button", { name: word(select.next) }).first();
      if (!(await next.count()) || (await next.isDisabled())) break;
      await next.click();
    }
    await page.getByRole("button", { name: word(play.submit) }).first().click();
    await page.getByRole("alertdialog").waitFor();
    await page.waitForTimeout(800);
    found.push(await audited(page, vp, scheme, `${quiz}-confirm`));
    await page.getByRole("alertdialog").getByRole("button", { name: word(play.submit) }).click();
    await page.waitForSelector(play.results);
    await settle(page);
    found.push(await audited(page, vp, scheme, `${quiz}-results`));
  }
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
export const counts = (entry) => ["radius", "shadow", "gap", "inset", "frame", "float", "double", "track", "target", "scroll", "overlay", "contrast"].filter((rule) => entry[`${rule}Count`] > 0).map((rule) => `${rule} ${entry[`${rule}Count`]}`).concat(entry.boundingBoxMismatch?.length ? [`boundingBox ${entry.boundingBoxMismatch.length}`] : []).join(", ");

const frame = (page, limit) => Promise.race([page.evaluate(() => new Promise((done) => { const start = performance.now(); requestAnimationFrame(() => done(performance.now() - start)); })), new Promise((done) => setTimeout(() => done(Infinity), limit))]);

/** 🎛️ Plays the heating quiz at the easy challenge and chooses every option of every matching select with `mode` (`select`: Playwright's `selectOption`, `keyboard`: focus and arrow key, `mouse`: click the select, arrow key, Enter), then submits it. Returns how many selects were chosen, the slowest action and frame in ms (`Infinity` for a frame that never came, a frozen page) and whether the results show with a score. */
export async function matchingSelects(browser, vp, mode) {
  const { select, play } = geometry;
  const { context, page } = await open(browser, vp, "light", true, await played(browser));
  await page.waitForSelector("[data-course-grid], #course-main");
  await page.evaluate((hash) => { location.hash = hash; }, select.quiz);
  await page.getByText(word(select.level)).first().click();
  await page.getByRole("button", { name: word(select.start) }).first().click();
  await page.waitForSelector(play.run);
  const selects = page.locator(`${play.run} select`);
  let chosen = 0, slowestAction = 0, slowestFrame = 0;
  for (let task = 0; task < select.tasks; task += 1) {
    await page.waitForTimeout(3500);
    for (let pass = 0; pass < select.passes; pass += 1) for (let at = 0; at < await selects.count(); at += 1) {
      const one = selects.nth(at);
      const free = (await one.locator("option:not([disabled])").evaluateAll((options) => options.map((option) => option.value))).find((value) => value !== "");
      if (free === undefined || (await one.inputValue()) !== "") continue;
      const began = Date.now();
      if (mode === "select") await one.selectOption(free);
      else if (mode === "keyboard") { await one.focus(); await page.keyboard.press("ArrowDown"); }
      else { await one.click(); await page.keyboard.press("ArrowDown"); await page.keyboard.press("Enter"); }
      slowestAction = Math.max(slowestAction, Date.now() - began);
      slowestFrame = Math.max(slowestFrame, await frame(page, select.frameMs));
      chosen += 1;
      if (!Number.isFinite(slowestFrame)) { await context.close(); return { chosen, slowestAction, slowestFrame, scored: false }; }
    }
    const next = page.getByRole("button", { name: word(select.next) }).first();
    if (!(await next.count()) || (await next.isDisabled()) || (await next.getAttribute("aria-disabled")) === "true") break;
    await next.click();
  }
  await page.getByRole("button", { name: word(play.submit) }).first().click();
  await page.getByRole("alertdialog").getByRole("button", { name: word(play.submit) }).click();
  await page.waitForSelector(play.results);
  const scored = /\d+[,.]?\d*\s?%/.test(await page.locator(play.results).first().innerText());
  await context.close();
  return { chosen, slowestAction, slowestFrame, scored };
}
