import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("panning away omits only offscreen raster work and fitting restores the wall", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
    await page.addInitScript(() => {
      const evidence = { frames: 0, fills: 0 };
      Object.assign(window, { cullingEvidence: evidence });
      const canvas = CanvasRenderingContext2D.prototype;
      const clearRect = canvas.clearRect, fill = canvas.fill;
      canvas.clearRect = function (...args) {
        if (this.canvas.id === "view") { evidence.frames++; evidence.fills = 0; }
        return clearRect.apply(this, args);
      };
      canvas.fill = function (...args: Parameters<typeof fill>) {
        if (this.canvas.id === "view") evidence.fills++;
        return fill.apply(this, args);
      };
    });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#pan").click();
    const canvas = page.locator("#view");
    await canvas.scrollIntoViewIfNeeded();
    const bounds = (await canvas.boundingBox())!;
    const read = () => page.evaluate(() => (window as unknown as { cullingEvidence: { frames: number; fills: number } }).cullingEvidence);
    await page.waitForFunction(() => (window as unknown as { cullingEvidence: { fills: number } }).cullingEvidence.fills === 12);
    const before = await read();
    await page.mouse.move(bounds.x + bounds.width * 0.03, bounds.y + bounds.height / 2);
    await page.mouse.down();
    await page.mouse.move(bounds.x + bounds.width * 0.95, bounds.y + bounds.height / 2);
    await page.mouse.up();
    await page.waitForFunction(frames => (window as unknown as { cullingEvidence: { frames: number } }).cullingEvidence.frames > frames, before.frames);
    expect(await canvas.evaluate((surface: HTMLCanvasElement) => {
      const pixels = surface.getContext("2d")!.getImageData(0, 0, surface.width, surface.height).data;
      return pixels.every((value, index) => index % 4 !== 3 || value === 0);
    })).toBe(true);
    expect((await read()).fills).toBe(0);
    await page.locator("#fit").click();
    await page.waitForFunction(() => (window as unknown as { cullingEvidence: { fills: number } }).cullingEvidence.fills === 12);
    expect(await page.locator("#entity").inputValue()).toBe("16");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
