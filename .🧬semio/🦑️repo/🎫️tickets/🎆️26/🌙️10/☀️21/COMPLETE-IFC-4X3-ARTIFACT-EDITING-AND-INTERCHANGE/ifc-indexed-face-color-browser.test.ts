import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-indexed-face-color-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("authored face colors remain distinct as the real IFC viewport orbits", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 720, height: 640 } });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles(vector.fixture);
    await page.locator("#entity").selectOption(vector.productId);
    const maxima = [0, 0, 0];
    for (let iteration = 0; iteration < 22; iteration++) {
      await page.evaluate(turn => {
        const orbit = document.querySelector<HTMLButtonElement>("#right")!;
        orbit.click();
        orbit.click();
        if (turn === 10) for (let tilt = 0; tilt < 9; tilt++) document.querySelector<HTMLButtonElement>("#up")!.click();
      }, iteration);
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      const observed = await page.locator("#view").evaluate((canvas: HTMLCanvasElement, palette) => {
        const colors = new Map(palette.map((color, index) => [(color[0]! << 16) | (color[1]! << 8) | color[2]!, index]));
        const counts = palette.map(() => 0);
        const pixels = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
        for (let offset = 0; offset < pixels.length; offset += 4) {
          if (pixels[offset + 3] !== 255) continue;
          const index = colors.get((pixels[offset]! << 16) | (pixels[offset + 1]! << 8) | pixels[offset + 2]!);
          if (index !== undefined) counts[index]!++;
        }
        return counts;
      }, vector.palette);
      for (let index = 0; index < maxima.length; index++) maxima[index] = Math.max(maxima[index]!, observed[index]!);
      if (maxima.every(count => count >= vector.minimumPixels)) break;
    }
    for (const count of maxima) expect(count).toBeGreaterThanOrEqual(vector.minimumPixels);
    expect(await page.locator("#entity").inputValue()).toBe(vector.productId);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
