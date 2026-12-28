import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the official IFC4.3 I-profile column renders in the editor", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const viewport = page.locator("#view");
    const pixels = () => viewport.evaluate((canvas: HTMLCanvasElement) => {
      const context = canvas.getContext("2d")!;
      const colors = context.getImageData(0, 0, canvas.width, canvas.height).data;
      let changed = 0;
      for (let offset = 4; offset < colors.length; offset += 4) {
        if (colors[offset] !== colors[0] || colors[offset + 1] !== colors[1] ||
            colors[offset + 2] !== colors[2] || colors[offset + 3] !== colors[3]) changed++;
      }
      return changed;
    });
    const initially = await pixels();
    await page.locator("#file").setInputFiles(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/column-extruded-solid.ifc"));
    const selection = page.locator("#entity");
    await selection.selectOption("210");
    expect(await selection.locator("option:checked").textContent()).toContain("IFCCOLUMN");
    for (let frame = 0; frame < 60 && await pixels() <= initially + 500; frame++) {
      await page.evaluate(() => new Promise(requestAnimationFrame));
    }
    expect(await pixels()).toBeGreaterThan(initially + 500);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
