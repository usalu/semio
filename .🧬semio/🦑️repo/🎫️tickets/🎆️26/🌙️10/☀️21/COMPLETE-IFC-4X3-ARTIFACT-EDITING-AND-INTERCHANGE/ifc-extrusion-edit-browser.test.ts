import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-extrusion-edit.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a unique extrusion depth edit updates the actual viewport and native IFC bytes", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(vector.product);
    const viewport = page.locator("#view");
    const initialPixels = await captureIfcViewport(viewport);
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const original = await download();
    const inspect = page.locator("#inspect-geometry");
    await inspect.click({ timeout: 5000 });
    const depth = page.locator("#extrusion-depth");
    await depth.waitFor();
    expect(await depth.inputValue()).toBe(String(vector.original));
    await depth.fill("0");
    await page.locator("#extrusion-apply").click();
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.startsWith("Could not complete"));
    expect(await download()).toEqual(original);
    await depth.fill(String(vector.changed));
    await page.locator("#extrusion-apply").click();
    const edited = await download();
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-extrusion.ifc"), edited);
    expect(edited).not.toEqual(original);
    expect(await captureIfcViewport(viewport)).not.toEqual(initialPixels);
    await page.locator("#undo").click();
    expect(await download()).toEqual(original);
    expect(await depth.inputValue()).toBe(String(vector.original));
    expect(await captureIfcViewport(viewport)).toEqual(initialPixels);
    await page.locator("#redo").click();
    expect(await download()).toEqual(edited);
    expect(await depth.inputValue()).toBe(String(vector.changed));
    const originalText = original.toString();
    const tail = originalText.lastIndexOf("ENDSEC;");
    const shared = originalText.slice(0, tail) + "#17=IFCWALL('0CCCCCCCCCCCCCCCCCCCCC',$,'Shared occurrence',$,$,#9,#15,$,.NOTDEFINED.);\n" + originalText.slice(tail);
    await page.locator("#file").setInputFiles({ name: "shared.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(shared) });
    await page.locator("#replace-model[open]").waitFor();
    await page.locator("#replace-model-confirm").click();
    await page.locator('#entity option[value="17"]').waitFor({ state: "attached" });
    await page.locator("#entity").selectOption(vector.product);
    await inspect.click();
    await page.waitForFunction(() => document.querySelector("#geometry-result")?.textContent?.includes("No independently editable extrusion"));
    expect(await depth.isVisible()).toBe(false);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
