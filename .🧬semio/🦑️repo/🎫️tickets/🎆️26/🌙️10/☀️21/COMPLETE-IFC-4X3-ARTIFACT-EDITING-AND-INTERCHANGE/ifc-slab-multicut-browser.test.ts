/** 🧱 Verifies native disjoint slab cuts through the real editor and its retained history. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-slab-cut-browser.json";
import cuts from "./ifc-slab-multicut-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("adds disjoint native slab voids and refuses an overlapping second cut", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(7500);
    const save = async () => {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await download.path())!);
    };
    const capture = async () => {
      await page.locator("#frame-controls").waitFor({ state: "hidden" });
      return captureIfcViewport(page.locator("#view"));
    };
    const rows = (buffer: Buffer) => new Map([...buffer.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row, id]) => [id, row]));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(plan.edition);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    await page.locator("#prism-kind").selectOption("slab");
    for (const [field, value] of Object.entries(plan.slab)) await page.locator("#wall-" + field).fill(String(value));
    await page.locator("#wall-create").click();
    const full = await save();
    await page.locator("#view-direction").selectOption("top");
    const fullRaster = await capture();

    const authoring = page.locator("#slab-cut-authoring"), create = authoring.getByRole("button", { name: "Create slab opening", exact: true });
    const dimensions = async (x: number) => {
      for (const [field, value] of Object.entries({ x, y: cuts.y, length: cuts.length, width: cuts.width })) {
        await authoring.locator("#slab-cut-" + field).fill(String(value));
      }
    };
    await authoring.locator("summary").click();
    await dimensions(cuts.firstX);
    await create.click();
    const once = await save(), onceRaster = await capture();
    expect(onceRaster).not.toBe(fullRaster);

    await authoring.locator("summary").click();
    await dimensions(cuts.overlapX);
    await create.click();
    await page.locator("#status").getByText("Keep the new opening separate", { exact: false }).waitFor();
    expect(await save()).toEqual(once);
    await dimensions(cuts.secondX);
    await create.click();
    const twice = await save(), twiceRaster = await capture(), twiceRows = rows(twice);
    expect(twiceRaster).not.toBe(onceRaster);
    for (const [id, row] of rows(once)) expect(twiceRows.get(id)).toBe(row);
    expect([...twiceRows.values()].filter(row => row.includes("=IFCRELVOIDSELEMENT("))).toHaveLength(2);
    expect(await page.locator("#slab-opening-navigation [data-slab-opening-select]").count()).toBe(2);

    await page.locator("#undo").click();
    expect(await save()).toEqual(once);
    expect(await capture()).toBe(onceRaster);
    await page.locator("#undo").click();
    expect(await save()).toEqual(full);
    expect(await capture()).toBe(fullRaster);
    await page.locator("#redo").click();
    expect(await save()).toEqual(once);
    await page.locator("#redo").click();
    expect(await save()).toEqual(twice);
    expect(await capture()).toBe(twiceRaster);
    if (process.env.IFC_CAPTURE_SLAB_MULTICUT === "1") {
      const captures = process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated");
      await writeFile(join(captures, "ifc-native-slab-two-cuts.ifc"), twice);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35_000);
