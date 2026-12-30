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

test("material-associated column dimensions survive language change, export, and one undo and redo", async () => {
  const { server, origin } = await serveStaticSite(directory);
  let browser: Browser | undefined;
  try {
    browser = await chromium.launch();
    const page = await browser.newPage({ acceptDownloads: true });
    page.setDefaultTimeout(7500);
    const before = await readFile(join(captures, "ifc-column-material-before.ifc"));
    const open = async (name: string, buffer: Buffer) => {
      await page.locator("#file").setInputFiles({ name, mimeType: "application/x-ifc", buffer });
      await page.locator("#document-filename").getByText(name, { exact: true }).waitFor();
      await page.locator("#entity").selectOption("39");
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
    expect(await page.getByLabel("Tiefe (Modelleinheiten)", { exact: true }).inputValue()).toBe(String(vector.after.height));
    await page.getByRole("button", { name: "Abmessungen übernehmen", exact: true }).click();
    const after = await download();
    expect(after).not.toEqual(before);
    await page.locator("#undo").click();
    expect(await download()).toEqual(before);
    await page.locator("#redo").click();
    expect(await download()).toEqual(after);
    await open("resized-beam.ifc", after);
    expect(await dimensions()).toEqual(Object.values(vector.after).map(String));
    await page.setViewportSize({ width: 390, height: 844 });
    await page.addScriptTag({ path: createRequire(import.meta.url).resolve("axe-core") });
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(390);
    const violations = await page.evaluate(async () => {
      const { axe } = window as unknown as { axe: { run(): Promise<{ violations: { id: string }[] }> } };
      return (await axe.run()).violations.map(violation => violation.id);
    });
    expect(violations).toEqual([]);
    await writeFile(join(captures, "ifc-column-material-browser.ifc"), after);
    await page.setViewportSize({width:1200,height:900});
    await page.locator("#language").selectOption("en");
    const tilted = Buffer.from(before.toString().replace("ENDSEC;\nEND-ISO-10303-21;", "#999=IFCRELCONNECTSELEMENTS('0NNNNNNNNNNNNNNNNNNNNN',$,$,$,$,#39,#50);\nENDSEC;\nEND-ISO-10303-21;"));
    expect(tilted.equals(before)).toBe(false);
    await page.locator("#file").setInputFiles({name:"tilted.ifc",mimeType:"application/x-ifc",buffer:tilted});
    await page.locator("#document-filename").getByText("tilted.ifc",{exact:true}).waitFor();
    await page.locator("#entity").selectOption("39");await page.locator("#inspect-geometry").click();
    const guarded = process.env.IFC_COLUMN_REQUIRE_DEPTH_GUARD === "1";
    const refusal = guarded ? "No independently editable extrusion" : "does not have editable";
    await page.waitForFunction(message=>document.querySelector("#geometry-result")?.textContent?.includes(message), refusal);
    if (guarded) expect(await page.locator("#extrusion-apply").isHidden()).toBe(true);
    expect(await page.locator("#beam-section-fields").isHidden()).toBe(true);
    expect(await page.locator("#extrusion-label").textContent()).toBe("Extrusion depth (model units)");
  } finally {
    try { await browser?.close(); }
    finally { await closeStaticSite(server); }
  }
}, 35000);
