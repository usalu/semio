/** 🤲️ One browser, three checks: a click on `+` right after the first row (geometry job running) and a later one, a reload after a stock deletion with every frame watched for the unchanged demo, and a first visit in German. usage: SOURCING_URL=… LABEL=name bun settle-probe-dec28.ts */
import { chromium, launch, shot, faults, URL_ } from "./probe-kit-dec26.ts";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "playwright";

await mkdir(join(import.meta.dir, "🗑️generated", "fixes"), { recursive: true });
const label = process.env.LABEL ?? "settle";
const browser = await chromium.launch();
const watch = () => {
  const seen: { t: number; summary: string; rows: number }[] = [];
  (window as unknown as { __seen: unknown }).__seen = seen;
  let last = "";
  const look = () => {
    const rows = document.querySelectorAll("tbody tr[data-row-id]").length;
    const summary = rows ? (document.body.innerText.match(/\d+ (of|von) \d+ [A-Za-zäöü]+/u)?.[0] ?? "") : "";
    const now = `${rows}|${summary}`;
    if (rows && now !== last) seen.push({ t: Math.round(performance.now()), summary, rows }), (last = now);
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
};
const open = async (page: Page) => {
  const started = Date.now();
  await page.goto(URL_, { waitUntil: "commit", timeout: 60_000 });
  await page.locator("tbody tr[data-row-id]").first().waitFor({ state: "visible", timeout: 120_000 });
  return Date.now() - started;
};
const answer = async (page: Page, row: number) => {
  const button = page.locator('button[aria-label^="Increase Curated"], button[aria-label^="Erhöhen Kuratiert"]').nth(row);
  await button.waitFor({ state: "visible" });
  await page.evaluate((row) => {
    const state = window as unknown as { __click: number; __answered: number };
    state.__click = state.__answered = 0;
    const input = () => document.querySelectorAll("tbody tr[data-row-id]")[row]?.querySelector("input") as HTMLInputElement | null;
    const before = input()?.value;
    document.addEventListener("pointerdown", () => { state.__click = performance.now(); }, { capture: true, once: true });
    const look = () => { if (state.__click && input()?.value !== before) state.__answered = performance.now(); else requestAnimationFrame(look); };
    requestAnimationFrame(look);
  }, row);
  await button.click();
  await page.waitForFunction(() => (window as unknown as { __answered: number }).__answered > 0, undefined, { timeout: 30_000 });
  return page.evaluate(() => { const state = window as unknown as { __click: number; __answered: number }; return Math.round(state.__answered - state.__click); });
};

const { page, context } = await launch({ locale: "en-GB", width: 1600, height: 1000 }, browser);
await context.addInitScript(watch);
console.log(label, "first row ms", await open(page));
const running = await page.getByRole("button", { name: /cancel|abbrechen/iu }).count();
console.log(label, "first click ms", await answer(page, 0), "cancel controls at click", running);
console.log(label, "second click ms", await answer(page, 1));
await page.waitForTimeout(12_000);
console.log(label, "late click ms", await answer(page, 2));
await page.getByRole("button", { name: /^(Skip|Überspringen)/u }).first().click({ timeout: 1500 }).catch(() => undefined);
await page.getByRole("button", { name: /^(More for|Mehr zu) /u }).first().click();
await page.getByRole("menuitem", { name: /Delete from stock|Aus dem Bestand/u }).click();
await page.waitForFunction(() => /\b29 (of|von) 29\b/u.test(document.body.innerText), undefined, { timeout: 60_000 });
await page.waitForTimeout(6_000);
for (let visit = 1; visit <= 2; visit++) {
  const ms = await open(page);
  await page.waitForTimeout(5_000);
  console.log(label, "reload", visit, "first row ms", ms, "frames", JSON.stringify(await page.evaluate(() => (window as unknown as { __seen: unknown }).__seen)));
}
await shot(page, `${label}-reload`);
await context.close();

const german = await launch({ locale: "de-CH", width: 1600, height: 1000 }, browser);
await german.context.addInitScript(watch);
console.log(label, "de first row ms", await open(german.page));
console.log(label, "de first click ms", await answer(german.page, 0));
await german.page.waitForTimeout(8_000);
console.log(label, "de frames", JSON.stringify(await german.page.evaluate(() => (window as unknown as { __seen: unknown }).__seen)));
await shot(german.page, `${label}-de`);
console.log(label, "faults", JSON.stringify(faults));
await browser.close();
