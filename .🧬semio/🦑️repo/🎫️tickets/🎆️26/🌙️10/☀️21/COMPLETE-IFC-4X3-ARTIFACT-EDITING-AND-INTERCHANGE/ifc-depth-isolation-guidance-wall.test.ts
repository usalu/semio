/** 🧱 Checks depth isolation recovery on two native wall editions. */
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import { buildRailInchFixture } from "./ifc4-rail-inch-fixture.ts";
import wall from "./ifc2x3-wall-depth-cases.json";
import guidance from "./IFC-DEPTH-ISOLATION-CASE.json";

test("isolated IFC4 and IFC2X3 walls disclose and recover native depth eligibility", async () => {
  expect((await inventory()).sha256).toBe("b1195d053e2454c3b5f5a6d3801ec1c1f760de1765eba2ee1fa832ca95c3ea83");
  const original = await Bun.file(resolve(wall.fixture)).text();
  const depth = "#270541= IFCEXTRUDEDAREASOLID(#270539,#270540,#19,450.);";
  expect(original.split(depth)).toHaveLength(2);
  const variants = [
    { ...await buildRailInchFixture(), product: 219, target: "144," },
    { before: original, after: original.replace(depth, depth.replace("450.", "600.5")), product: 270549, target: "600,5" },
  ];
  const { origin, server } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    for (const fixture of variants) {
      const page = await browser.newPage({ acceptDownloads: true });
      page.setDefaultTimeout(15000);
      await page.goto(origin);
      await page.locator("#language").selectOption("de");
      await page.locator("#editor").waitFor();
      await page.locator("#file").setInputFiles({ name: "wall.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(fixture.before) });
      await selectProduct(page, fixture.product);
      const preview = page.locator("#selected-preview");
      if (await preview.isVisible()) {
        await preview.click();
        await page.locator("#focus-selection:enabled").waitFor();
      }
      const input = page.locator("#ifc-column-depth");
      await page.locator("#ifc-column-depth-inspect:enabled").click();
      await input.fill(fixture.target);
      await page.locator("#ifc-column-depth-apply:enabled").waitFor();
      await page.locator("#isolate:enabled").click();
      await page.locator("#download-preview:enabled").waitFor();
      const note = page.locator("#ifc-column-unit-note");
      expect(await note.isVisible()).toBe(true);
      expect(await note.textContent()).toBe(guidance.handover.de.guidance);
      expect(await page.locator("#ifc-column-depth-apply").isDisabled()).toBe(true);
      expect((await exactExport(page)).toString()).toBe(fixture.before);
      await page.locator("#isolate:enabled").click();
      await note.waitFor({ state: "hidden" });
      await input.fill(fixture.target);
      await page.locator("#ifc-column-depth-apply:enabled").click();
      await page.locator("#undo:enabled").waitFor();
      expect((await exactExport(page)).toString()).toBe(fixture.after);
      await page.close();
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);
