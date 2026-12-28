import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the IFC workspace keeps the selected inspector beside desktop geometry and the mobile viewport quickly reachable", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    for (const [width, height] of [[1440, 960], [390, 844], [320, 720]]) {
      const touch = width < 600;
      const page = await browser.newPage({ viewport: { width: width!, height: height! }, hasTouch: touch, isMobile: touch });
      try {
        await page.goto(origin);
        await page.locator("#language").selectOption("de");
        await page.locator("#sample").click();
        await page.locator("#entity").selectOption("16");
        expect(await page.locator("#document-filename").textContent()).toBe("wall.ifc");
        const view = (await page.locator("#view").boundingBox())!;
        const inspector = (await page.locator("fieldset").filter({ has: page.locator("#editlabel") }).boundingBox())!;
        if (width === 1440) {
          expect(inspector.x).toBeGreaterThan(view.x + view.width);
          expect(Math.abs(view.y - inspector.y)).toBeLessThan(30);
          expect(view.width).toBeGreaterThan(760);
        } else {
          expect(inspector.y).toBeGreaterThan(view.y + view.height);
          expect(view.y).toBeLessThan(420);
          expect(view.width).toBeGreaterThan(width! - 40);
        }
        expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width!);
        await page.locator("#delete-occurrence summary").focus();
        await page.keyboard.press("Enter");
        expect(await page.locator("#delete-occurrence-apply").isVisible()).toBe(true);
        expect(await page.locator("#delete-occurrence-apply").isEnabled()).toBe(true);
      } finally { await page.close(); }
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
