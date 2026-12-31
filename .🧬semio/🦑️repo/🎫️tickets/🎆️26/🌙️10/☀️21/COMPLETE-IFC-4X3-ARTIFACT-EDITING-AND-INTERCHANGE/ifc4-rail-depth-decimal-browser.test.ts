/** 🔢 Verifies exact valid STEP decimal input for supported IFC4 walls. */
import {expect, test} from "bun:test";
import {resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";

const fixture = resolve(specification.fixture);
const original = await Bun.file(fixture).text();
const values = [specification.alternateDepths.shorthand,specification.alternateDepths.exponent];

function expected(edit: typeof values[number]): string {
  const tokens = [edit.depth,edit.depth,edit.side,edit.side,edit.volume,edit.volume];
  const native = original.split("\n");
  for (const [i,change] of specification.changes.entries()) {
    const prefix = "#"+change.id+"="+change.type+"(";
    const index = native.findIndex(line => line.startsWith(prefix)), line = native[index];
    expect(index).toBeGreaterThan(-1);
    const end = line.lastIndexOf(");");
    const slots = line.slice(prefix.length,end).split(",");
    expect(slots[change.argumentIndex]).toBe(change.before);
    slots[change.argumentIndex] = tokens[i];
    native[index] = prefix+slots.join(",")+line.slice(end);
  }
  return native.join("\n");
}

async function apply(page: Page, input: string): Promise<void> {
  const field = page.getByLabel("Extrusionstiefe (m)");
  await field.fill(input);
  await page.getByRole("button",{name:"Tiefe übernehmen"}).click();
  await page.locator("#ifc-column-depth:enabled").waitFor();
}

test("IFC4 wall writes a valid shorthand real and preserves a valid authored exponent",async () => {
  const pin = process.env.IFC_POC_TEST_MANIFEST;
  if (pin) expect((await inventory()).sha256).toBe(pin);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try {
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("de");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles(fixture);
    await page.locator("#entity-search:enabled").waitFor();
    await selectProduct(page,specification.wall.id);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await page.waitForFunction(() => document.querySelector("#ifc-column-depth-inspection")?.textContent === "Extrusionstiefe: 2.8 m");
    for (const edit of values) {
      await apply(page,edit.input);
      expect((await exactExport(page)).toString()).toBe(expected(edit));
    }
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(expected(values[0]));
    await page.locator("#undo").click();
    await page.locator("#undo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(original);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 45000);
