/** 👁️ Verifies localized recovery from the hidden-object depth restriction. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { chromium } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import { columnQtoFixture } from "./ifc4-column-qto-fixture.ts";
import spec from "./IFC-DEPTH-HIDDEN-CASE.json";
import schema from "./IFC-DEPTH-ISOLATION-CASE.schema.json";

test("the native depth panel identifies how to restore hidden model objects", async () => {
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
      await page.locator("#file").setInputFiles({ name: "hidden-column.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(before) });
      await selectProduct(page, spec.product);
      const input = page.locator("#ifc-column-depth");
      const apply = page.locator("#ifc-column-depth-apply");
      const note = page.locator("#ifc-column-unit-note");
      await page.locator("#ifc-column-depth-inspect:enabled").click();
      await input.fill(workflow.target);
      await page.locator("#ifc-column-depth-apply:enabled").waitFor();
      await page.locator("#hide-selection:enabled").click();
      const reset = page.locator("#show-hidden:enabled");
      await reset.waitFor();
      expect(await apply.isDisabled()).toBe(true);
      expect(await note.isVisible()).toBe(true);
      expect(await note.textContent()).toBe(workflow.guidance);
      expect((await note.textContent())?.includes((await reset.textContent()) ?? "")).toBe(true);
      expect((await input.getAttribute("aria-describedby"))?.split(" ")).toContain("ifc-column-unit-note");
      expect((await exactExport(page)).toString()).toBe(before);
      await reset.click();
      await reset.waitFor({ state: "hidden" });
      expect(await note.isVisible()).toBe(false);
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
