/** 🫥 Verifies selected-body publication without dropping hidden sibling geometry. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { candidate, closeStaticSite, exactExport, inventory, openFixture, selectProduct, serveStaticSite } from "./ifc-selected-body-browser-helpers.ts";
import contract from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.json";
import schema from "./IFC-SELECTED-HIDDEN-SIBLING-CASE.schema.json";

test("limited IFC4 and IFC2X3 previews load a selected body with an unrelated hidden sibling", async () => {
  expect(new Ajv({ strict: true }).validate(schema, contract)).toBe(true);
  if (process.env.IFC_POC_TEST_MANIFEST) expect((await inventory()).sha256).toBe(process.env.IFC_POC_TEST_MANIFEST);
  const { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    for (const row of contract.cases) {
      const language = row.language as "en" | "de";
      const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1100, height: 875 } });
      page.setDefaultTimeout(30000);
      const bytes = await openFixture(page, origin, row.fixture, language);
      page.setDefaultTimeout(15000);
      expect(createHash("sha256").update(bytes).digest("hex")).toBe(row.source);
      await selectProduct(page, row.sibling);
      const hide = page.locator("#hide-selection:enabled");
      await hide.click();
      await page.locator('#hide-selection[aria-pressed="true"]:enabled').waitFor();
      await selectProduct(page, row.product);
      const load = page.locator("#selected-preview");
      expect(await load.isVisible()).toBe(true);
      expect(await load.isEnabled()).toBe(true);
      await load.focus();
      await page.keyboard.press("Enter");
      const loaded = language === "en" ? "Body loaded." : "Körper geladen.";
      await page.waitForFunction(text => document.querySelector('#selected-preview + [role="status"]')?.textContent === text, loaded);
      expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
      expect(await page.evaluate(() => document.activeElement?.id)).toBe("focus-selection");
      expect(await page.locator("#show-hidden").isVisible()).toBe(true);
      expect(await page.locator("#show-hidden").isEnabled()).toBe(true);
      const filteredExport = await exactExport(page);
      expect(filteredExport).toEqual(bytes);
      if (process.env.IFC_CAPTURE_SELECTED_FILTERED === "1") {
        const directory = resolve(import.meta.dirname, "🗑️generated/r362-selected-exports");
        await mkdir(directory, { recursive: true });
        await writeFile(resolve(directory, row.fixture), filteredExport, { flag: "wx" });
      }
      await selectProduct(page, row.sibling);
      expect(await page.locator("#hide-selection").getAttribute("aria-pressed")).toBe("true");
      expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
      await page.locator("#show-hidden:enabled").click();
      await page.locator('#hide-selection[aria-pressed="false"]:enabled').waitFor();
      await selectProduct(page, row.product);
      expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
      expect(await exactExport(page)).toEqual(bytes);
      await page.close();
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);

test("cancelled selected-body publication keeps the hidden scene and supports retry", async () => {
  const row = contract.cases[0], { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true, viewport: { width: 1100, height: 875 } });
    page.setDefaultTimeout(15000);
    await page.addInitScript(() => {
      const Native = window.Worker;
      const testWindow = window as Window & { releaseSelected?: () => void };
      let hold = true;
      window.Worker = class extends Native {
        set onmessage(handler: ((this: Worker, event: MessageEvent) => void) | null) {
          super.onmessage = handler && ((event: MessageEvent) => {
            if (hold && event.data?.kind === "selected-source") {
              hold = false;
              testWindow.releaseSelected = () => handler.call(this, event);
              return;
            }
            handler.call(this, event);
          });
        }
        get onmessage() { return super.onmessage; }
      };
    });
    const native = await openFixture(page, origin, row.fixture);
    await selectProduct(page, row.sibling);
    await page.locator("#hide-selection:enabled").click();
    await page.locator('#hide-selection[aria-pressed="true"]:enabled').waitFor();
    await selectProduct(page, row.product);
    await page.locator("#download-preview:enabled").waitFor();
    const canvas = page.locator("#view");
    const start = await canvas.evaluate((node: HTMLCanvasElement) => node.toDataURL());
    const load = page.locator("#selected-preview:enabled");
    await load.click();
    await page.waitForFunction(() => typeof (window as Window & { releaseSelected?: () => void }).releaseSelected === "function");
    await page.locator("#cancel:enabled").click();
    const status = page.locator('#selected-preview + [role="status"]');
    await page.waitForFunction(() => document.querySelector('#selected-preview + [role="status"]')?.textContent === "Loading cancelled.");
    await page.evaluate(() => (window as Window & { releaseSelected?: () => void }).releaseSelected?.());
    await page.locator("#download-preview:enabled").waitFor();
    expect(await status.textContent()).toBe("Loading cancelled.");
    expect(await load.isVisible()).toBe(true);
    expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
    expect(await canvas.evaluate((node: HTMLCanvasElement) => node.toDataURL())).toBe(start);
    expect(await exactExport(page)).toEqual(native);
    await load.click();
    await page.waitForFunction(() => document.querySelector('#selected-preview + [role="status"]')?.textContent === "Body loaded.");
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    await selectProduct(page, row.sibling);
    expect(await page.locator("#hide-selection").getAttribute("aria-pressed")).toBe("true");
    expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
    expect(await exactExport(page)).toEqual(native);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);

test("temporary removal of a hidden selected body retains its visibility preference", async () => {
  const row = contract.cases[0], { server, origin } = await serveStaticSite(candidate);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(15000);
    const original = await openFixture(page, origin, row.fixture);
    const status = '#selected-preview + [role="status"]';
    const load = async () => {
      await page.locator("#selected-preview:enabled").click();
      await page.waitForFunction(selector => document.querySelector(selector)?.textContent === "Body loaded.", status);
    };
    const hide = async () => {
      await page.locator("#hide-selection:enabled").click();
      await page.locator('#hide-selection[aria-pressed="true"]:enabled').waitFor();
    };
    await selectProduct(page, row.sibling);
    await hide();
    await selectProduct(page, row.product);
    await load();
    await hide();
    await selectProduct(page, row.next);
    await load();
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    await selectProduct(page, row.product);
    expect(await page.locator("#selected-preview").isVisible()).toBe(true);
    expect(await page.locator("#selected-preview").isDisabled()).toBe(true);
    expect(await page.locator("#focus-selection").isDisabled()).toBe(true);
    expect(await exactExport(page)).toEqual(original);
    const restore = page.locator("#show-hidden:enabled");
    await restore.click();
    await restore.waitFor({ state: "hidden" });
    await load();
    expect(await page.locator("#focus-selection").isEnabled()).toBe(true);
    expect(await exactExport(page)).toEqual(original);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);
