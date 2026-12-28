import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const fixture = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/slab-openings.ifc");
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("refining native slab openings is cancellable and publishes only the completed preview", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles(fixture);
    const refine = page.locator("#refine-openings"), view = page.locator("#view");
    await refine.waitFor({ timeout: 10000 });
    await page.locator("#entity").selectOption("303");
    await page.locator("#view-direction").selectOption("top");
    await page.locator("#diagnostics summary").click();
    const findings = page.locator("#diagnostic-rows");
    await findings.getByText(/geometry\.opening-subtraction/u).first().waitFor();
    const originalPreview = await captureIfcViewport(view);
    await refine.click();
    await page.locator("#cancel").click({ timeout: 5000 });
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Cancelled"));
    expect(await captureIfcViewport(view)).toEqual(originalPreview);
    expect(await refine.isEnabled()).toBe(true);
    await refine.click();
    await refine.waitFor({ state: "hidden", timeout: 30000 });
    await page.locator("#frame-controls").waitFor({ state: "hidden", timeout: 30000 });
    expect(await captureIfcViewport(view)).not.toEqual(originalPreview);
    expect(await findings.textContent()).not.toContain("geometry.opening-subtraction");
    expect(await page.locator("#entity").inputValue()).toBe("303");
    expect(await page.locator("#view-direction").inputValue()).toBe("top");
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(await readFile(fixture));
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
