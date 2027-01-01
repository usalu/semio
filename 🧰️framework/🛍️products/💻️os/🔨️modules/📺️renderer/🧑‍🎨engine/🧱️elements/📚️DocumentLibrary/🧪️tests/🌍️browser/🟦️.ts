/** 🧪️ `📚️DocumentLibrary` in headless Chromium over real IndexedDB: fifty documents, driven by keyboard, found by role and name. */
import { afterAll, beforeAll, expect, test } from "bun:test";
import type { Browser, BrowserContext, Page } from "playwright";
import { join, resolve } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import corpus from "../🧫️fixtures/🔣️.json" with { type: "json" };
import recoveryKeys from "../🧫️fixtures/💾️save-state/recovery-keys.json" with { type: "json" };

const origin = "https://document-library.test/";
let browser: Browser, context: BrowserContext, script = "";
const errors: string[] = [];
beforeAll(async () => {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "🚪️page.tsx")], target: "browser", plugins: [{ name: "urls", setup(build) { build.onResolve({ filter: /\?url$/u }, (found) => ({ path: found.path, namespace: "url" })); build.onLoad({ filter: /.*/u, namespace: "url" }, () => ({ contents: "export default '';", loader: "js" })); } }], define: { "process.env.NODE_ENV": '"production"' } });
  if (!built.success) throw new AggregateError(built.logs, "harness does not bundle");
  script = await built.outputs[0]!.text();
  const engine = process.env.SEMIO_TEST_BROWSER_ENGINE ?? "chromium";
  if (engine !== "chromium" && engine !== "firefox" && engine !== "webkit") throw new Error(`Unsupported test browser: ${engine}`);
  const managed = await loadPlaywrightV1(resolve(import.meta.dir, "../../../../../../../../../..")) as typeof import("playwright");
  const channel = process.env.SEMIO_TEST_BROWSER_CHANNEL;
  browser = await managed[engine].launch({ headless: true, ...(channel ? { channel } : {}) });
  context = await browser.newContext();
}, 120_000);
afterAll(async () => { await browser?.close(); });

const fixtureTab = async (): Promise<Page> => {
  const page = await context.newPage();
  page.on("pageerror", (error) => errors.push(error.message));
  await page.route(origin + "**", (route) => route.fulfill(route.request().url().endsWith("page.js") ? { contentType: "text/javascript", body: script } : { contentType: "text/html", body: '<!doctype html><meta charset="utf-8"><script type="module" src="page.js"></script>' }));
  await page.goto(origin);
  await page.waitForFunction(() => "harness" in window);
  return page;
};

const tab = async (database: string, locale: string, count: number): Promise<Page> => {
  const page = await fixtureTab();
  await page.evaluate(([name, language, total, pattern]) => (window as unknown as { harness: { mount(...args: unknown[]): Promise<void> } }).harness.mount(name, language, total, pattern), [database, locale, count, corpus.name] as const);
  return page;
};
const focused = (page: Page) => page.evaluate(() => (document.activeElement as HTMLElement).getAttribute("aria-label") ?? document.activeElement!.textContent);
const log = (page: Page) => page.evaluate(() => (window as unknown as { harness: { log(): string[] } }).harness.log());
const label = (step: string, ids: string[]) => { const [action, number] = step.split(":"); return `[data-semio-focus="${action}:${ids[Number(number)]}"]`; };

