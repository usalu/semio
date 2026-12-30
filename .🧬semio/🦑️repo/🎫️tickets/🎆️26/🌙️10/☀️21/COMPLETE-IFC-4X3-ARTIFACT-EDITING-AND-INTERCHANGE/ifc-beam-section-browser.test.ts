import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import {makeIfcSectionFixtureBytes} from "./ifc-section-fixture.ts";
/** 🔲 Exercises native beam section editing and one-step history in the editor. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium, type Browser } from "playwright";
import vector from "./ifc-beam-section-cases.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated", "poc-beam-section-dimensions"));
const captures = resolve(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("beam dimensions survive language change, export, and one undo and redo", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(7500);
    const before = await makeIfcSectionFixtureBytes("beam","plain");
    const open = async (name: string, buffer: Buffer, replace=false) => {
      await page.locator("#file").setInputFiles({ name, mimeType: "application/x-ifc", buffer });
      await awaitIfcBrowserOpen(page,name,replace);
      await page.locator("#entity").selectOption("41");
      await page.locator("#inspect-geometry").click();
      await page.locator("#beam-section-fields").waitFor();
    };
    const download = async () => {
      const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await file.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.waitForFunction(() => typeof document.querySelector<HTMLInputElement>("#file")?.onchange === "function");
    await open("beam-sections.ifc", before);
    const length = page.locator("#extrusion-depth");
    const width = page.locator("#beam-section-width");
    const height = page.locator("#beam-section-height");
    const dimensions = () => Promise.all([length, width, height].map(field => field.inputValue()));
    expect(await dimensions()).toEqual(Object.values(vector.before).map(String));
    expect(await page.getByText("The section origin stays fixed when dimensions change.").isVisible()).toBe(true);
    await length.fill(String(vector.after.length));
    await width.fill(String(vector.after.width));
    await height.fill(String(vector.after.height));
    await page.locator("#language").selectOption("de");
    expect(await dimensions()).toEqual(Object.values(vector.after).map(String));
    expect(await page.getByLabel("Querschnittshöhe (Modelleinheiten)", { exact: true }).inputValue()).toBe(String(vector.after.height));
    await page.getByRole("button", { name: "Abmessungen übernehmen", exact: true }).click();
    const after = await download();
    expect(after).not.toEqual(before);
    await page.locator("#undo").click();
    expect(await download()).toEqual(before);
    await page.locator("#redo").click();
    expect(await download()).toEqual(after);
    await open("resized-beam.ifc", after, true);
    expect(await dimensions()).toEqual(Object.values(vector.after).map(String));
    await page.setViewportSize({ width: 390, height: 844 });
    await page.addScriptTag({ path: createRequire(import.meta.url).resolve("axe-core") });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    const violations = await page.evaluate(async () => {
      const { axe } = window as unknown as { axe: { run(): Promise<{ violations: { id: string }[] }> } };
      return (await axe.run()).violations.map(violation => violation.id);
    });
    expect(violations).toEqual([]);
    await writeFile(join(captures, "ifc-beam-section-browser.ifc"), after);
  } finally {
    try { await browser?.close(); }
    finally { await closeStaticSite(server); }
  }
}, 35000);
