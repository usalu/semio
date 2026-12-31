/** 👁️ Reproduces the separate hidden-object depth restriction on exact R360. */
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";
import { candidate, closeStaticSite, exactExport, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import { columnQtoFixture } from "./ifc4-column-qto-fixture.ts";

const pin = "b1195d053e2454c3b5f5a6d3801ec1c1f760de1765eba2ee1fa832ca95c3ea83";
await readPinnedStandaloneIfcSite(candidate, pin);
const { before, after } = columnQtoFixture("metres");
const { origin, server } = await serveStaticSite(candidate);
const browser = await chromium.launch();
try {
  const page = await browser.newPage({ acceptDownloads: true });
  page.setDefaultTimeout(15000);
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles({ name: "hidden-column.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(before) });
  await selectProduct(page, 512);
  const input = page.locator("#ifc-column-depth");
  const apply = page.locator("#ifc-column-depth-apply");
  const guidance = page.locator("#ifc-column-unit-note");
  await page.locator("#ifc-column-depth-inspect:enabled").click();
  await input.fill("4.");
  await page.locator("#ifc-column-depth-apply:enabled").waitFor();
  await page.locator("#hide-selection:enabled").click();
  const reset = page.locator("#show-hidden:enabled");
  await reset.waitFor();
  assert.equal(await reset.textContent(), "Show hidden objects");
  assert.equal(await apply.isDisabled(), true);
  assert.equal(await guidance.isVisible(), false);
  assert.equal((await exactExport(page)).toString(), before);
  await reset.click();
  await reset.waitFor({ state: "hidden" });
  await input.fill("4.");
  await page.locator("#ifc-column-depth-apply:enabled").click();
  await page.locator("#undo:enabled").waitFor();
  assert.equal((await exactExport(page)).toString(), after);
  console.log(JSON.stringify({ pin, canRecover: true, blockedWhileHidden: true, recoveryGuidanceVisible: false }));
} finally {
  await browser.close();
  await closeStaticSite(server);
}
