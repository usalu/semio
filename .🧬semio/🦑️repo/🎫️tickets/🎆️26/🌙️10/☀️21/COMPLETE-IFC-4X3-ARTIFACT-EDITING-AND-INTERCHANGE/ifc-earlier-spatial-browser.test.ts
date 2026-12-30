import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-spatial-cases.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the browser opens native IFC4 and IFC2x3 hierarchies and updates renamed occurrences", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    for (const [index, fixture] of vectors.cases.entries()) {
      const source = await readFile(fixture.fixture, "utf8");
      const tail = source.lastIndexOf("ENDSEC;");
      const text = source.slice(0, tail) + fixture.additions.map(line => line + "\n").join("") + source.slice(tail);
      const filename = fixture.edition + ".ifc";
      await page.locator("#file").setInputFiles({ name: filename, mimeType: "application/x-ifc", buffer: Buffer.from(text) });
      await awaitIfcBrowserOpen(page,filename,index>0);
      await page.locator("#spatial-open").click({ timeout: 5000 });
      const beforeLeaf = fixture.parents.slice(0, 2);
      for (const [id] of beforeLeaf) await page.locator(`[data-spatial-open="${id}"]`).click();
      const id = fixture.parents[2]![0];
      const row = page.locator(`[data-spatial-select="${id}"]`);
      await row.click();
      expect(await page.locator("#entity").inputValue()).toBe(id);
      const originalLabel = await row.textContent();
      if (fixture.parents.length === 4) {
        await page.locator(`[data-spatial-open="${id}"]`).click();
        await page.locator(`[data-spatial-select="${fixture.parents[3]![0]}"]`).waitFor();
        await page.locator("#spatial-up").click();
      }
      await page.locator("#name").fill("Updated hierarchy occurrence");
      await page.locator("#apply").click();
      await page.waitForFunction(id => document.querySelector(`[data-spatial-select="${id}"]`)?.textContent?.includes("Updated hierarchy occurrence"), id);
      await page.locator("#undo").click();
      await page.waitForFunction(({ id, originalLabel }) => document.querySelector(`[data-spatial-select="${id}"]`)?.textContent === originalLabel, { id, originalLabel });
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(await readFile((await download.path())!)).toEqual(Buffer.from(text));
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
