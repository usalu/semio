import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import scenario from "./ifc-focus-selection.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("focusing an IFC occurrence frames it without hiding adjacent native geometry", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = Buffer.from((await readFile(join(directory, "wall.ifc"), "utf8"))
      .replace("ENDSEC;\nEND-ISO", scenario.sceneAdd.join("\n") + "\nENDSEC;\nEND-ISO"));
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "adjacent-walls.ifc", mimeType: "application/x-ifc", buffer: source });
    const view = page.locator("#view"), entity = page.locator("#entity"), direction = page.locator("#view-direction");
    await entity.selectOption(scenario.selected);
    await direction.selectOption("top");
    await page.locator("#fit").click();
    const previous = await captureIfcViewport(view);
    await page.locator("#focus-selection").click({ timeout: 5000 });
    await captureIfcViewport(view);
    const image = await view.evaluate((canvas: HTMLCanvasElement) => {
      const { width, height } = canvas, pixels = canvas.getContext("2d")!.getImageData(0, 0, width, height).data;
      let first = Infinity, last = -Infinity, firstPainted = Infinity;
      for (let i = 0; i < pixels.length; i += 4) {
        if (pixels[i + 3] !== 255) continue;
        const x = (i / 4) % width;
        firstPainted = Math.min(firstPainted, x);
        if (pixels[i] === 255 && pixels[i + 1] === 215 && pixels[i + 2] === 132) {
          first = Math.min(first, x); last = Math.max(last, x);
        }
      }
      return { width, first, last, firstPainted };
    });
    expect(Math.abs((image.first + image.last) / 2 - image.width / 2)).toBeLessThan(3);
    expect((image.last - image.first) / image.width).toBeCloseTo(1 - 2 * scenario.margin, 1);
    expect(image.firstPainted).toBeLessThan(image.first - 3);
    expect(await direction.inputValue()).toBe("top");
    expect(await page.locator("#isolate").getAttribute("aria-pressed")).toBe("false");
    expect(await entity.inputValue()).toBe(scenario.selected);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    await page.locator("#fit").click();
    expect(await captureIfcViewport(view)).toBe(previous);
    await page.locator("#hide-selection").click();
    expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
