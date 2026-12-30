/** ⚖️ Exercise synthetic private IFC4 mass edits through the actual worker and native export. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Page } from "playwright";
import { massFixture } from "./ifc4-mass-fixture.ts";
const directory = resolve(process.env.IFC_POC_TEST_DIR ?? resolve(import.meta.dirname, "🗑️generated/ifc4-mass-a"));
const host = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite, closeStaticSite } = await import(pathToFileURL(host).href);
async function download(page: Page) { const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]); return await readFile((await file.path())!); }
test("synthetic mass uses declared gram or kilogram and exact native history", async () => {
  const { origin, server } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    for (const [mode, language, unit] of [["kilogram", "de", "kg"], ["gram", "en", "g"]]) {
      const source = Buffer.from(await massFixture(mode)), context = await browser.newContext({ acceptDownloads: true }), page = await context.newPage();
      page.setDefaultTimeout(15000);
      await page.goto(origin); await page.locator("#language").selectOption(language); await page.locator("#editor").waitFor({ state: "visible" });
      await page.locator("#file").setInputFiles({ name: "synthetic-mass.ifc", mimeType: "application/x-ifc", buffer: source });
      await page.locator("#entity-search:enabled").fill("512"); await page.locator('#entity option[value="512"]').waitFor({ state: "attached" }); await page.locator("#entity").selectOption("512");
      await page.locator("#inspect-properties").click(); await page.locator('#property-selector option[value="o:1201:1200:1197"]').waitFor({ state: "attached" });
      await page.locator("#property-selector").selectOption("o:1201:1200:1197");
      expect(await page.locator("#property-type").textContent()).toContain((language === "de" ? "Projekteinheit: " : "Project unit: ") + unit);
      await page.locator("#earlier-property-check").click(); await page.locator("#property-apply:enabled").waitFor();
      await page.locator("#property-number").fill(language === "de" ? "4,5" : "4.5");
      if (language === "de") { await page.locator("#language").selectOption("en"); expect(await page.locator("#property-number").inputValue()).toBe("4,5"); }
      await page.locator("#property-apply").click(); await page.locator("#undo:enabled").waitFor();
      const expected = Buffer.from(source.toString().replace("IFCMASSMEASURE(3.)", "IFCMASSMEASURE(45.E-1)")), edited = await download(page);
      expect(edited).toEqual(expected); if (mode === "kilogram") await writeFile(resolve(import.meta.dirname, "🗑️generated/ifc4-mass-browser.ifc"), edited);
      await page.locator("#undo").click(); await page.locator("#redo:enabled").waitFor(); expect(await download(page)).toEqual(source);
      await page.locator("#redo").click(); await page.locator("#redo:disabled").waitFor(); expect(await download(page)).toEqual(edited);
      if (mode === "kilogram") {
        await page.locator("#draft-save").click(); await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent?.includes("Local draft saved"));
        const restored = await page.context().newPage(); await restored.goto(origin); await restored.locator("#language").selectOption("en"); await restored.locator("#editor").waitFor({ state: "visible" });
        await restored.locator("#draft-resume").click(); await restored.locator("#draft-documents").selectOption({ index: 0 }); await restored.locator("#draft-revisions").selectOption({ index: 0 }); await restored.locator("#draft-open").click();
        await restored.waitForFunction(() => document.querySelector("#draft-status")?.textContent?.includes("Restored revision")); expect(await download(restored)).toEqual(edited); await restored.close();
      }
      await context.close();
    }
  } finally { await browser.close(); await closeStaticSite(server); }
}, 60000);
test("unresolved and ambiguous mass remain read-only and preserve their sources", async () => {
  const { origin, server } = await serveStaticSite(directory), browser = await chromium.launch();
  try {
    for (const mode of ["missing", "duplicate", "explicit", "milli"]) {
      const source = Buffer.from(await massFixture(mode)), page = await browser.newPage({ acceptDownloads: true });
      page.setDefaultTimeout(15000); await page.goto(origin); await page.locator("#language").selectOption("en");
      await page.locator("#editor").waitFor({ state: "visible" }); await page.locator("#file").setInputFiles({ name: "synthetic-mass.ifc", mimeType: "application/x-ifc", buffer: source });
      await page.locator("#entity-search:enabled").fill("512"); await page.locator('#entity option[value="512"]').waitFor({ state: "attached" }); await page.locator("#entity").selectOption("512");
      await page.locator("#inspect-properties").click(); await page.locator('#property-selector option[value="o:1201:1200:1197"]').waitFor({ state: "attached" }); await page.locator("#property-selector").selectOption("o:1201:1200:1197");
      expect(await page.locator("#earlier-property-check").isHidden()).toBe(true); expect(await page.locator("#property-apply").isDisabled()).toBe(true); expect(await download(page)).toEqual(source);
      await page.close();
    }
  } finally { await browser.close(); await closeStaticSite(server); }
}, 60000);
