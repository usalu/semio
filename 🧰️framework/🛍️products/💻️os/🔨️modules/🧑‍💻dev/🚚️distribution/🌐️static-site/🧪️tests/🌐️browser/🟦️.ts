import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import type { Server } from "node:http";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import type { Browser, BrowserContext, Page } from "playwright";
import { publishStaticSite } from "../../🟦️.ts";
import { serveStaticSite } from "../../🗄️host/🟦️.ts";
import { packStaticSite } from "../../📦️pack/🟦️.ts";
import { staticBootText } from "../../🚀️boot/🟦️.ts";
import boot from "../../🚀️boot/🔣️.json" with { type: "json" };
import published from "../🧫️fixtures/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const work = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "static-browser-"));
const packed = join(work, "packed"), checkout = join(work, "checkout");

/** 🧩️ A module exporting `answer() = 42`, padded by a custom section so that packing has to split it. */
function core(padding: number): Uint8Array {
  const length = (value: number): number[] => value < 128 ? [value] : [(value & 127) | 128, ...length(value >> 7)];
  const section = (id: number, body: number[]): number[] => [id, ...length(body.length), ...body];
  const noise = Array.from({ length: padding }, (_, index) => (index * 2654435761) >>> 24);
  return new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, ...section(1, [1, 96, 0, 1, 127]), ...section(3, [1, 0]), ...section(7, [1, 6, 97, 110, 115, 119, 101, 114, 0, 0]), ...section(10, [1, 4, 0, 65, fixture.answer, 11]), ...section(0, [1, 112, ...noise])]);
}
const put = (root: string, path: string, content: string | Uint8Array) => { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); };
const module = core(fixture.padding);
/** ⏱️ Packing, publishing and starting a browser take longer than a hook may by default; a hook that times out would leave its browser running and the run never ends. */
const SETUP_MS = 60_000;
const provisioned = await import("playwright").then(async ({ chromium }) => existsSync(chromium.executablePath()) ? "chromium" : existsSync("/Applications/Google Chrome.app") ? "chrome" : undefined);

