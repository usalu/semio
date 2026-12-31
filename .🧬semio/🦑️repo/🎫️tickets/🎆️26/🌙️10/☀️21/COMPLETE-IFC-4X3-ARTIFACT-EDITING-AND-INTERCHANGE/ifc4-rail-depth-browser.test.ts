/** 🛤️ Exercises one native IFC4 wall depth change with its owned quantities. */
import {expect, test} from "bun:test";
import {basename, resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate, closeStaticSite, exactExport, inventory, selectProduct, serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import {restoreProbeDraft} from "./ifc-restore-probe-draft.ts";
import specification from "./IFC4-RAIL-DEPTH-CASE.json";

const fixture = resolve(specification.fixture);
const original = await Bun.file(fixture).text();
const renamed = original.replace("'Rail wall'", "'Surveyed rail wall'");

function expectedDepth(source: string): string {
  return specification.changes.reduce((text, change) => {
    const record = new RegExp("^#" + change.id + "=" + change.type + "\\([^\\n]*\\);$", "gm");
    const matches = [...text.matchAll(record)];
    expect(matches).toHaveLength(1);
    const line = matches[0][0];
    const start = line.indexOf("(");
    const fields = line.slice(start + 1, -2).split(",");
    expect(fields[change.argumentIndex]).toBe(change.before);
    fields[change.argumentIndex] = change.after;
    return text.replace(line, line.slice(0, start + 1) + fields.join(",") + ");");
  }, source);
}

async function openRail(page: Page, origin: string, source: string): Promise<void> {
  await page.goto(origin);
  await page.locator("#language").selectOption("de");
  await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles({
    name: "rail-wall.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(source),
  });
  await page.locator("#entity-search:enabled").waitFor();
  await selectProduct(page, specification.wall.id);
  const load = page.locator("#selected-preview");
  if (await load.isVisible()) {
    await load.click();
    await page.locator("#focus-selection:enabled").waitFor();
  }
}

async function verifyQuantity(page: Page, id: number, expected: number): Promise<void> {
  const selector = page.locator("#property-selector");
  const key = "o:"+specification.quantityRelation+":"+specification.quantitySet+":"+id;
  if (!await selector.locator("option[value='"+key+"']").count()) {
    await page.locator("#inspect-properties").click();
  }
  await selector.selectOption(key);
  const field = page.locator("#property-value");
  await field.waitFor({state:"visible"});
  expect(Number((await field.inputValue()).replace(",","."))).toBe(expected);
  expect(await field.evaluate(node => (node as HTMLInputElement).readOnly)).toBe(true);
  const unit = id===629?"m²":id===631?"m³":"m";
  expect((await page.locator("#property-type").textContent())?.endsWith(": "+unit)).toBe(true);
}

test("IFC4 wall geometry and five quantities publish and replay as one native edit", async () => {
  const pin = process.env.IFC_POC_TEST_MANIFEST;
  if (pin) expect((await inventory()).sha256).toBe(pin);
  const before = expectedDepth(original), after = expectedDepth(renamed);
  const {origin, server} = await serveStaticSite(candidate), browser = await chromium.launch();
  try {
    const page = await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    const errors: string[] = [];
    page.on("pageerror", error => errors.push(error.message));
    await openRail(page, origin, original);
    await verifyQuantity(page,627,2.8);
    await verifyQuantity(page,631,6.72);
    const depth = page.getByLabel("Extrusionstiefe (m)");
    const apply = page.getByRole("button",{name:"Tiefe übernehmen"});
    await depth.fill("3,5");
    expect(await apply.isDisabled()).toBe(true);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await page.waitForFunction(() => document.querySelector("#ifc-column-depth-inspection")?.textContent === "Extrusionstiefe: 2.8 m").catch(async cause => {
      throw Error("Rail wall depth result: "+await page.locator("#ifc-column-depth-inspection").textContent(),{cause});
    });
    expect(await depth.getAttribute("aria-describedby")).toBe("ifc-depth-quantity-note");
    expect(await page.locator("#ifc-depth-quantity-note").isVisible()).toBe(true);
    const viewport = page.locator("#view"), raster = await viewport.screenshot();
    await depth.press("Enter");
    await page.locator("#undo:enabled").waitFor();
    const exported = await exactExport(page);
    expect(exported.toString()).toBe(before);
    const capture = process.env.IFC_RAIL_DEPTH_CAPTURE;
    if (capture) {
      expect(basename(capture)).toBe(capture);
      await Bun.write(resolve(import.meta.dirname,"🗑️generated",capture),exported);
    }
    expect(await viewport.screenshot()).not.toEqual(raster);
    await verifyQuantity(page,627,3.5);
    await verifyQuantity(page,629,28);
    await verifyQuantity(page,631,8.4);
    await page.locator("#name").fill("Surveyed rail wall");
    await page.locator("#apply:enabled").click();
    expect((await exactExport(page)).toString()).toBe(after);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#undo").click();
    await page.locator("#undo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(original);
    await verifyQuantity(page,627,2.8);
    await page.locator("#redo").click();
    await page.locator("#undo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#redo").click();
    await page.locator("#redo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(after);
    await page.locator("#language").selectOption("en");
    await page.locator("#draft-save").click();
    await page.waitForFunction(() => document.querySelector("#draft-status")?.textContent === "Local draft saved");
    await page.reload();
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await restoreProbeDraft(page);
    expect((await exactExport(page)).toString()).toBe(after);
    await page.locator("#undo").click();
    await page.locator("#redo:enabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(before);
    await page.locator("#undo").click();
    await page.locator("#undo:disabled").waitFor();
    expect((await exactExport(page)).toString()).toBe(original);
    expect(errors).toEqual([]);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 90000);

test("an incoherent existing derived quantity prevents wall publication", async () => {
  const record = "#629=IFCQUANTITYAREA('GrossSideArea',$,$,22.4,$);";
  expect(original.includes(record)).toBe(true);
  const edited = original.replace(record,record.replace("22.4","20.0"));
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try {
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await openRail(page,origin,edited);
    await page.getByRole("button",{name:"Tiefe ablesen"}).click();
    await page.waitForFunction(() => {
      const reading = document.querySelector("#ifc-column-depth-inspection");
      return reading?.textContent && !reading.textContent.includes("…");
    });
    expect(await page.getByRole("button",{name:"Tiefe übernehmen"}).isDisabled()).toBe(true);
    expect(await page.locator("#ifc-depth-quantity-note").isVisible()).toBe(false);
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    expect((await exactExport(page)).toString()).toBe(edited);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
},45000);
