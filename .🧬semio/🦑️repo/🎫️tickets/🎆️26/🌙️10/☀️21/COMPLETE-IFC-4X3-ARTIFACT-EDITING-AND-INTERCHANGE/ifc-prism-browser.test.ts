import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-prism-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("native IFC slab and column authoring retains placement, selection and independent history", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(scenario.schema);
    await page.locator("#new-document").click();
    const blank = await readDownload(), entity = page.locator("#entity"), kind = page.locator("#prism-kind");
    await page.locator("#wall-authoring summary").click();
    await kind.waitFor({ timeout: 5000 });
    expect(await kind.inputValue()).toBe("wall");
    const states: Buffer[] = [];
    for (const shape of scenario.shapes) {
      await kind.selectOption(shape.kind);
      for (const [index, field] of ["length", "thickness", "height"].entries()) {
        expect(Number(await page.locator("#wall-" + field).inputValue())).toBe(shape.defaults[index]);
      }
      for (const [field, value] of Object.entries(shape.fields)) await page.locator("#wall-" + field).fill(String(value));
      if (shape.kind === "slab") {
        await kind.selectOption("column");
        await kind.selectOption("slab");
        expect(await page.locator("#wall-name").inputValue()).toBe(shape.fields.name);
        expect(Number(await page.locator("#wall-length").inputValue())).toBe(shape.fields.length);
      }
      await page.locator("#wall-create").click();
      const exported = await readDownload();
      expect(exported.toString()).toContain("#" + shape.id + "=" + shape.entity + "(");
      expect(await entity.inputValue()).toBe(String(shape.id));
      expect(await page.locator("#name").inputValue()).toBe(shape.fields.name);
      states.push(exported);
    }
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-authored-prism-browser.ifc"), states[1]!);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(states[0]);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(blank);
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(states[0]);
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(states[1]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
