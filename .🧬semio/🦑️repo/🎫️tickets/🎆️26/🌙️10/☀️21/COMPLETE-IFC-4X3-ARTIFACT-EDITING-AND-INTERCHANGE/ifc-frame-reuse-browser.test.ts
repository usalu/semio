import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import scenario from "./ifc-frame-reuse-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("IFC selection repaints the same projected faces and orbit prepares a new depth order", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.addInitScript(() => {
      const probe = { sorts: 0 };
      (window as Window & { ifcDepthSort: typeof probe }).ifcDepthSort = probe;
      const sort = Array.prototype.sort;
      Array.prototype.sort = function (...args: Parameters<typeof sort>) {
        const first = this[0];
        if (first?.points?.length === 3 && typeof first.depth === "number" && first.paint && typeof first.cornerOffset === "number") probe.sorts++;
        return Reflect.apply(sort, this, args);
      };
    });
    const depthSorts = () => page.evaluate(() => (window as Window & { ifcDepthSort: { sorts: number } }).ifcDepthSort.sorts);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    const entity = page.locator("#entity"), view = page.locator("#view");
    await entity.selectOption(scenario.wall);
    const selected = await captureIfcViewport(view);
    const baseline = await depthSorts();
    expect(baseline).toBeGreaterThan(0);
    for (let frame = 0; frame < scenario.redraws; frame++) {
      await entity.selectOption(scenario.project);
      expect(await captureIfcViewport(view)).not.toBe(selected);
      await entity.selectOption(scenario.wall);
      expect(await captureIfcViewport(view)).toBe(selected);
    }
    expect(await depthSorts() - baseline).toBe(scenario.extraSortsForSelection);
    await page.locator("#right").click();
    expect(await captureIfcViewport(view)).not.toBe(selected);
    expect(await depthSorts() - baseline).toBe(scenario.extraSortsForOrbit);
    const box = (await view.boundingBox())!;
    await entity.selectOption(scenario.project);
    await captureIfcViewport(view);
    await view.click({ position: { x: box.width / 2, y: box.height / 2 } });
    expect(await entity.inputValue()).toBe(scenario.wall);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
