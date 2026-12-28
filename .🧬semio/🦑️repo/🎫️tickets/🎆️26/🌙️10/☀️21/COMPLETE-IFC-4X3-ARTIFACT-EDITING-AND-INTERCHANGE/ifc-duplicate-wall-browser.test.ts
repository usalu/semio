import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("duplicating an IFC wall places an independently editable occurrence in the same storey", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(vector.schema);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    for (const [field, input] of Object.entries(vector.first)) await page.locator("#wall-" + field).fill(String(input));
    const save = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.locator("#wall-create").click();
    const original = await save();
    const entity = page.locator("#entity"), sourceId = await entity.inputValue();
    const search = page.locator("#entity-search");
    await search.fill(vector.first.name);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.endsWith(" / 1"));
    await page.locator("#duplicate-wall summary").click({ timeout: 5000 });
    await page.locator("#duplicate-wall-x").fill("2");
    await page.locator("#duplicate-wall-y").fill("1");
    await page.locator("#duplicate-wall-apply").click();
    const copied = await save();
    const copyId = await entity.inputValue();
    expect(copyId).not.toBe(sourceId);
    expect(await search.inputValue()).toBe(vector.first.name);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.endsWith(" / 2"));
    expect(await entity.locator("option").filter({ hasText: "IFCWALL" }).count()).toBe(2);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-duplication-browser.ifc"), copied);
    const inspect = page.locator("#inspect-geometry"), depth = page.locator("#extrusion-depth");
    await inspect.click();
    await depth.waitFor();
    expect(await depth.inputValue()).toBe("3");
    await depth.fill("4.25");
    await page.locator("#extrusion-apply").click();
    expect(await save()).not.toEqual(copied);
    await entity.selectOption(sourceId);
    await inspect.click();
    await depth.waitFor();
    expect(await depth.inputValue()).toBe("3");
    await page.locator("#undo").click();
    expect(await save()).toEqual(copied);
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    await page.locator("#redo").click();
    expect(await save()).toEqual(copied);
    expect(await entity.inputValue()).toBe(copyId);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