beforeAll(async () => {
  const source = join(work, "dist");
  put(source, "index.html", fixture.index);
  put(source, "assets/app.js", fixture.app);
  put(source, "assets/worker.js", fixture.worker);
  put(source, "assets/core.wasm", module);
  await packStaticSite({ source, out: packed, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
  put(checkout, ".git/HEAD", "ref: refs/heads/main\n");
  put(checkout, "CNAME", `${published.site.host}\n`);
  await publishStaticSite({ source: packed, target: checkout, site: published.site, image: new Uint8Array([137, 80, 78, 71]) });
}, SETUP_MS);
afterAll(() => rmSync(work, { recursive: true, force: true }));

test("packing splits large programs into parts that join to the same bytes", () => {
  const manifest = JSON.parse(readFileSync(join(checkout, "semio-site.json"), "utf8"));
  expect(manifest.entries).toEqual(["/assets/app.js"]);
  expect(manifest.files.map((file: { path: string }) => file.path)).toEqual(["/assets/core.wasm"]);
  expect(manifest.files[0].parts.length).toBeGreaterThan(1);
  expect(existsSync(join(checkout, "assets/core.wasm"))).toBe(false);
  expect(new Uint8Array(gunzipSync(Buffer.concat(manifest.files[0].parts.map((part: { path: string }) => readFileSync(join(checkout, part.path))))))).toEqual(module);
});

test("a damaged part refuses publication", async () => {
  const damaged = join(work, "damaged"), target = join(work, "damaged-checkout");
  await packStaticSite({ source: join(work, "dist"), out: damaged, splitAboveBytes: fixture.splitAboveBytes, partBytes: fixture.partBytes });
  const part = JSON.parse(readFileSync(join(damaged, "semio-site.json"), "utf8")).files[0].parts[0].path;
  writeFileSync(join(damaged, part), "damaged");
  put(target, ".git/HEAD", "x");
  put(target, "CNAME", `${published.site.host}\n`);
  await expect(publishStaticSite({ source: damaged, target, site: published.site, image: new Uint8Array() })).rejects.toThrow("parts");
});

test("the boot screen speaks the browser's language and both when it knows neither", () => {
  for (const row of fixture.texts) expect(staticBootText(row.languages, row.key as keyof typeof boot.en)).toBe(row.text);
  expect(Object.keys(boot.de)).toEqual(Object.keys(boot.en));
});

describe.skipIf(!provisioned)("in a browser, served like GitHub Pages", () => {
  let browser: Browser, launching: Promise<Browser> | undefined, context: BrowserContext, server: Server, origin: string;
  const errors: string[] = [];
  const openTab = async (path = "/"): Promise<Page> => {
    const page = await context.newPage();
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(origin + path);
    await page.waitForFunction(() => "standIn" in window);
    return page;
  };
  const run = <T>(page: Page, expression: string): Promise<T> => page.evaluate(expression) as Promise<T>;

  beforeAll(async () => {
    ({ server, origin } = await serveStaticSite(checkout));
    const { chromium } = await import("playwright");
    launching = chromium.launch({ headless: true, channel: provisioned, timeout: SETUP_MS / 2 });
    browser = await launching;
    context = await browser.newContext({ locale: "de-CH" });
  }, SETUP_MS);
  afterAll(async () => {
    await (await launching?.catch(() => undefined))?.close();
    server?.closeAllConnections();
    server?.close();
  }, SETUP_MS);

  test("the split program starts, and documents and blobs survive a reload", async () => {
    const page = await openTab();
    expect(await run(page, "standIn.answer")).toBe(fixture.answer);
    expect(await page.locator("#semio-loader").count()).toBe(0);
    expect(await run(page, "standIn.load()")).toBeNull();
    expect(await run(page, "standIn.save('one')")).toBe(200);
    expect(await run(page, "standIn.putBlob('abc', 'pixels')")).toBe(200);
    await page.reload();
    await page.waitForFunction(() => "standIn" in window);
    expect(await run(page, "standIn.load()")).toBe("one");
    expect(await run(page, "standIn.inWorker()")).toBe("one");
    expect(await run(page, "standIn.getBlob('abc')")).toBe("pixels");
    await page.close();
  }, SETUP_MS);

  test("a second tab is announced and never overwrites what it has not seen", async () => {
    const first = await openTab(), second = await openTab();
    await second.locator("#semio-second-tab").waitFor();
    expect(await second.locator("#semio-second-tab").textContent()).toContain(boot.de.second);
    await run(first, "standIn.load()");
    await run(second, "standIn.load()");
    expect(await run(first, "standIn.save('first tab')")).toBe(200);
    expect(await run(second, "standIn.save('second tab, stale')")).toBe(409);
    expect(await run(first, "standIn.load()")).toBe("first tab");
    expect(await run(second, "standIn.load()")).toBe("first tab");
    expect(await run(second, "standIn.save('second tab, informed')")).toBe(200);
    expect(await run(first, "standIn.save('first tab, now stale')")).toBe(409);
    await first.close();
    await second.close();
  }, SETUP_MS);

  test("a deep link recovers and a failed part offers a retry", async () => {
    const deep = await openTab("/some/deep/link");
    expect(await run(deep, "location.pathname")).toBe("/some/deep/link");
    await deep.close();
    await context.close();
    context = await browser.newContext({ locale: "en-GB" });
    let failures = 1;
    await context.route("**/semio-parts/*", route => failures-- > 0 ? route.fulfill({ status: 503 }) : route.continue());
    const page = await context.newPage();
    await page.goto(origin);
    await page.getByRole("button", { name: boot.en.retry }).click();
    await page.waitForFunction(() => "standIn" in window);
    expect(errors).toEqual([]);
  }, SETUP_MS);
});
