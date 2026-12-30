import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium, type Browser, type Page } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import typePreview from "./ifc-type-preview-browser.json";
import textFields from "./ifc-text-fields.json";
import documentName from "./ifc-document-name.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

async function downloadIfc(page: Page): Promise<Buffer> {
  const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
  expect(download.suggestedFilename()).toMatch(/\.ifc$/u);
  return readFile((await download.path())!);
}

test("the browser serializes Apply and Export and retains the last valid wall", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    const entity = page.locator("#entity");
    await entity.selectOption("16");
    const name = page.locator("#name");
    expect(await name.inputValue()).toBe("Demo Wall");

    const initialPreview = await page.locator("#view").screenshot();
    await page.locator("#right").click();
    expect((await page.locator("#view").screenshot()).equals(initialPreview)).toBe(false);

    await name.fill("Proof wall name");
    const blocked = await page.evaluate(() => {
      (document.querySelector("#apply") as HTMLButtonElement).click();
      const exportButton = document.querySelector("#export") as HTMLButtonElement;
      const disabled = exportButton.disabled;
      exportButton.click();
      return disabled;
    });
    expect(blocked).toBe(true);
    const bytes = await downloadIfc(page);
    expect(bytes.toString("utf8")).toContain("Proof wall name");
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-wall.ifc"), bytes);

    await page.locator("#file").setInputFiles({ name: "roundtrip.ifc", mimeType: "application/x-ifc", buffer: bytes });
    await awaitIfcBrowserOpen(page,"roundtrip.ifc",true);
    await entity.selectOption("16");
    expect(await name.inputValue()).toBe("Proof wall name");

    await page.evaluate(() => {
      (document.querySelector("#name") as HTMLInputElement).value = "x".repeat(300);
      (document.querySelector("#apply") as HTMLButtonElement).click();
    });
    await page.waitForFunction(() => document.querySelector("#status")?.textContent?.includes("Could not complete"));
    expect(await downloadIfc(page)).toEqual(bytes);

    const scalarName = "🚧".repeat(255);
    await name.fill(scalarName);
    expect(await name.inputValue()).toBe(scalarName);
    await page.locator("#apply").click();
    const unicodeBytes = await downloadIfc(page);
    expect(unicodeBytes.length).toBeGreaterThan(4096);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-unicode.ifc"), unicodeBytes);
    await page.locator("#file").setInputFiles({ name: "unicode.ifc", mimeType: "application/x-ifc", buffer: unicodeBytes });
    await awaitIfcBrowserOpen(page,"unicode.ifc",true);
    await entity.selectOption("16");
    expect(await name.inputValue()).toBe(scalarName);
    expect(await downloadIfc(page)).toEqual(unicodeBytes);

    let downloadCount = 0;
    page.on("download", () => { downloadCount++; });
    await page.evaluate(() => {
      (document.querySelector("#export") as HTMLButtonElement).click();
      (document.querySelector("#cancel") as HTMLButtonElement).click();
    });
    await page.waitForFunction(() => document.querySelector("#status")?.textContent === "Cancelled");
    expect(downloadCount).toBe(0);
    expect(await downloadIfc(page)).toEqual(unicodeBytes);
    expect(errors).toEqual([]);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);

test("the IFC document name and entity name share one reversible history", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    await page.locator("#metadata summary").click();
    const title = page.locator("#document-name"), name = page.locator("#name");
    const original = await downloadIfc(page);
    expect(await title.inputValue()).toBe(documentName.original);
    await title.fill(documentName.edited);
    await page.locator("#document-apply").click();
    const renamed = await downloadIfc(page);
    expect(renamed).not.toEqual(original);
    expect(await name.inputValue()).toBe(documentName.geometryName);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-document-name.ifc"), renamed);
    await name.fill(documentName.geometryEdit);
    await page.locator("#apply").click();
    const amended = await downloadIfc(page);
    expect(amended).not.toEqual(renamed);
    await page.locator("#undo").click();
    expect(await downloadIfc(page)).toEqual(renamed);
    expect(await title.inputValue()).toBe(documentName.edited);
    await page.locator("#undo").click();
    expect(await downloadIfc(page)).toEqual(original);
    expect(await title.inputValue()).toBe(documentName.original);
    await page.locator("#redo").click();
    expect(await downloadIfc(page)).toEqual(renamed);
    await page.locator("#file").setInputFiles({ name: "reopen.ifc", mimeType: "application/x-ifc", buffer: renamed });
    await page.locator("#entity").selectOption("16");
    expect(await title.inputValue()).toBe(documentName.edited);
    expect(await name.inputValue()).toBe(documentName.geometryName);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);

