import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeIfcTextPropertyFixture } from "./ifc-text-property-fixture.ts";
import vector from "./ifc-text-property-edit.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the IFC property editor changes a typed single value and preserves shared property data", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const entity = page.locator("#entity"), file = page.locator("#file");
    const inspect = page.locator("#inspect-properties"), property = page.locator("#property-selector"), value = page.locator("#property-value");
    const original = await makeIfcTextPropertyFixture(join(directory, "wall.ifc"));
    const shared = await makeIfcTextPropertyFixture(join(directory, "wall.ifc"), true);
    const open = async (buffer: Buffer, name: string, replacing = false) => {
      await file.setInputFiles({ name, mimeType: "application/x-ifc", buffer });
      await awaitIfcBrowserOpen(page,name,replacing);
      await entity.selectOption(vector.product);
      await inspect.click({ timeout: 5000 });
      await property.selectOption(String(vector.property));
    };
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await open(original, "properties.ifc");
    expect(await property.locator("option:checked").textContent()).toContain(vector.setName + " · " + vector.name);
    expect(await value.inputValue()).toBe(vector.original);
    const before = await download();
    await value.fill(vector.edited);
    await page.locator("#property-apply").click();
    const changed = await download();
    expect(changed.toString()).toContain("IFCIDENTIFIER('" + vector.edited + "')");
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-property-original.ifc"), original);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-property-edited.ifc"), changed);
    await page.locator("#undo").click();
    expect(await download()).toEqual(before);
    expect(await value.inputValue()).toBe(vector.original);
    await page.locator("#redo").click();
    expect(await download()).toEqual(changed);
    await open(changed, "edited-properties.ifc", true);
    expect(await value.inputValue()).toBe(vector.edited);
    await open(shared, "shared-properties.ifc");
    expect(await value.inputValue()).toBe(vector.original);
    expect(await page.locator("#property-apply").isDisabled()).toBe(true);
    expect(await page.locator("#property-status").textContent()).toContain("Shared property");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
