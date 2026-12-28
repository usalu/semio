import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-delete-occurrence-browser.json";
import dimensions from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("deleting an IFC occurrence updates search and previews, then replays through local history", async () => {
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
    await page.locator("#new-edition").selectOption(dimensions.schema);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    for (const wall of [dimensions.first, dimensions.second]) {
      for (const [field, input] of Object.entries(wall)) await page.locator("#wall-" + field).fill(String(input));
      await page.locator("#wall-create").click();
    }
    const original = await readDownload();
    expect(original.toString()).toMatch(new RegExp("#" + scenario.deletionTarget + "=IFCWALL"));
    const entity = page.locator("#entity"), search = page.locator("#entity-search");
    expect(await entity.inputValue()).toBe(String(scenario.deletionTarget));
    await search.fill(scenario.search);
    await page.waitForFunction(() => document.querySelector("#search-result")?.textContent?.endsWith(" / 1"));
    const group = page.locator("#delete-occurrence");
    await group.locator("summary").click({ timeout: 5000 });
    expect(await readDownload()).toEqual(original);
    await page.locator("#delete-occurrence-apply").click();
    const removed = await readDownload();
    expect(removed.toString()).not.toContain("#" + scenario.deletionTarget + "=IFCWALL");
    expect(removed.toString()).toContain("#" + scenario.remainingWall + "=IFCWALL");
    expect(removed.toString()).toMatch(new RegExp("#" + scenario.containment + "=IFCRELCONTAINEDINSPATIALSTRUCTURE.*\\(#" + scenario.remainingWall + "\\),#" + scenario.storey + "\\);"));
    expect(await search.inputValue()).toBe(scenario.search);
    await page.waitForFunction(expected => document.querySelector("#search-result")?.textContent?.endsWith(expected), scenario.emptyMatches);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(original);
    expect(await entity.inputValue()).toBe(String(scenario.deletionTarget));
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(removed);
    await search.clear();
    await entity.selectOption(String(scenario.remainingWall));
    await group.locator("summary").click();
    await page.locator("#delete-occurrence-apply").click();
    const empty = await readDownload();
    expect(empty.toString()).not.toMatch(/=IFCWALL\(|=IFCRELCONTAINEDINSPATIALSTRUCTURE\(/);
    expect(await page.locator("#wall-authoring").isVisible()).toBe(true);
    await page.locator("#draft-save").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
    await page.reload();
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-resume").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft restored");
    expect(await readDownload()).toEqual(empty);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(removed);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 45000);
