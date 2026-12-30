import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
/** 📐 Proves that an existing native filling can change only its panel thickness. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-filling-depth-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

const kind = process.env.IFC_TEST_OPENING_FILLING === "door" ? "door" : "window";
const window = kind === "window";
test("edits the selected " + kind + " profile in native IFC with exact history and visible thickness", async () => {
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1200, height: 900 } });
    page.setDefaultTimeout(5000);
    const save = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    const rows = (buffer: Buffer) => new Map([...buffer.toString().matchAll(/^#(\d+)=[^\n]+;$/gm)].map(([row, id]) => [id, row]));
    const entity = page.locator("#entity"), details = page.locator("#filling-depth-edit");
    const summary = details.locator("summary"), input = details.getByLabel(window ? "Glazing thickness (m)" : "Panel thickness (m)", { exact: true });
    const apply = details.getByRole("button", { name: "Apply panel thickness", exact: true });
    const capturePanel = async () => {
      const isolate = page.locator("#isolate");
      if (await isolate.getAttribute("aria-pressed") !== "true") await isolate.click();
      await page.waitForFunction(() => document.querySelector("#isolate")?.getAttribute("aria-pressed") === "true");
      await page.locator("#frame-controls").waitFor({ state: "hidden" });
      return captureIfcViewport(page.locator("#view"));
    };
    const inspect = async () => {
      await summary.focus();
      await summary.press("Enter");
      await input.waitFor({ state: "visible" });
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    const source = await readFile(new URL("./" + plan.fixture, import.meta.url));
    await page.locator("#file").setInputFiles({ name: plan.fixture, mimeType: "application/x-ifc", buffer: source });
    await entity.selectOption(plan.opening);
    await page.locator("#opening-title").click();
    await page.locator("#opening-filling-title").click();
    if (window) await page.getByRole("radio", { name: "Window", exact: true }).check();
    await page.locator("#opening-filling-name").fill("Measured " + kind);
    await page.getByRole("button", { name: "Create " + kind, exact: true }).click();
    const before = await save();
    const filling = window ? plan.filling : "45";
    await entity.selectOption(filling);
    const originalView = await capturePanel();
    await inspect();
    expect(Number(await input.inputValue())).toBe(window ? plan.originalThickness : 0.05);
    expect(await details.textContent()).toContain("Opening #" + plan.opening);
    await apply.click();
    expect(await save()).toEqual(before);
    await input.fill(String(plan.invalidThickness));
    await apply.click();
    await page.locator("#status").getByText("Use a positive panel thickness", { exact: false }).waitFor();
    expect(await save()).toEqual(before);
    await input.fill(String(plan.editedThickness));
    await apply.click();
    await page.waitForFunction(() => !document.querySelector("#export").disabled);
    const after = await save();
    const originalRows = rows(before), updatedRows = rows(after);
    expect([...updatedRows.keys()]).toEqual([...originalRows.keys()]);
    expect([...updatedRows].filter(([id, row]) => row !== originalRows.get(id)).map(([id]) => id)).toEqual([plan.panelProfile]);
    expect(await entity.inputValue()).toBe(filling);
    expect(await capturePanel()).not.toBe(originalView);
    await page.locator("#undo").click();
    expect(await save()).toEqual(before);
    expect(await capturePanel()).toBe(originalView);
    await page.locator("#redo").click();
    expect(await save()).toEqual(after);
    await page.locator("#file").setInputFiles({ name: "edited-window.ifc", mimeType: "application/x-ifc", buffer: after });
    await awaitIfcBrowserOpen(page,"edited-window.ifc",true);
    await entity.selectOption(filling);
    await inspect();
    expect(Number(await input.inputValue())).toBe(plan.editedThickness);
    expect(await page.locator("#undo").isEnabled()).toBe(false);
    expect(await save()).toEqual(after);
    if (process.env.IFC_CAPTURE_FILLING_DEPTH === "1") {
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-filling-depth-" + kind + "-before.ifc"), before);
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-filling-depth-" + kind + "-after.ifc"), after);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
