import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { globalIdFixture } from "./ifc-global-id-search-fixture.ts";
import vector from "./ifc-global-id-search.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("searches exact GlobalIds across IFC editions and keeps existing queries", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const query = page.locator("#entity-search"), entity = page.locator("#entity");
    for (const edition of vector.editions) {
      await page.locator("#file").setInputFiles({ name: edition + ".ifc", mimeType: "application/x-ifc", buffer: globalIdFixture(edition) });
      await page.waitForFunction(title => document.querySelector("#edition-title")?.textContent === title, edition === "IFC4X3_ADD2" ? "IFC 4.3" : edition);
      await page.waitForFunction(() => document.querySelectorAll("#entity option").length >= 4);
      for (const { input, ids } of vector.queries) {
        await query.fill(input);
        if (!ids.length) {
          await page.waitForFunction(() => document.querySelector("#search-result")?.textContent === "No matching entities");
          continue;
        }
        await page.waitForFunction(count => document.querySelector("#search-result")?.textContent?.includes(count + " / " + count), ids.length);
        for (const id of ids) expect(await entity.locator('option[value="' + id + '"]').count()).toBe(1);
        await entity.selectOption(String(ids[0]));
        expect(await entity.inputValue()).toBe(String(ids[0]));
        expect(await page.locator("#name").inputValue()).toBe(vector.rows.find(row => row.id === ids[0])!.name);
      }
      await query.fill("0AAAAAAAAAAAAAAAAAAAAA");
      await query.fill("0aAAAAAAAAAAAAAAAAAAAA");
      await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
      expect(await entity.locator('option[value="1002"]').count()).toBe(1);
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      const saved = await readFile((await download.path())!);
      expect(saved.equals(globalIdFixture(edition))).toBe(true);
      await page.locator("#file").setInputFiles({ name: "reopened-" + edition + ".ifc", mimeType: "application/x-ifc", buffer: saved });
      await page.waitForFunction(name => document.querySelector("#document-filename")?.textContent === name, "reopened-" + edition + ".ifc");
      await query.fill("0aAAAAAAAAAAAAAAAAAAAA");
      await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
      await entity.selectOption("1002");
      expect(await page.locator("#name").inputValue()).toBe("Beta");
      await query.fill("");
    }
    await page.locator("#language").selectOption("de");
    expect(await page.locator("#search-label").textContent()).toContain("GlobalId");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