test("declared IFC text fields support exact edits, unset and independent undo", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption(textFields.entity);
    const field = page.locator("#field");
    const editor = page.locator("#name");
    const clear = page.locator("#unset");
    expect(await field.locator("option").evaluateAll(options => options.map(option => (option as HTMLOptionElement).value))).toEqual(Object.keys(textFields.fields));
    for (const key of ["description", "objectType", "tag"] as const) {
      await field.selectOption(key);
      expect(await clear.isDisabled()).toBe(true);
      await editor.fill(textFields.fields[key]);
      await page.locator("#apply").click();
      await clear.waitFor();
      await page.waitForFunction(() => !document.querySelector<HTMLButtonElement>("#unset")?.disabled);
      expect(await editor.inputValue()).toBe(textFields.fields[key]);
    }
    const revised = await downloadIfc(page);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "prototype-text-fields.ifc"), revised);
    await clear.click();
    const cleared = await downloadIfc(page);
    expect(cleared).not.toEqual(revised);
    expect(await editor.inputValue()).toBe("");
    expect(await clear.isDisabled()).toBe(true);
    await page.locator("#undo").click();
    expect(await downloadIfc(page)).toEqual(revised);
    await page.locator("#redo").click();
    expect(await downloadIfc(page)).toEqual(cleared);
    await page.locator("#file").setInputFiles({ name: "multi-field-edit.ifc", mimeType: "application/x-ifc", buffer: revised });
    await awaitIfcBrowserOpen(page,"multi-field-edit.ifc",true);
    await page.locator("#entity").selectOption(textFields.entity);
    for (const [key, value] of Object.entries(textFields.fields)) {
      await field.selectOption(key);
      expect(await editor.inputValue()).toBe(value);
    }
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);

test("unplaced type geometry opens explicitly without changing the saved IFC", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const toggle = page.locator("#type-preview");
    const entity = page.locator("#entity");
    const status = page.locator("#status");
    const canvas = page.locator("#view");
    const drawnPixels = () => canvas.evaluate((surface: HTMLCanvasElement) => {
      const { width, height } = surface;
      const pixels = surface.getContext("2d")!.getImageData(0, 0, width, height).data;
      let drawn = 0;
      for (let index = 3; index < pixels.length; index += 4) if (pixels[index]) drawn++;
      return drawn;
    });
    await page.locator("#sample").click();
    await entity.selectOption("16");
    expect(await toggle.isVisible()).toBe(false);
    await page.locator("#file").setInputFiles(typePreview.fixture);
    await entity.selectOption(typePreview.typeId);
    expect(await entity.locator("option:checked").textContent()).toContain(typePreview.typeLabel);
    expect(await status.textContent()).toContain(typePreview.labels.englishModel);
    await page.waitForFunction(() => {
      const surface = document.querySelector<HTMLCanvasElement>("#view")!;
      const { width, height } = surface;
      return !surface.getContext("2d")!.getImageData(0, 0, width, height).data.some(value => value !== 0);
    });
    const before = await downloadIfc(page);
    expect(await toggle.textContent()).toBe(typePreview.labels.buttonOpen);
    await page.evaluate(() => {
      document.querySelector<HTMLButtonElement>("#type-preview")!.click();
      document.querySelector<HTMLButtonElement>("#cancel")!.click();
    });
    await page.waitForFunction(expected => document.querySelector("#status")?.textContent === expected, typePreview.labels.englishCancelled);
    expect(await drawnPixels()).toBe(0);
    await toggle.click();
    await page.waitForFunction(expected => document.querySelector("#status")?.textContent?.startsWith(expected), typePreview.labels.englishPreview);
    await canvas.screenshot();
    expect(await drawnPixels()).toBeGreaterThan(typePreview.minimumDrawnPixels);
    expect(await toggle.textContent()).toBe(typePreview.labels.buttonClose);
    expect(await downloadIfc(page)).toEqual(before);
    await page.locator("#language").selectOption("de");
    expect(await status.textContent()).toContain(typePreview.labels.germanPreview);
    await toggle.click();
    await canvas.screenshot();
    expect(await drawnPixels()).toBe(0);
    expect(await downloadIfc(page)).toEqual(before);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);

test("undo and redo publish exact IFC revisions and reset on a new file", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const undo = page.locator("#undo");
    const redo = page.locator("#redo");
    const name = page.locator("#name");
    const waitName = (expected: string) => page.waitForFunction(value => document.querySelector<HTMLInputElement>("#name")?.value === value && !document.querySelector<HTMLButtonElement>("#apply")?.disabled, expected);
    const edit = async (value: string) => {
      await name.fill(value);
      await page.locator("#apply").click();
      await waitName(value);
    };
    expect(await undo.isDisabled()).toBe(true);
    expect(await redo.isDisabled()).toBe(true);
    const before = await downloadIfc(page);
    await edit("New wall name");
    const after = await downloadIfc(page);
    expect(after).not.toEqual(before);
    await undo.click();
    await waitName("Demo Wall");
    expect(await downloadIfc(page)).toEqual(before);
    await redo.click();
    await waitName("New wall name");
    expect(await downloadIfc(page)).toEqual(after);
    await undo.click();
    await waitName("Demo Wall");
    await edit("Alternate wall name");
    expect(await redo.isDisabled()).toBe(true);
    await page.locator("#file").setInputFiles({ name: "wall-reopen.ifc", mimeType: "application/x-ifc", buffer: after });
    await awaitIfcBrowserOpen(page,"wall-reopen.ifc",true);
    await page.locator("#entity").selectOption("16");
    await waitName("New wall name");
    expect(await undo.isDisabled()).toBe(true);
    expect(await redo.isDisabled()).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
}, 120000);
