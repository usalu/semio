import { afterAll, beforeAll, expect, test } from "bun:test";
import { chromium, type Browser, type Page } from "playwright";
import { dirname, join } from "node:path";
import { readFileSync } from "node:fs";

const origin = "https://browser-replacement.test/";
let browser: Browser, script = "";
beforeAll(async () => {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "🧪️browser-replacement-page.tsx")], target: "browser", plugins: [
    { name: "candidate", setup(build) { if (process.env.BROWSER_REPLACEMENT_CANDIDATE !== "1") return; build.onLoad({ filter: /🪝️shell\/🟦️\.tsx$/u }, ({ path }) => {
      const original = readFileSync(path, "utf8").split("\n"), patch = readFileSync(join(import.meta.dir, "🗑️generated/📄️browser-replacement.patch"), "utf8"), output: string[] = []; let at = 0;
      for (const chunk of patch.split(/(?=^@@ )/mu)) { if (!chunk.startsWith("@@ ")) continue; const lines = chunk.split("\n"), match = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(lines.shift()!); if (!match) throw new Error("invalid patch"); const start = Number(match[1]) - 1; output.push(...original.slice(at, start)); at = start; for (const line of lines) { if (!line) continue; const kind = line[0], body = line.slice(1); if (kind === " " || kind === "-") { if (original[at++] !== body) throw new Error("patch context changed"); } if (kind === " " || kind === "+") output.push(body); } } output.push(...original.slice(at)); return { contents: output.join("\n"), loader: "tsx", resolveDir: dirname(path) };
    }); } },
    { name: "node-url", setup(build) { build.onResolve({ filter: /^(node:)?url$/u }, () => ({ path: "url", namespace: "node-url" })); build.onLoad({ filter: /.*/u, namespace: "node-url" }, () => ({ contents: "export const fileURLToPath = (url) => String(url); export const pathToFileURL = (path) => new URL(path, 'file://');", loader: "js" })); } },
    { name: "urls", setup(build) { build.onResolve({ filter: /\?url$/u }, found => ({ path: found.path, namespace: "url" })); build.onLoad({ filter: /.*/u, namespace: "url" }, () => ({ contents: "export default '';", loader: "js" })); } },
  ], define: { "process.env.NODE_ENV": '"production"' } });
  if (!built.success) throw new AggregateError(built.logs, "shell fixture did not bundle");
  script = "var __promiseAll = (values) => Promise.all(values);\n" + await built.outputs[0]!.text();
  browser = await chromium.launch({ channel: "chrome" });
}, 60_000);
afterAll(async () => { await browser?.close(); });

const setup = async (): Promise<Page> => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.route(origin + "**", route => route.fulfill(route.request().url().endsWith("page.js") ? { contentType: "text/javascript", body: script } : { contentType: "text/html", body: '<!doctype html><div id="root"></div><script type="module" src="page.js"></script>' }));
  await page.goto(origin);
  await page.waitForFunction(() => "harness" in window);
  await page.evaluate(() => (window as any).harness.start());
  return page;
};
const calls = (page: Page) => page.evaluate(() => (window as any).harness.calls()) as Promise<string[]>;

test("same-document takeover flushes and detaches before reading its archive", async () => {
  const page = await setup();
  try {
    await page.evaluate(() => (window as any).harness.takeover(false));
    await page.waitForFunction(() => (window as any).harness.calls().includes("publish"), null, { timeout: 10_000 });
    const log = await calls(page);
    expect(log.indexOf("flush-detach")).toBeGreaterThanOrEqual(0);
    expect(log.indexOf("flush-detach")).toBeLessThan(log.indexOf("load"));
    expect(log.indexOf("load")).toBeLessThan(log.indexOf("attach"));
  } finally { await page.context().close(); }
}, 30_000);

test("a cancelled successor restores the old writer", async () => {
  const page = await setup();
  try {
    await page.evaluate(() => (window as any).harness.takeover(true));
    await page.waitForFunction(() => (window as any).harness.calls().includes("destroy"), null, { timeout: 10_000 });
    await page.waitForFunction(() => (window as any).harness.calls().includes("restore"), null, { timeout: 2_000 }).catch(() => undefined);
    const log = await calls(page);
    expect(log.filter(step => step === "restore")).toHaveLength(1);
    expect(log.indexOf("close")).toBeLessThan(log.indexOf("restore"));
  } finally { await page.context().close(); }
}, 30_000);

test("creating a different document reaches the normal publication path", async () => {
  const page = await setup();
  try {
    const previous = await page.evaluate(() => (window as any).harness.activeId());
    await page.evaluate(() => (window as any).harness.create());
    await page.waitForFunction(() => (window as any).harness.calls().includes("publish"), null, { timeout: 10_000 });
    await page.waitForFunction(id => (window as any).harness.activeId() !== id, previous, { timeout: 10_000 });
    const log = await calls(page);
    expect(log).toContain("attach");
    expect(log).not.toContain("flush-detach");
  } finally { await page.context().close(); }
}, 30_000);


test("a refused predecessor flush leaves the successor unopened", async () => {
  const page = await setup();
  try {
    await page.evaluate(() => (window as any).harness.takeover(false, true));
    await page.waitForFunction(() => (window as any).harness.calls().includes("flush-refused"), null, { timeout: 10_000 });
    const log = await calls(page);
    expect(log).not.toContain("load");
    expect(log).not.toContain("attach");
    expect(log).not.toContain("restore");
  } finally { await page.context().close(); }
}, 30_000);
