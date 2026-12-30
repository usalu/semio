import { afterAll, beforeAll, expect, test } from "bun:test";
import { chromium, type Browser, type BrowserContext, type Page } from "playwright";
import { join } from "node:path";
import corpus from "./🔣️.json" with { type: "json" };

const origin = "https://document-session.test/";
let browser: Browser, context: BrowserContext, script = "";
beforeAll(async () => {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "🚪️page.ts")], target: "browser", plugins: [{ name: "node-url", setup(build) { build.onResolve({ filter: /^(node:)?url$/u }, () => ({ path: "url", namespace: "node-url" })); build.onLoad({ filter: /.*/u, namespace: "node-url" }, () => ({ contents: "export const fileURLToPath = (url) => String(url); export const pathToFileURL = (path) => new URL(path, 'file://');", loader: "js" })); } }, { name: "urls", setup(build) { build.onResolve({ filter: /\?url$/u }, (found) => ({ path: found.path, namespace: "url" })); build.onLoad({ filter: /.*/u, namespace: "url" }, () => ({ contents: "export default '';", loader: "js" })); } }], define: { "process.env.NODE_ENV": '"production"' } });
  if (!built.success) throw new AggregateError(built.logs, "harness does not bundle");
  script = "var __promiseAll = (values) => Promise.all(values);\n" + (await built.outputs[0]!.text());
  browser = await chromium.launch({ headless: true, ...(process.env.SEMIO_TEST_BROWSER_CHANNEL ? { channel: process.env.SEMIO_TEST_BROWSER_CHANNEL } : {}) });
  context = await browser.newContext();
}, 60_000);
afterAll(async () => { await browser?.close(); });

const tab = async (target: BrowserContext = context): Promise<Page> => {
  const page = await target.newPage();
  page.on("pageerror", (error) => console.error("page", error.stack ?? error.message));
  page.on("console", (message) => { if (message.type() === "error") console.error("console", message.text().slice(0, 400)); });
  await page.route(origin + "**", (route) => route.fulfill(route.request().url().endsWith("page.js") ? { contentType: "text/javascript", body: script } : { contentType: "text/html", body: '<!doctype html><script type="module" src="page.js"></script>' }));
  await page.goto(origin);
  await page.waitForFunction(() => "harness" in window);
  return page;
};
type Started = { role: string; documentId: string; key: string; calls: [string, string][]; view: { shown: boolean; activeId: string } };
const start = (page: Page) => page.evaluate(() => (window as unknown as { harness: { start(): Promise<unknown> } }).harness.start()) as Promise<Started>;

test("keeps a replacement when the shell rebinds the same program mid-load", async () => {
  const isolated = await browser.newContext();
  try {
    const page = await tab(isolated);
    const result = await page.evaluate(() => (window as unknown as { harness: { replaceAfterRender(): Promise<unknown> } }).harness.replaceAfterRender());
    const { outcome, hostRenders, newKey, after } = corpus.replacement;
    expect(result).toEqual({ outcome, hostRenders, newKey });
    await page.reload();
    await page.waitForFunction(() => "harness" in window);
    expect((await start(page)).calls).toContainEqual(["load", after]);
  } finally {
    await isolated.close();
  }
}, 90_000);

const isolatedly = async <Result>(command: "replaceTwice" | "replaceUnkept" | "saveReplaced" | "recoverOwner"): Promise<Result> => {
  const isolated = await browser.newContext();
  try {
    return await (await tab(isolated)).evaluate((name) => (window as unknown as { harness: Record<string, () => Promise<unknown>> }).harness[name]!(), command) as Result;
  } finally {
    await isolated.close();
  }
};

test("recovery transfers the shown browser document to its replacement owner", async () => {
  expect(await isolatedly<unknown>("recoverOwner")).toEqual(corpus.recovery);
}, 90_000);

test("a replaced drawing hands its byte files on, without asking the program for its whole history", async () => {
  const { first, second, written } = await isolatedly<{ first: string[]; second: string[]; written: string }>("replaceTwice");
  expect(first).toEqual([written]);
  expect(second).toEqual(first);
}, 90_000);

test("the drawing a replacement left behind is saved with the byte files it names", async () => {
  expect(await isolatedly<unknown>("saveReplaced")).toEqual({ named: true, carried: true });
}, 90_000);

test("a failed replacement keeps the loaded drawing available until it can save a recovery copy", async () => {
  expect(await isolatedly<unknown>("replaceUnkept")).toEqual({ failed: true, pendingRecovery: true, recovered: true, abandoned: false });
}, 90_000);

test("the first visit starts a new drawing, the next loads it before it is shown, a second tab opens it as a viewer", async () => {
  const first = await tab(), visit = await start(first);
  expect([visit.role, visit.calls, visit.view.shown, visit.view.activeId === visit.key]).toEqual(["editor", [["create", "editor"]], false, true]);
  await first.reload();
  await first.waitForFunction(() => "harness" in window);
  const again = await start(first);
  expect([again.key, again.calls]).toEqual([visit.key, [["create", "editor"], ["load", "empty drawing"]]]);
  const sibling = await first.evaluate(() => (window as unknown as { harness: { sibling(): Promise<unknown> } }).harness.sibling()) as { role: string; key: string; ownerShown: boolean; viewerShown: boolean };
  expect(sibling).toEqual({ role: "viewer", key: visit.key, ownerShown: false, viewerShown: true });
  const second = await start(await tab());
  expect([second.role, second.key, second.calls]).toEqual(["viewer", visit.key, [["create", "viewer"], ["load", "empty drawing"]]]);
}, 90_000);


test("cancelling startup discards even a load that resolves after abort and leaves the stored drawing", async () => {
  const isolated = await browser.newContext(), first = await tab(isolated), visit = await start(first);
  await first.reload();
  await first.waitForFunction(() => "harness" in window);
  await first.evaluate(() => (window as any).harness.beginDelayed());
  const cover = first.locator("[data-semio-starting-cover]");
  await cover.waitFor({ timeout: 10_000 });
  expect(await cover.locator("progress").evaluate((element: HTMLProgressElement) => [element.value, element.max])).toEqual([2, 5]);
  await cover.locator("[data-semio-starting-cancel]").click();
  const settled = await first.evaluate(() => (window as any).harness.finishDelayed()) as { result: { opened: null }; aborted: boolean; calls: [string, unknown][]; view: { shown: boolean } };
  expect(settled.aborted).toBe(true);
  expect(settled.result.opened).toBeNull();
  expect(settled.calls.some(([kind]) => kind === "destroy")).toBe(true);
  expect(settled.view.shown).toBe(true);
  await first.reload();
  await first.waitForFunction(() => "harness" in window);
  const retry = await start(first);
  expect([retry.key, retry.calls]).toEqual([visit.key, [["create", "editor"], ["load", "empty drawing"]]]);
  await isolated.close();
}, 90_000);
