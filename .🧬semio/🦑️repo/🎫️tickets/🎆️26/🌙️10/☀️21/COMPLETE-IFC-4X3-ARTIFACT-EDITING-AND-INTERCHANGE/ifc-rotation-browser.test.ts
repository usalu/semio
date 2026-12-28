import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("rotating the selected wall changes its real IFC orientation without changing its identity", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#view-direction").selectOption("top");
    await page.locator("#inspect-geometry").click();
    const input = page.locator("#rotation-degrees");
    await input.waitFor({ timeout: 5000 });
    const save = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const footprint = (longer: "x" | "y") => page.waitForFunction(axis => {
      const canvas = document.querySelector<HTMLCanvasElement>("#view")!;
      const { width, height } = canvas, pixels = canvas.getContext("2d")!.getImageData(0, 0, width, height).data;
      let left = width, top = height, right = 0, bottom = 0;
      for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
        if (pixels[(y * width + x) * 4 + 3] === 0) continue;
        left = Math.min(left, x); top = Math.min(top, y); right = Math.max(right, x); bottom = Math.max(bottom, y);
      }
      return axis === "x" ? right - left > 8 * Math.max(1, bottom - top) : bottom - top > 8 * Math.max(1, right - left);
    }, longer);
    await footprint("x");
    const original = await save();
    const rotate = async () => {
      await input.fill("90");
      await page.locator("#rotation-apply").click();
      return save();
    };
    const first = await rotate();
    await footprint("y");
    expect(await page.locator("#entity").inputValue()).toBe("16");
    expect(first).not.toEqual(original);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-rotation-original.ifc"), original);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-rotation-wall.ifc"), first);
    const second = await rotate();
    await footprint("x");
    expect(second.toString().match(/IFCDIRECTION/g)?.length).toBe(first.toString().match(/IFCDIRECTION/g)?.length);
    await page.locator("#undo").click();
    expect(await save()).toEqual(first);
    await footprint("y");
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    await footprint("x");
    await page.locator("#redo").click();
    expect(await save()).toEqual(first);
    await footprint("y");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
