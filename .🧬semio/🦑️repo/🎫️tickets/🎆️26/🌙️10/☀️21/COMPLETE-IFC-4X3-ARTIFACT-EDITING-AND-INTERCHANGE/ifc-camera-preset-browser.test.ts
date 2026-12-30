import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { Box3, Vector3 } from "three";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-camera-presets.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("orthographic presets expose IFC model axes and preserve selection through fit", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1200, height: 900 } });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const entity = page.locator("#entity"), view = page.locator("#view"), direction = page.locator("#view-direction");
    await entity.selectOption(vector.wall);
    const dimensions = new Box3(new Vector3(0, 0, 0), new Vector3(...vector.sizeMetres as [number, number, number])).getSize(new Vector3()).toArray();
    const dimensionsOnScreen = async () => {
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      return view.evaluate((canvas: HTMLCanvasElement) => {
        const { width, height } = canvas;
        const pixels = canvas.getContext("2d")!.getImageData(0, 0, width, height).data;
        let left = width, right = 0, top = height, bottom = 0;
        for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
          if (pixels[(y * width + x) * 4 + 3]! < 128) continue;
          left = Math.min(left, x); right = Math.max(right, x);
          top = Math.min(top, y); bottom = Math.max(bottom, y);
        }
        return [right - left + 1, bottom - top + 1];
      });
    };
    expect(await direction.inputValue({ timeout: 5000 })).toBe("orbit");
    for (const preset of vector.views) {
      await direction.selectOption(preset.id);
      await page.locator("#fit").click();
      const screen = await dimensionsOnScreen();
      const ratio = dimensions[preset.axes[0]!]! / dimensions[preset.axes[1]!]!;
      expect(Math.abs(screen[0]! / screen[1]! - ratio)).toBeLessThan(preset.tolerance);
      expect(await entity.inputValue()).toBe(vector.wall);
      await page.locator("#plus").click();
      expect(await dimensionsOnScreen()).not.toEqual(screen);
      await page.locator("#fit").click();
      expect(await direction.inputValue()).toBe(preset.id);
      expect(await dimensionsOnScreen()).toEqual(screen);
    }
    await page.locator("#left").click();
    expect(await direction.inputValue()).toBe("orbit");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
