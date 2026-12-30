import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("two authored IFC walls share the storey and independently undo and reopen", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(vector.schema);
    await page.locator("#new-document").click();
    const author = page.locator("#wall-authoring"), entity = page.locator("#entity"), name = page.locator("#name");
    await author.locator("summary").click();
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const add = async (value: typeof vector.first) => {
      for (const [field, input] of Object.entries(value)) await page.locator("#wall-" + field).fill(String(input), { timeout: 5000 });
      await page.locator("#wall-create").click();
      const bytes = await download();
      expect(await name.inputValue()).toBe(value.name);
      return bytes;
    };
    const one = await add(vector.first);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-authored-first-wall.ifc"), one);
    const two = await add(vector.second);
    expect(two).not.toEqual(one);
    expect(await entity.locator("option").filter({ hasText: "IFCWALL" }).count()).toBe(2);
    await page.locator("#undo").click();
    expect(await download()).toEqual(one);
    expect(await entity.locator("option").filter({ hasText: "IFCWALL" }).count()).toBe(1);
    await page.locator("#redo").click();
    expect(await download()).toEqual(two);
    expect(await name.inputValue()).toBe(vector.second.name);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-authored-two-walls.ifc"), two);
    await page.locator("#file").setInputFiles({ name: "two-walls.ifc", mimeType: "application/x-ifc", buffer: two });
    await awaitIfcBrowserOpen(page,"two-walls.ifc",true);
    await entity.locator("option").filter({ hasText: "IFCWALL" }).last().waitFor({ state: "attached" });
    for (const [index, wall] of [vector.first, vector.second].entries()) {
      await entity.selectOption(String(vector.walls[index]));
      expect(await name.inputValue()).toBe(wall.name);
    }
    expect(await author.isVisible()).toBe(true);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
