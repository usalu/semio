import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("visibility keeps editable IFC occurrences selected and restores their exact view", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const entity = page.locator("#entity"), view = page.locator("#view");
    await entity.selectOption("16");
    const original = await captureIfcViewport(view);
    const toggle = page.locator("#hide-selection");
    await toggle.click({ timeout: 5000 });
    await page.waitForFunction(() => document.querySelector("#hide-selection")?.getAttribute("aria-pressed") === "true");
    expect(await entity.inputValue()).toBe("16");
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
    expect(await page.locator("#isolate").isDisabled()).toBe(true);
    expect(await page.locator("#measure").isDisabled()).toBe(true);
    const pixels = await view.evaluate((surface: HTMLCanvasElement) =>
      surface.getContext("2d")!.getImageData(0, 0, surface.width, surface.height).data.every((value, index) => index % 4 !== 3 || value === 0));
    expect(pixels).toBe(true);
    await page.locator("#name").fill("Edited while hidden");
    await page.locator("#apply").click();
    await page.locator("#undo").click();
    await page.waitForFunction(() => (document.querySelector("#name") as HTMLTextAreaElement).value === "Demo Wall");
    expect(await toggle.getAttribute("aria-pressed")).toBe("true");
    await page.locator("#show-hidden").click();
    expect(await captureIfcViewport(view)).toEqual(original);
    expect(await entity.inputValue()).toBe("16");
    await toggle.click();
    await toggle.click();
    expect(await captureIfcViewport(view)).toEqual(original);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(await readFile(join(directory, "wall.ifc")));
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