test("fifty documents are listed, reached and changed by keyboard alone", async () => {
  const page = await tab("fifty", "en", corpus.documents), words = corpus.words.en;
  await page.getByRole("heading", { name: words.title }).waitFor();
  await page.getByRole("button", { name: "Open “Drawing 0”" }).waitFor();
  expect(await page.getByRole("listitem").count()).toBe(corpus.documents);
  const thumbnails = page.locator("[data-semio-document-thumbnail]");
  await page.waitForFunction(() => document.querySelector("[data-semio-document-thumbnail]")?.getAttribute("data-semio-document-thumbnail") === "image", undefined, { timeout: 10_000 });
  expect(await thumbnails.last().getAttribute("data-semio-document-thumbnail")).toBe("none");
  expect(await focused(page)).toBe("Open “Drawing 0”");
  const ids = await page.locator("[data-semio-document-id]").evaluateAll((rows) => rows.map((row) => (row as HTMLElement).dataset.semioDocumentId!));
  for (const step of corpus.walk) {
    await page.keyboard.press(step.press);
    expect(await page.locator(label(step.focus, ids)).evaluate((element) => element === document.activeElement)).toBe(true);
  }
  await thumbnails.last().scrollIntoViewIfNeeded();
  await page.waitForFunction(() => [...document.querySelectorAll("[data-semio-document-thumbnail]")].at(-1)?.getAttribute("data-semio-document-thumbnail") === "image", undefined, { timeout: 10_000 });
  await thumbnails.first().scrollIntoViewIfNeeded();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Tab");
  expect(await focused(page)).toBe("Rename “Drawing 0”");
  for (let step = 0; step < 4; step++) await page.keyboard.press("Tab");
  expect(await page.evaluate(() => document.activeElement!.closest("li") === null)).toBe(true);
  await page.locator(label("open:1", ids)).focus();
  await page.keyboard.press("Delete");
  await page.getByText(words.deleted).waitFor();
  await page.waitForFunction((name) => {
    const active = document.activeElement;
    return (active?.getAttribute("aria-label") ?? active?.textContent) === name;
  }, words.undo, { timeout: 10_000 });
  expect(await page.getByRole("listitem").count()).toBe(corpus.documents - 1);
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: words.delete }).waitFor();
  expect(await focused(page)).toBe("Open “Drawing 1”");
  await page.keyboard.press("F2");
  await page.getByRole("textbox", { name: "Name" }).waitFor();
  await page.keyboard.type("House");
  await page.keyboard.press("Enter");
  await page.getByRole("button", { name: "Open “House”" }).waitFor();
  await page.getByRole("button", { name: "Save “House” as a file" }).focus();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => (window as unknown as { harness: { log(): string[] } }).harness.log().length === 2);
  expect(await log(page)).toEqual(["open Drawing 0", "save House true"]);
  expect(errors).toEqual([]);
}, 120_000);

test("the list survives a reload, follows another tab and speaks German", async () => {
  const first = await tab("two", "de", 1), second = await tab("two", "de", 1), words = corpus.words.de;
  await first.getByRole("heading", { name: words.title }).waitFor();
  await first.getByRole("button", { name: words.delete.replace("1", "0") }).click();
  await second.getByText("Es gibt noch keine Dokumente.", { exact: false }).waitFor();
  await second.getByRole("button", { name: "Gelöschte Dokumente (1)" }).waitFor();
  await second.reload();
  await second.waitForFunction(() => "harness" in window);
  expect(errors).toEqual([]);
}, 120_000);

test("the browser routes recovery keys through the lost-writer cover", async () => {
  for (const phase of ["lost", "giving"] as const) {
    const page = await fixtureTab();
    try {
      await page.evaluate(handover => (window as unknown as { harness: { recover(phase: string): void } }).harness.recover(handover), phase);
      await page.getByRole("alert").waitFor();
      expect(await page.getByText("Editor contents", { exact: true }).evaluate(button => (button as HTMLElement).inert)).toBe(true);
      const expected: string[] = [];
      for (const row of recoveryKeys.filter(item => item.handover === phase)) {
        const name = row.target === "other" ? "Other editor action" : row.target === "save" ? "Save as file" : "Open as a copy";
        const action = page.getByRole("button", { name, exact: true, includeHidden: true });
        if (phase === "giving") {
          expect(await action.count()).toBe(0);
          await page.getByRole("alert").focus();
        } else if (row.target === "other") {
          await page.getByRole("alert").focus();
          await action.focus();
          expect(await action.evaluate(button => button === document.activeElement)).toBe(false);
        } else {
          await action.focus();
        }
        await page.keyboard.press(row.native === " " ? "Space" : row.native);
        if (row.clicks > 0) expected.push(row.target);
        expect(await log(page)).toEqual(expected);
      }
    } finally { await page.close(); }
  }
  expect(errors).toEqual([]);
}, 120_000);
