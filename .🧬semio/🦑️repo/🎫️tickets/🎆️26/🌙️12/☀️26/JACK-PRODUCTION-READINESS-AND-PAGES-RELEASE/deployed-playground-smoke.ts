import assert from "node:assert/strict";
import { chromium } from "playwright";
import fixture from "./cancel-refocus.json";

const origin = "https://jack.semio-tech.com";
const expected = "605681ad7aeaa06e";
const browser = await chromium.launch({ headless: true });
try {
  const context = await browser.newContext({ locale: "en-US" });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.addInitScript(() => localStorage.setItem("jack.try.language", "en"));
  const manifest = await context.request.get(origin + "/semio-site.json", { timeout: 15000 });
  assert.equal(manifest.status(), 200);
  assert.equal((await manifest.json()).site, expected);
  await page.goto(origin + "/try/", { waitUntil: "domcontentloaded", timeout: 30000 });
  const query = page.locator("#query");
  const run = page.locator("#run:enabled");
  await run.waitFor({ timeout: 30000 });
  const execute = async (text: string, column: string) => {
    await query.fill(text);
    await run.click({ timeout: 10000 });
    await page.getByRole("columnheader", { name: column, exact: true }).waitFor({ timeout: 15000 });
  };
  await execute("RETURN 7 AS smoke_value", "smoke_value");
  console.log("The deployed worker returned a typed result.");

  await query.fill(fixture.longQuery);
  await query.evaluate((node: HTMLTextAreaElement) => node.setSelectionRange(3, 9, "backward"));
  await page.evaluate(() => {
    document.querySelector<HTMLButtonElement>("#run")!.click();
    document.querySelector<HTMLButtonElement>("#cancel")!.focus();
  });
  assert.equal(await page.locator("#cancel").evaluate(node => document.activeElement === node), true);
  await page.keyboard.press("Enter");
  await page.locator('[data-i18n="cancelled"]').first().waitFor({ state: "attached", timeout: 10000 });
  assert.equal(await query.evaluate(node => document.activeElement === node), true);
  assert.deepEqual(await query.evaluate((node: HTMLTextAreaElement) => [
    node.selectionStart, node.selectionEnd, node.selectionDirection,
  ]), [3, 9, "backward"]);
  await execute(fixture.nextQuery, fixture.column);
  console.log("Keyboard cancellation retained editor selection and the worker accepted another query.");

  await page.waitForFunction(() => Boolean(navigator.serviceWorker.controller), undefined, { timeout: 20000 });
  await context.setOffline(true);
  await page.reload({ waitUntil: "domcontentloaded", timeout: 15000 });
  await run.waitFor({ timeout: 15000 });
  await execute("RETURN 9 AS offline_value", "offline_value");
  assert.deepEqual(errors, []);
  console.log("The deployed service worker reloaded the playground offline and executed another query.");
} finally {
  await browser.close();
}
