import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import scenario from "./ifc-material-authoring-browser.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("an unassigned occurrence authors a real IFC material in one reversible edit and keeps the preview", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = await readFile(join(directory, "wall.ifc"));
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(scenario.selected);
    const viewport = page.locator("#view"), before = await captureIfcViewport(viewport);
    await page.locator("#inspect-materials").click();
    await page.locator("#create-material-assignment summary").click({ timeout: 5000 });
    await page.locator("#material-create-name").fill(scenario.name);
    await page.locator("#material-create-apply").click();
    const actual = await readDownload(), text = actual.toString("utf8");
    expect(text).toContain("#" + scenario.material + "=IFCMATERIAL('" + scenario.name + "',$,$);");
    expect(text).toMatch(new RegExp("#" + scenario.relation + "=IFCRELASSOCIATESMATERIAL.*\\(#" + scenario.selected + "\\),#" + scenario.material + "\\);"));
    expect(await page.locator("#material-rows button").first().textContent()).toContain(scenario.name);
    expect(await page.locator("#material-create-title").getByText("Assign material", { exact: true }).isVisible()).toBe(false);
    expect(await captureIfcViewport(viewport)).toBe(before);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-material-authoring-browser.ifc"), actual);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(source);
    expect(await captureIfcViewport(viewport)).toBe(before);
    await page.locator("#redo").click();
    expect(await readDownload()).toEqual(actual);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);

test("an existing native material is assigned to another wall without copying the material", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const source = Buffer.from((await readFile(join(directory, "wall.ifc"), "utf8"))
      .replace("ENDSEC;\nEND-ISO", scenario.existingScene.join("\n") + "\nENDSEC;\nEND-ISO"));
    const page = await browser.newPage({ acceptDownloads: true });
    const readDownload = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "shared-material.ifc", mimeType: "application/x-ifc", buffer: source });
    const entity = page.locator("#entity"), inspect = page.locator("#inspect-materials");
    await entity.selectOption(scenario.selected);
    await inspect.click();
    await page.locator("#material-rows button").first().waitFor({ state: "visible" });
    expect(await page.locator("#material-create-title").getByText("Assign material", { exact: true }).isVisible()).toBe(false);
    await entity.selectOption(scenario.secondWall);
    await inspect.click();
    await page.locator("#create-material-assignment summary").click();
    await page.locator("#material-source").selectOption("existing");
    await page.locator("#material-create-existing").selectOption(scenario.existingMaterial);
    await page.locator("#material-create-apply").click();
    const actual = await readDownload(), text = actual.toString("utf8");
    expect(text.match(/=IFCMATERIAL\(/g)).toHaveLength(1);
    expect(text).toMatch(new RegExp("#" + scenario.existingNewRelation + "=IFCRELASSOCIATESMATERIAL.*\\(#" + scenario.secondWall + "\\),#" + scenario.existingMaterial + "\\);"));
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-material-existing-browser.ifc"), actual);
    await page.locator("#undo").click();
    expect(await readDownload()).toEqual(source);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 35000);
