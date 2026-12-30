import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import scenario from "./ifc-empty-storey-authoring.json";
import dimensions from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("a vacant native IFC storey receives its first wall and spatial relation together", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(dimensions.schema);
    await page.locator("#new-document").click();
    const author = page.locator("#wall-authoring"), entity = page.locator("#entity");
    const save = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const add = async (value: typeof dimensions.first) => {
      if (!await author.evaluate((node: HTMLDetailsElement) => node.open)) await author.locator("summary").click({ timeout: 5000 });
      for (const [field, input] of Object.entries(value)) await page.locator("#wall-" + field).fill(String(input));
      await page.locator("#wall-create").click();
      return save();
    };
    const original = (await add(dimensions.first)).toString("utf8");
    const empty = Buffer.from(original.split("\n").filter(line =>
      ![scenario.priorWall, scenario.priorRelation].some(id => line.startsWith("#" + id + "="))).join("\n"));
    expect(original).toContain("#" + scenario.retainedThrough + "=IFCRELAGGREGATES");
    await page.locator("#file").setInputFiles({ name: "vacant-storey.ifc", mimeType: "application/x-ifc", buffer: empty });
    await awaitIfcBrowserOpen(page,"vacant-storey.ifc",true);
    await entity.locator("option").filter({ hasText: "IFCBUILDINGSTOREY" }).waitFor({ state: "attached" });
    expect(await save()).toEqual(empty);
    const authored = await add({ ...dimensions.second, name: scenario.name });
    expect(await entity.inputValue()).toBe(String(scenario.nextWall));
    expect(await page.locator("#name").inputValue()).toBe(scenario.name);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-vacant-storey-authored.ifc"), authored);
    await page.locator("#undo").click();
    expect(await save()).toEqual(empty);
    await page.locator("#redo").click();
    expect(await save()).toEqual(authored);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30000);
