import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-material-inspector-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the selected IFC wall browses direct and type material sources and retains the original IFC", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = await readFile(scenario.path);
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "wall-extruded-solid.ifc", mimeType: "application/x-ifc", buffer: source });
    await page.locator("#entity").selectOption(scenario.wall);
    await page.locator("#inspect-materials").click({ timeout: 5000 });
    const listing = page.locator("#material-rows button"), panel = page.locator("#material-view"), back = page.locator("#material-back");
    await listing.first().waitFor({ state: "visible" });
    const assignments = await listing.allTextContents();
    expect(assignments).toHaveLength(2);
    expect(assignments[0]).toContain("Occurrence");
    expect(assignments[0]).toContain("#" + scenario.directRelation);
    expect(assignments[1]).toContain("Type");
    expect(assignments[1]).toContain("#" + scenario.typeRelation);
    expect(assignments[1]).toContain("via #" + scenario.typeDefinitionRelation);
    await listing.nth(0).click();
    expect(await page.locator("#material-title").textContent()).toContain("#" + scenario.usage);
    await listing.first().click();
    expect(await page.locator("#material-title").textContent()).toContain("#" + scenario.layerSet);
    expect(await listing.evaluateAll(buttons => buttons.map(button => button.getAttribute("data-material-id")))).toEqual(scenario.layers);
    await listing.filter({ hasText: "#" + scenario.airLayer }).click();
    expect(await panel.textContent()).toContain(scenario.airThickness);
    expect(await listing.allTextContents()).toEqual([expect.stringContaining("No material assigned")]);
    await back.click();
    expect(await page.locator("#material-title").textContent()).toContain("#" + scenario.layerSet);
    const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
    expect(await readFile((await download.path())!)).toEqual(source);
    await page.locator("#entity").selectOption("300");
    expect(await page.locator("#inspect-materials").getAttribute("aria-expanded")).toBe("false");
    await page.locator("#inspect-materials").click();
    await listing.first().waitFor({ state: "visible" });
    expect(await listing.allTextContents()).toEqual([expect.stringContaining("Type · #" + scenario.typeRelation)]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
