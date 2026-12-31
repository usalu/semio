/** 🧭 Exercises localized recovery from the depth edit isolation constraint. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { chromium } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import { columnQtoFixture } from "./ifc4-column-qto-fixture.ts";
import spec from "./IFC-DEPTH-ISOLATION-CASE.json";
import schema from "./IFC-DEPTH-ISOLATION-CASE.schema.json";

test("isolated native depth explains the refusal and restores the exact edit when cleared", async () => {
  expect(new Ajv({ strict: true }).validate(schema, spec)).toBe(true);
  if (process.env.IFC_POC_TEST_MANIFEST) expect((await inventory()).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const { before, after } = columnQtoFixture("metres");
  const { origin, server } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    for (const [language, workflow] of Object.entries(spec.handover)) {
      const page = await browser.newPage({ acceptDownloads: true });
      page.setDefaultTimeout(15000);
      await page.goto(origin);
      await page.locator("#language").selectOption(language);
      await page.locator("#editor").waitFor();
      await page.locator("#file").setInputFiles({ name: "isolation-depth.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(before) });
      await selectProduct(page, spec.product);
      const input = page.locator("#ifc-column-depth");
      const apply = page.locator("#ifc-column-depth-apply");
      const guidance = page.locator("#ifc-column-unit-note");
      await page.locator("#ifc-column-depth-inspect:enabled").click();
      await input.fill(workflow.target);
      await page.locator("#ifc-column-depth-apply:enabled").waitFor();
      await page.locator("#isolate:enabled").click();
      await page.locator("#download-preview:enabled").waitFor();
      expect(await apply.isDisabled()).toBe(true);
      expect(await guidance.isVisible()).toBe(true);
      expect(await guidance.textContent()).toBe(workflow.guidance);
      const descriptions = (await input.getAttribute("aria-describedby"))?.split(" ");
      expect(descriptions).toContain("ifc-column-unit-note");
      expect(descriptions).toContain("ifc-depth-quantity-note");
      expect((await exactExport(page)).toString()).toBe(before);
      await page.locator("#isolate:enabled").click();
      await page.locator("#download-preview:enabled").waitFor();
      expect(await guidance.isVisible()).toBe(false);
      expect(await input.getAttribute("aria-describedby")).toBe("ifc-depth-quantity-note");
      await input.fill(workflow.target);
      await page.locator("#ifc-column-depth-apply:enabled").click();
      await page.locator("#undo:enabled").waitFor();
      expect((await exactExport(page)).toString()).toBe(after);
      await page.close();
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);
