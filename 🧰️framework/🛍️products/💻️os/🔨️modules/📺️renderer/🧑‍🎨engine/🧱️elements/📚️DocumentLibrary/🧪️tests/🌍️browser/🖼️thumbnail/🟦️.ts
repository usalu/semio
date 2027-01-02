/** 🧪️ The thumbnail of an exported SVG picture, painted in headless Chromium and read back by an independent PNG decoder. */
import { afterAll, beforeAll, expect, test } from "bun:test";
import type { Browser } from "playwright";
import { loadPlaywrightV1 } from "../../../../../../../../../../🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
import { PNG } from "pngjs";
import { join, resolve } from "node:path";
import fixtures from "../../🧫️fixtures/🖼️thumbnail/🔣️.json" with { type: "json" };

let browser: Browser, script = "";
beforeAll(async () => {
  const built = await Bun.build({ entrypoints: [join(import.meta.dir, "🚪️page.ts")], target: "browser" });
  if (!built.success) throw new AggregateError(built.logs, "harness does not bundle");
  script = await built.outputs[0]!.text();
  const { chromium } = await loadPlaywrightV1(resolve(import.meta.dir, "../../../../../../../../../../.."));
  browser = await chromium.launch({ headless: true, ...process.env.SEMIO_TEST_BROWSER_CHANNEL ? { channel: process.env.SEMIO_TEST_BROWSER_CHANNEL } : {} });
}, 120_000);
afterAll(async () => { await browser?.close(); });

test("each picture becomes a PNG of the fitted size with its ink, and script in it never runs", async () => {
  const page = await browser.newPage();
  await page.setContent("<!doctype html><meta charset=\"utf-8\">");
  await page.addScriptTag({ content: script, type: "module" });
  await page.waitForFunction(() => "thumbnail" in window);
  const paint = (svg: string) => page.evaluate((text) => (window as unknown as { thumbnail(svg: string): Promise<number[] | null> }).thumbnail(text), svg);
  for (const row of fixtures.pictures) {
    const painted = await paint(row.svg);
    if (row.size === null) { expect(painted).toBeNull(); continue; }
    const image = PNG.sync.read(Buffer.from(painted!));
    expect([image.width, image.height]).toEqual(row.size);
    if (row.svg.includes("<rect")) expect([...image.data.subarray(image.data.length / 2 + image.width * 2, image.data.length / 2 + image.width * 2 + 4)]).toEqual([0, 0, 0, 255]);
  }
  expect(await paint('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 8 8" onload="document.title=\'ran\'"><script>document.title="ran"</script></svg>')).not.toBeNull();
  expect(await page.title()).toBe("");
}, 120_000);
