import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-property-browser-values.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("custom native IFC properties join one occurrence set without changing its preview", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(String(vector.object));
    const view = page.locator("#view"), section = page.locator("#section-enabled");
    await section.check();
    const clipped = await captureIfcViewport(view);
    await page.locator("#create-property summary").click({ timeout: 5000 });
    const value = page.locator("#create-property-value"), property = page.locator("#property-selector");
    const save = async () => {
      try {
        const [saved] = await Promise.all([page.waitForEvent("download", { timeout: 5000 }), page.locator("#export").click()]);
        return readFile((await saved.path())!);
      } catch (failure) {
        throw new Error("IFC download status: " + await page.locator("#status").textContent(), { cause: failure });
      }
    };
    const add = async (label: string, type: string, input: string) => {
      await page.locator("#create-property-name").fill(label);
      await page.locator("#create-property-type").selectOption(type);
      if (type === "IFCBOOLEAN") await page.locator("#create-property-boolean").selectOption(input);
      else await value.fill(input);
      await page.locator("#create-property-apply").click();
      return save();
    };
    await page.locator("#create-property-set").fill(vector.set);
    const original = await save();
    const [count, tolerance, checked] = vector.properties;
    const first = await add(count!.name, count!.type, count!.input);
    expect(await property.locator("option:checked").textContent()).toBe("Inspection · Visit count");
    expect(await page.locator("#property-number").inputValue()).toBe("7");
    const second = await add(tolerance!.name, tolerance!.type, tolerance!.input);
    expect(await property.locator("option:checked").textContent()).toBe("Inspection · Tolerance");
    expect(await page.locator("#property-number").inputValue()).toBe("1.25");
    const third = await add(checked!.name, checked!.type, checked!.input);
    expect(await property.locator("option:checked").textContent()).toBe("Inspection · Checked");
    expect(await page.locator("#property-boolean").inputValue()).toBe("T");
    expect(await add("Checked", "IFCBOOLEAN", "F")).toEqual(third);
    expect(await captureIfcViewport(view)).toEqual(clipped);
    expect(await section.isChecked()).toBe(true);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-property-authored.ifc"), third);
    const history = async (id: "undo" | "redo", verifyKeep = false) => {
      const button = page.locator("#" + id), dialog = page.locator("#diagnostic-navigation-confirm");
      await button.click();
      if (verifyKeep) {
        expect(await dialog.isVisible()).toBe(true);
        const draft = await page.locator("#create-property-name").inputValue();
        await page.locator("#diagnostic-navigation-keep").click();
        expect(await page.locator("#create-property-name").inputValue()).toBe(draft);
        expect(await save()).toEqual(third);
        await button.click();
        expect(await dialog.isVisible()).toBe(true);
      }
      if (await dialog.isVisible()) await page.locator("#diagnostic-navigation-discard").click();
    };
    await history("undo", true);
    expect(await save()).toEqual(second);
    expect(await property.locator("option").count()).toBe(2);
    await history("undo");
    expect(await save()).toEqual(first);
    await history("undo");
    expect(await save()).toEqual(original);
    expect(await property.isVisible()).toBe(false);
    for (const count of [1, 2, 3]) {
      await history("redo");
      await page.waitForFunction(count => document.querySelectorAll("#property-selector option").length === count, count);
    }
    expect(await save()).toEqual(third);
    expect(await captureIfcViewport(view)).toEqual(clipped);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
