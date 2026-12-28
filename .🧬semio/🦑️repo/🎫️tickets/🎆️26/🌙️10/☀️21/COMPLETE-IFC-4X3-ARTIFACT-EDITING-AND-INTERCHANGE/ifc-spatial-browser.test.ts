import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-multiple-wall-authoring.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("the spatial browser follows native containment and remains current through IFC edits", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(vector.schema);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").click();
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    const add = async (value: typeof vector.first) => {
      for (const [field, input] of Object.entries(value)) await page.locator("#wall-" + field).fill(String(input));
      await page.locator("#wall-create").click();
      return download();
    };
    const original = await add(vector.first);
    await page.locator("#spatial-open").click({ timeout: 5000 });
    const rows = page.locator("#spatial-rows");
    const selected = (id: number) => rows.locator(`[data-spatial-select="${id}"]`);
    const drill = (kind: string) => rows.locator("li").filter({ hasText: kind }).locator("[data-spatial-open]").click();
    for (const kind of ["IFCPROJECT", "IFCSITE", "IFCBUILDING", "IFCBUILDINGSTOREY"]) await drill(kind);
    const first = selected(vector.walls[0]!);
    expect(await first.textContent()).toContain(vector.first.name);
    await first.focus();
    await page.keyboard.press("Enter");
    expect(await page.locator("#entity").inputValue()).toBe(String(vector.walls[0]));
    expect(await page.locator("#name").inputValue()).toBe(vector.first.name);
    expect(await first.getAttribute("aria-current")).toBe("true");
    expect(await download()).toEqual(original);

    const withTwo = await add(vector.second);
    const second = selected(vector.walls[1]!);
    await second.waitFor();
    expect(await second.textContent()).toContain(vector.second.name);
    await first.click();
    await page.locator("#name").fill("Renamed in the storey");
    await page.locator("#apply").click();
    await page.waitForFunction(id => document.querySelector(`[data-spatial-select="${id}"]`)?.textContent?.includes("Renamed in the storey"), vector.walls[0]);
    await page.locator("#undo").click();
    expect(await download()).toEqual(withTwo);
    await page.locator("#undo").click();
    expect(await download()).toEqual(original);
    await second.waitFor({ state: "detached" });
    await page.locator("#redo").click();
    expect(await download()).toEqual(withTwo);
    await second.waitFor();
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-spatial-authored.ifc"), withTwo);
    await page.locator("#spatial-up").click();
    expect(await rows.textContent()).toContain("IFCBUILDINGSTOREY");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("spatial page navigation bounds the controls and selects a late occurrence", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    const sample = await readFile(join(directory, "wall.ifc"), "utf8");
    const walls = Array.from({ length: 130 }, (_, index) =>
      `#${1000 + index}=IFCWALL('0${String(index).padStart(21, "0")}',$,'Wand ${index + 1}',$,$,$,$,$,.NOTDEFINED.);`);
    const source = sample.replace(/ENDSEC;\nEND-ISO/u, walls.join("\n") + "\nENDSEC;\nEND-ISO");
    await page.locator("#file").setInputFiles({ name: "many.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source) });
    await page.locator("#spatial-open").click();
    const rows = page.locator("#spatial-rows li");
    await rows.first().waitFor();
    expect(await rows.count()).toBe(64);
    await page.locator("#spatial-next").click();
    expect(await rows.count()).toBe(64);
    await page.locator("#spatial-next").click();
    expect(await rows.count()).toBe(4);
    expect(await page.locator("#spatial-next").isDisabled()).toBe(true);
    const last = page.locator("[data-spatial-select='1129']");
    await last.click();
    expect(await page.locator("#entity").inputValue()).toBe("1129");
    expect(await page.locator("#name").inputValue()).toBe("Wand 130");
    expect(await last.getAttribute("aria-current")).toBe("true");
    await page.locator("#spatial-previous").click();
    expect(await page.locator("#entity").inputValue()).toBe("1129");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
