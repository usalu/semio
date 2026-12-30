import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-edition-preview.json";
import names from "./ifc-edition-name-edit.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("IFC4 and IFC2x3 use their own worker projection and retain original bytes", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const file = page.locator("#file");
    const view = page.locator("#view");
    for (const vector of vectors) {
      await file.setInputFiles(vector.fixture);
      await page.waitForFunction(schema => document.querySelector("h1")?.textContent === schema || document.querySelector("#status")?.textContent?.startsWith("Could not complete"), vector.schema);
      expect(await page.locator("h1").textContent()).toBe(vector.schema);
      await page.locator("#entity").selectOption(vector.entityId);
      expect(await page.locator("#name").inputValue()).toBe(vector.label);
      expect(await page.locator("#apply").isDisabled()).toBe(false);
      expect(await page.locator("#status").textContent()).toContain("Name, Description, Object type and Tag editing");
      await view.screenshot();
      const painted = await view.evaluate((canvas: HTMLCanvasElement) => {
        const rgba = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height).data;
        return rgba.reduce((count, channel, index) => count + (index % 4 === 3 && channel !== 0 ? 1 : 0), 0);
      });
      expect(painted).toBeGreaterThan(500);
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      expect(await readFile((await download.path())!)).toEqual(await readFile(vector.fixture));
    }
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    expect(await page.locator("#apply").isDisabled()).toBe(false);
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("earlier edition document names and entity names use the same history", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    for (const vector of vectors) {
      const fixture = await readFile(vector.fixture, "utf8");
      const source = "\uFEFF" + fixture.replace(/^\uFEFF/u, "").replace(/^#(\d+)/mu, "/* Keep the original STEP text. */ #$1").replace(/\r?\n/gu, "\r\n");
      await page.locator("#file").setInputFiles({ name: vector.fixture.split("/").at(-1)!, mimeType: "application/x-ifc", buffer: Buffer.from(source) });
      if (await page.locator("#replace-model").isVisible()) await page.locator("#replace-model-confirm").click();
      await page.waitForFunction(schema => document.querySelector("h1")?.textContent === schema, vector.schema);
      await page.locator("#entity").selectOption(vector.entityId);
      const metadata = page.locator("#metadata");
      if (await metadata.getAttribute("open") === null) await metadata.locator("summary").click();
      const documentName = metadata.locator("#document-name"), entityName = page.locator("#name");
      const originalDocumentName = await documentName.inputValue();
      const replacement = "Header-" + vector.schema + ".ifc";
      await documentName.fill(replacement);
      await metadata.locator("#document-apply").click();
      const renamed = await download();
      expect(await documentName.inputValue()).toBe(replacement);
      const headerEdited = source.replace(/(FILE_NAME\((?:\s|\/\*[\s\S]*?\*\/)*)'(?:''|[^'])*'/u, "$1'" + replacement + "'");
      expect(renamed).toEqual(Buffer.from(headerEdited));
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-header-" + vector.schema + ".ifc"), renamed);
      const productName = names[vector.schema as keyof typeof names];
      await entityName.fill(productName);
      await page.locator("#apply").click();
      const entityRow = new RegExp("^#" + vector.entityId + "=[^\\r\\n]+", "mu");
      const allEdited = headerEdited.replace(entityRow, row => row.replace("'" + vector.label + "'", "'" + productName + "'"));
      expect(await download()).toEqual(Buffer.from(allEdited));
      await page.locator("#undo").click();
      expect(await download()).toEqual(renamed);
      expect(await entityName.inputValue()).toBe(vector.label);
      await page.locator("#undo").click();
      expect(await download()).toEqual(Buffer.from(source));
      expect(await documentName.inputValue()).toBe(originalDocumentName);
      await page.locator("#redo").click();
      expect(await download()).toEqual(renamed);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("editing IFC4 and IFC2x3 names survives undo, redo and cancelled export", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const download = async () => {
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await saved.path())!);
    };
    for (const vector of vectors) {
      await page.locator("#file").setInputFiles(vector.fixture);
      if (await page.locator("#replace-model").isVisible()) await page.locator("#replace-model-confirm").click();
      await page.waitForFunction(schema => document.querySelector("h1")?.textContent === schema && !(document.querySelector<HTMLSelectElement>("#entity")?.disabled), vector.schema);
      await page.locator("#entity").selectOption(vector.entityId);
      const name = page.locator("#name");
      const replacement = names[vector.schema as keyof typeof names];
      await name.fill(replacement, { timeout: 5000 });
      await page.locator("#apply").click();
      const edited = await download();
      expect(edited.toString()).toContain(replacement);
      await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-edited-" + vector.schema + ".ifc"), edited);
      await page.locator("#undo").click();
      expect((await download()).toString()).toContain(vector.label);
      expect(await name.inputValue()).toBe(vector.label);
      await page.locator("#redo").click();
      expect(await download()).toEqual(edited);
      expect(await name.inputValue()).toBe(replacement);
      await page.evaluate(() => {
        document.querySelector<HTMLButtonElement>("#export")!.click();
        document.querySelector<HTMLButtonElement>("#cancel")!.click();
      });
      await page.waitForFunction(() => document.querySelector("#status")?.textContent === "Cancelled");
      expect(await download()).toEqual(edited);
      await page.locator("#file").setInputFiles({ name: "reopen.ifc", mimeType: "application/x-ifc", buffer: edited });
      await page.locator("#replace-model-confirm").click();
      await page.waitForFunction(() => !(document.querySelector<HTMLButtonElement>("#export")?.disabled) && !(document.querySelector<HTMLSelectElement>("#entity")?.disabled) && document.querySelector<HTMLButtonElement>("#undo")?.disabled);
      await page.locator("#entity").selectOption(vector.entityId);
      expect(await name.inputValue()).toBe(replacement);
      expect(await page.locator("#undo").isDisabled()).toBe(true);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);

test("cancelling an earlier-edition worker preserves the last loaded IFC", async () => {
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    let release!: () => void;
    const gate = new Promise<void>(resolve => { release = resolve; });
    const workerUrl = (url: URL) => url.pathname.endsWith("/edition-worker.js");
    await page.route(workerUrl, async route => {
      await gate;
      await route.continue().catch(() => undefined);
    });
    const requested = page.waitForRequest(request => workerUrl(new URL(request.url())));
    await page.locator("#file").setInputFiles(vectors[0]!.fixture);
    await requested;
    await page.locator("#cancel").click();
    await page.waitForFunction(() => document.querySelector("#status")?.textContent === "Cancelled");
    release();
    expect(await page.locator("h1").textContent()).toBe("IFC 4.3");
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
    await page.locator("#file").setInputFiles(vectors[0]!.fixture);
    await page.waitForFunction(() => document.querySelector("h1")?.textContent === "IFC4");
    expect(await page.locator("#status").textContent()).toContain("Name, Description, Object type and Tag editing");
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 120000);
