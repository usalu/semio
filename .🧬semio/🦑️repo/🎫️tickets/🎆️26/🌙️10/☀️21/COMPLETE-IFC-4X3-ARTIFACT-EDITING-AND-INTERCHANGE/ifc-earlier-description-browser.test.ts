import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium, type Browser } from "playwright";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-earlier-description-cases.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-description-zip-v4-auth"));
const capture = resolve(process.env.IFC_DESCRIPTION_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-description-browser-captures"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("earlier edition Description edit preserves native bytes and one-event history", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    await mkdir(capture, { recursive: true });
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({ state: "visible" });
    const download = async () => {
      await expect(page.locator("#export")).toBeEnabled();
      const [saved] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      const bytes = await readFile((await saved.path())!);
      await expect(page.locator("#export")).toBeEnabled();
      return bytes;
    };
    for (const [index,row] of vectors.cases.entries()) {
      const source = await readFile(row.fixture);
      const expected = Buffer.from(source.toString("utf8").replace(row.beforeLine, row.afterLine));
      await page.locator("#file").setInputFiles(row.fixture);
      await awaitIfcBrowserOpen(page,basename(row.fixture),index>0);
      await page.waitForFunction(edition => document.querySelector("h1")?.textContent === edition, row.edition);
      await page.locator("#entity").selectOption(row.entityId);
      await page.locator("#field").selectOption("description");
      await expect(page.locator("#apply")).toBeEnabled({ timeout: 5000 });
      await expect(page.locator("#name")).toHaveValue("");
      await page.locator("#name").fill(row.after);
      await page.locator("#apply").click();
      await expect(page.locator("#undo")).toBeEnabled();
      const edited = await download();
      expect(edited).toEqual(expected);
      await writeFile(join(capture, `ifc-description-${row.edition}.ifc`), edited);
      await page.locator("#undo").click();
      await expect(page.locator("#redo")).toBeEnabled();
      await expect(page.locator("#name")).toHaveValue("");
      expect(await download()).toEqual(source);
      await page.locator("#redo").click();
      await expect(page.locator("#name")).toHaveValue(row.after);
      await expect(page.locator("#redo")).toBeDisabled();
      expect(await download()).toEqual(expected);
      await page.locator("#name").fill("x".repeat(20000));
      await page.locator("#apply").click();
      await expect(page.locator("#undo")).toBeEnabled();
      expect((await download()).toString()).toContain("x".repeat(20000));
      await page.locator("#undo").click();
      await expect(page.locator("#redo")).toBeEnabled();
      expect(await download()).toEqual(expected);
      for (const [locale, message] of [
        ["en", "Description exceeds 32,767 bytes after STEP encoding."],
        ["de", "Die Beschreibung überschreitet nach STEP-Kodierung 32.767 Byte."],
      ] as const) {
        await page.locator("#language").selectOption(locale);
        await page.locator("#field").selectOption("description");
        await page.locator("#name").fill("x".repeat(32_768));
        await page.locator("#apply").click();
        await expect(page.locator("#status")).toContainText(message);
        expect(await download()).toEqual(expected);
      }
      await page.locator("#language").selectOption("en");
      await page.locator("#undo").click();
      await expect(page.locator("#diagnostic-navigation-confirm")).toBeVisible();
      await page.locator("#diagnostic-navigation-keep").click();
      await expect(page.locator("#name")).toHaveValue("x".repeat(32_768));
      expect(await download()).toEqual(expected);
      await page.locator("#undo").click();
      await page.locator("#diagnostic-navigation-discard").click();
      await expect(page.locator("#redo")).toBeEnabled();
      expect(await download()).toEqual(source);
      expect(await page.locator("#entity").inputValue()).toBe(row.entityId);
    }
    expect(errors).toEqual([]);
  } finally { await browser?.close(); await closeStaticSite(server); }
}, 120000);
