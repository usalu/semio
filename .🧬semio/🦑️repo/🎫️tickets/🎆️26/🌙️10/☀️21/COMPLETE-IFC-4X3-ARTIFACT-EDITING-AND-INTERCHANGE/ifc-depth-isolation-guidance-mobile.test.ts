/** 📱 Checks isolation recovery on a German touch viewport with Axe. */
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { chromium, devices } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import { columnQtoFixture } from "./ifc4-column-qto-fixture.ts";
import spec from "./IFC-DEPTH-ISOLATION-CASE.json";
import hidden from "./IFC-DEPTH-HIDDEN-CASE.json";

const hiddenMode = process.env.IFC_DEPTH_MOBILE_HIDDEN === "1";
const workflow = hiddenMode ? hidden.handover.de : spec.handover.de;
const release = process.env.IFC_POC_TEST_MANIFEST ?? "b1195d053e2454c3b5f5a6d3801ec1c1f760de1765eba2ee1fa832ca95c3ea83";

test("German touch depth guidance stays visible and accessible", async () => {
  expect((await inventory()).sha256).toBe(release);
  const { before, after } = columnQtoFixture("metres");
  const { origin, server } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ ...devices["iPhone 13"], acceptDownloads: true });
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({ name: "column.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(before) });
    await selectProduct(page, spec.product);
    const input = page.locator("#ifc-column-depth");
    await page.locator("#ifc-column-depth-inspect:enabled").tap();
    await input.fill(workflow.target);
    await page.locator("#ifc-column-depth-apply:enabled").waitFor();
    await page.locator(hiddenMode ? "#hide-selection:enabled" : "#isolate:enabled").tap();
    await page.locator(hiddenMode ? "#show-hidden:enabled" : "#download-preview:enabled").waitFor();
    const guidance = page.locator("#ifc-column-unit-note");
    expect(await guidance.isVisible()).toBe(true);
    expect(await guidance.textContent()).toBe(workflow.guidance);
    await page.addScriptTag({ path: resolve("node_modules/axe-core/axe.min.js") });
    const violations = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run(scope: object): Promise<{ violations: object[] }> } }).axe;
      const result = await axe.run({ include: ["#ifc-column-depth", "#ifc-column-depth-apply", "#ifc-column-unit-note", "#ifc-depth-quantity-note"] });
      return result.violations;
    });
    expect(violations).toEqual([]);
    const documentWidth = await page.evaluate(() => [document.documentElement.clientWidth, document.documentElement.scrollWidth]);
    expect(documentWidth).toEqual([390, 390]);
    await page.locator(hiddenMode ? "#show-hidden:enabled" : "#isolate:enabled").tap();
    await guidance.waitFor({ state: "hidden" });
    await input.fill(workflow.target);
    await page.locator("#ifc-column-depth-apply:enabled").tap();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(after);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);
