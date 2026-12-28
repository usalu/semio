import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-wall-authoring-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a blank IFC4.3 document authors a contained wall in one reversible edit", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    const author = page.locator("#wall-authoring"), entity = page.locator("#entity"), view = page.locator("#view");
    expect(await author.isVisible()).toBe(false);
    await page.locator("#new-edition").selectOption("IFC4X3_ADD2");
    await page.locator("#new-document").click();
    await author.locator("summary").click({ timeout: 5000 });
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const empty = await download();
    await page.locator("#wall-name").fill(vector.name);
    await page.locator("#wall-length").fill(String(vector.length));
    await page.locator("#wall-thickness").fill(String(vector.thickness));
    await page.locator("#wall-height").fill(String(vector.height));
    await page.locator("#wall-create").click();
    const authored = await download();
    expect(authored).not.toEqual(empty);
    expect(await page.locator("#name").inputValue()).toBe(vector.name);
    expect(await entity.locator("option:checked").textContent()).toContain("IFCWALL");
    expect(await author.isVisible()).toBe(true);
    await captureIfcViewport(view);
    const painted = await view.evaluate((canvas: HTMLCanvasElement) => {
      const rgba = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
      return rgba.reduce((count, channel, index) => count + (index % 4 === 3 && channel !== 0 ? 1 : 0), 0);
    });
    expect(painted).toBeGreaterThan(500);
    await page.locator("#undo").click();
    expect(await download()).toEqual(empty);
    expect(await entity.locator("option").count()).toBe(0);
    expect(await author.isVisible()).toBe(true);
    await page.locator("#redo").click();
    expect(await download()).toEqual(authored);
    await page.locator("#inspect-geometry").click();
    await page.locator("#extrusion-depth").fill("3.6");
    await page.locator("#extrusion-apply").click();
    const resized = await download();
    const resizedPixels = await captureIfcViewport(view);
    expect(resized).not.toEqual(authored);
    await page.locator("#undo").click();
    expect(await download()).toEqual(authored);
    await page.locator("#undo").click();
    expect(await download()).toEqual(empty);
    await page.locator("#redo").click();
    expect(await download()).toEqual(authored);
    await page.locator("#redo").click();
    expect(await download()).toEqual(resized);
    expect(await captureIfcViewport(view)).toEqual(resizedPixels);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-authored-wall.ifc"), authored);
    await page.locator("#file").setInputFiles({ name: "authored-wall.ifc", mimeType: "application/x-ifc", buffer: authored });
    await entity.locator("option").filter({ hasText: "IFCWALL" }).waitFor({ state: "attached" });
    await entity.selectOption({ label: (await entity.locator("option").filter({ hasText: "IFCWALL" }).textContent())! });
    expect(await page.locator("#name").inputValue()).toBe(vector.name);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
