import { afterAll, beforeAll, expect, test } from "bun:test";
import { chromium, type Browser, type BrowserContext, type Page } from "playwright";
import { join } from "node:path";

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

const tab = async (): Promise<Page> => {
  const page = await context.newPage();
  page.on("pageerror", (error) => console.error("page", error.message));
  page.on("console", (message) => { if (message.type() === "error") console.error("console", message.text().slice(0, 400)); });
  await page.route(origin + "**", (route) => route.fulfill(route.request().url().endsWith("page.js") ? { contentType: "text/javascript", body: script } : { contentType: "text/html", body: '<!doctype html><script type="module" src="page.js"></script>' }));
  await page.goto(origin);
  await page.waitForFunction(() => "harness" in window);
  return page;
};
type Started = { role: string; documentId: string; key: string; calls: [string, string][]; view: { shown: boolean; activeId: string } };
const start = (page: Page) => page.evaluate(() => (window as unknown as { harness: { start(): Promise<unknown> } }).harness.start()) as Promise<Started>;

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
