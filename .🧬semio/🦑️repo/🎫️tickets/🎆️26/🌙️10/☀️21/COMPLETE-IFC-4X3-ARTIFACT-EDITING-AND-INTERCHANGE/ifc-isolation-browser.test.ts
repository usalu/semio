import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-isolation.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("isolating a real IFC product fits its geometry, restores the view and preserves export", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles(resolve(vector.fixture));
    const viewport = page.locator("#view"), selector = page.locator("#entity"), button = page.locator("#isolate");
    const rendered = async () => {
      await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
      return captureIfcViewport(viewport);
    };
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await selector.selectOption(vector.selected);
    await page.locator("#left").click();
    const entireModel = await rendered();
    const source = await download();
    await button.click({ timeout: 5000 });
    await page.waitForFunction(label => document.querySelector("#status")?.textContent?.includes(label), vector.label);
    expect(await button.getAttribute("aria-pressed")).toBe("true");
    const isolated = await rendered();
    expect(isolated).not.toEqual(entireModel);
    expect(await download()).toEqual(source);
    expect(await selector.inputValue()).toBe(vector.selected);
    await button.click();
    expect(await rendered()).toEqual(entireModel);
    expect(await button.getAttribute("aria-pressed")).toBe("false");
    await button.click();
    await page.waitForFunction(label => document.querySelector("#status")?.textContent?.includes(label), vector.label);
    await selector.selectOption(vector.other);
    expect(await button.getAttribute("aria-pressed")).toBe("false");
    expect(await page.locator("#status").textContent()).not.toContain(vector.label);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
