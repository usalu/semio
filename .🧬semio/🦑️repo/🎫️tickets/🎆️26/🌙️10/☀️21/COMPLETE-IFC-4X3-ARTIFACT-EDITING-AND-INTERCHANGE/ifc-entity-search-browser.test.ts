import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeEntitySearchFixture } from "./ifc-entity-search-fixture.ts";
import vector from "./ifc-entity-search.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("IFC entity search bounds options and preserves the selected entity across pages", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const content = await makeEntitySearchFixture(join(directory, "wall.ifc"));
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const entity = page.locator("#entity"), query = page.locator("#entity-search");
    const name = page.locator("#name"), next = page.locator("#search-next"), previous = page.locator("#search-previous");
    await page.locator("#file").setInputFiles({ name: "many-entities.ifc", mimeType: "application/x-ifc", buffer: content });
    await entity.selectOption(String(vector.baseEntityId));
    expect(await entity.locator("option").count()).toBeLessThanOrEqual(vector.optionMaximum);
    await next.click();
    expect(await entity.inputValue()).toBe(String(vector.baseEntityId));
    expect(await name.inputValue()).toBe(vector.baseEntityName);
    await entity.selectOption(String(vector.desiredId));
    expect(await name.inputValue()).toBe(vector.desiredName);
    await previous.click();
    expect(await entity.inputValue()).toBe(String(vector.desiredId));
    await query.fill("#" + vector.baseEntityId);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
    await entity.selectOption(String(vector.baseEntityId));
    await query.fill(vector.desiredName.toLowerCase());
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.includes("1 / 1"));
    await entity.selectOption(String(vector.desiredId));
    expect(await name.inputValue()).toBe(vector.desiredName);
    await query.fill("entry that does not exist");
    expect(await page.locator("#search-result").textContent()).toBe("No matching entities");
    expect(await entity.inputValue()).toBe(String(vector.desiredId));
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
