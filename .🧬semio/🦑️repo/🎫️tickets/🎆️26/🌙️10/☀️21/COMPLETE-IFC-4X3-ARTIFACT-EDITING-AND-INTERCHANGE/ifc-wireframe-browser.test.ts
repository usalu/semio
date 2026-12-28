import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-wireframe-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("wireframe changes only viewport painting and retains native picking and IFC bytes", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.addInitScript(() => {
      const counts = { fills: 0, strokes: 0, completed: 0 };
      type Counts = typeof counts;
      const browserWindow = window as Window & { ifcWireframePaint: Counts };
      browserWindow.ifcWireframePaint = counts;
      const context = CanvasRenderingContext2D.prototype;
      const clearRect = context.clearRect, fill = context.fill, stroke = context.stroke;
      context.clearRect = function (...args) {
        if (this.canvas.id === "view") {
          counts.fills = counts.strokes = 0;
          counts.completed++;
        }
        clearRect.apply(this, args);
      };
      context.fill = function (...args: Parameters<typeof fill>) {
        if (this.canvas.id === "view") counts.fills++;
        Reflect.apply(fill, this, args);
      };
      context.stroke = function (...args: Parameters<typeof stroke>) {
        if (this.canvas.id === "view") counts.strokes++;
        Reflect.apply(stroke, this, args);
      };
    });
    const readPaint = () => page.evaluate(() => (window as Window & { ifcWireframePaint: { fills: number; strokes: number; completed: number } }).ifcWireframePaint);
    const waitFrame = (from: number) => page.waitForFunction(([from, expected]) => {
      const paint = (window as Window & { ifcWireframePaint: { strokes: number; completed: number } }).ifcWireframePaint;
      return paint.completed > from && paint.strokes === expected;
    }, [from, scenario.triangles]);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await waitFrame(0);
    const before = await readPaint();
    expect(before.fills).toBe(scenario.triangles);
    const toggle = page.locator("#wireframe");
    await toggle.click({ timeout: 5000 });
    await waitFrame(before.completed);
    const wire = await readPaint();
    expect(wire.fills).toBe(0);
    expect(await toggle.getAttribute("aria-pressed")).toBe("true");
    const view = page.locator("#view"), box = (await view.boundingBox())!;
    await page.locator("#entity").selectOption("8");
    await view.click({ position: { x: box.width / 2, y: box.height / 2 } });
    expect(await page.locator("#entity").inputValue()).toBe(scenario.product);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(await readFile(join(directory, scenario.sample)));
    const prior = await readPaint();
    await toggle.click();
    await waitFrame(prior.completed);
    expect((await readPaint()).fills).toBe(scenario.triangles);
    expect(await toggle.getAttribute("aria-pressed")).toBe("false");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
