import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
/** 🧹 Checks direct assignment removal and preservation of the reusable material. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import scene from "./ifc-material-authoring-browser.json";
import plan from "./ifc-material-remove-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("removes one direct material association while preserving exact IFC source, material and geometry", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const source = (await readFile(join(candidate, "wall.ifc"), "utf8"))
      .replace("ENDSEC;\nEND-ISO", scene.existingScene.join("\n") + "\nENDSEC;\nEND-ISO");
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const load = async (text: string, name: string, replace = false) => {
      await page.locator("#file").setInputFiles({name, mimeType:"application/x-ifc", buffer:Buffer.from(text)});
      await awaitIfcBrowserOpen(page,name,replace);
    };
    const formTitle = page.locator("#material-create-title");
    const remove = page.getByRole("button", { name: "Remove material assignment", exact: true });
    const inspect = page.locator("#inspect-materials");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await load(source,"material-removal.ifc");
    await page.locator("#entity").selectOption(String(plan.product));
    await inspect.click();
    const previous = await captureIfcViewport(page.locator("#view"));
    await formTitle.getByText("Replace material", { exact: true }).click();
    await remove.click({ timeout: 3000 });
    const actual = await save();
    expect(actual.toString()).toBe(source.replace(plan.associationRecord, ""));
    expect(await captureIfcViewport(page.locator("#view"))).toEqual(previous);
    expect(await formTitle.textContent()).toBe("Assign material");
    expect(await remove.isVisible()).toBe(false);
    await page.locator("#undo").click();
    expect((await save()).toString()).toBe(source);
    await page.locator("#redo").click();
    expect(await save()).toEqual(actual);
    if (process.env.IFC_CAPTURE_MATERIAL_REMOVE === "1") {
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-material-remove-browser.ifc"), actual);
    }
    const shared = source.replace(plan.associationRecord, plan.associationRecord.replace("(#" + plan.product + ")", "(#" + plan.product + ",#" + plan.adjacentProduct + ")"));
    await load(shared,"material-shared.ifc",true);
    await page.locator("#entity").selectOption(String(plan.product));
    await inspect.click();
    await page.locator("#material-rows button").first().waitFor({ state: "visible" });
    expect(await page.locator("#create-material-assignment").isVisible()).toBe(false);
    expect(await remove.isVisible()).toBe(false);
    expect((await save()).toString()).toBe(shared);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
