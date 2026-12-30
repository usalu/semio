/** 🖐️ Commands given right after the first row, while the geometry job runs: two quick `+` clicks on different rows, typing in the search, undo; then five first clicks in English and in German. usage: SOURCING_URL=… LABEL=name bun settle-commands-dec28.ts */
import { chromium, launch, faults, URL_ } from "./probe-kit-dec26.ts";
import type { Page } from "playwright";

const label = process.env.LABEL ?? "commands";
const browser = await chromium.launch();
const plus = 'button[aria-label^="Increase Curated"], button[aria-label^="Erhöhen Kuratiert"]';
const open = async (locale: string) => {
  const { page, context } = await launch({ locale, width: 1600, height: 1000 }, browser);
  await page.goto(URL_, { waitUntil: "commit", timeout: 60_000 });
  await page.locator(plus).first().waitFor({ state: "visible", timeout: 120_000 });
  return { page, context };
};
const values = (page: Page) => page.evaluate(() => [...document.querySelectorAll("tbody tr[data-row-id]")].slice(0, 2).map((row) => (row.querySelector("input") as HTMLInputElement | null)?.value));
const since = async (page: Page, check: () => Promise<boolean>, started: number) => {
  while (!(await check())) {
    if (Date.now() - started > 30_000) return -1;
    await page.waitForTimeout(20);
  }
  return Date.now() - started;
};

{
  const { page, context } = await open("en-GB");
  const before = await values(page);
  let started = Date.now();
  await page.locator(plus).nth(0).click();
  await page.locator(plus).nth(1).click();
  console.log(label, "two quick clicks on two rows ms", await since(page, async () => (await values(page)).every((value, row) => value !== before[row]), started), JSON.stringify(await values(page)));
  started = Date.now();
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press("ControlOrMeta+z");
  console.log(label, "undo ms", await since(page, async () => (await values(page))[1] === before[1], started), JSON.stringify(await values(page)));
  await context.close();
}
{
  const { page, context } = await open("en-GB");
  const rows = () => page.locator("tbody tr[data-row-id]").count();
  const all = await rows();
  const search = page.locator('input[type="search"], input[placeholder*="Search"], [role="searchbox"]').first();
  const started = Date.now();
  await search.pressSequentially("brick", { delay: 40 });
  console.log(label, "search rows changed ms", await since(page, async () => (await rows()) !== all, started), "rows", all, "->", await rows(), "text", await search.inputValue());
  await context.close();
}
for (const locale of ["en-GB", "de-CH"]) {
  const times: number[] = [];
  for (let run = 0; run < 5; run++) {
    const { page, context } = await open(locale);
    const before = await values(page);
    const started = Date.now();
    await page.locator(plus).first().click();
    times.push(await since(page, async () => (await values(page))[0] !== before[0], started));
    await context.close();
  }
  console.log(label, locale, "first click ms", JSON.stringify(times), "median", [...times].sort((left, right) => left - right)[2]);
}
console.log(label, "faults", JSON.stringify(faults));
await browser.close();
