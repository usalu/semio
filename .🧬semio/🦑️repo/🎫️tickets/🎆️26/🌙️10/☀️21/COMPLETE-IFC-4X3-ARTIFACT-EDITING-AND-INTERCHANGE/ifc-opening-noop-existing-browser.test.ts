/** 📐 Verifies a coordinated opening move and resize in the live IFC editor. */
import { expect, test } from "bun:test";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";
import plan from "./ifc-wall-opening-edit-browser.json";

const candidate = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("moves and widens a hosted opening while preserving its identities and reversible IFC bytes", async () => {
  const original = await readFile(new URL("./" + plan.fixture, import.meta.url));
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
    const viewport = page.locator("#view"), summary = page.locator("#opening-title");
    const selection = page.locator("#entity"), status = page.locator("#status");
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#file").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: plan.fixture, mimeType: "application/x-ifc", buffer: original });
    await selection.selectOption(plan.opening);
    await page.locator("#view-direction").selectOption("front");
    await page.locator("#frame-controls").waitFor({ state: "hidden" });
    const first = await captureIfcViewport(viewport);
    await summary.getByText("Edit opening", { exact: true }).click({ timeout: 3000 });
    const apply = page.getByRole("button", { name: "Apply opening edit", exact: true });
    await apply.waitFor({ state: "visible" });
    for (const [field, value] of Object.entries(plan.before)) {
      expect(Number(await page.locator("#opening-" + field).inputValue())).toBe(value);
    }
    await apply.click();
    expect((await page.locator("#undo").isEnabled())).toBe(false);
    expect(await save()).toEqual(original);
    await page.locator("#opening-x").fill("99");
    await apply.click();
    await status.getByText("Place the opening inside the wall", { exact: false }).waitFor();
    expect(await save()).toEqual(original);
    expect(await captureIfcViewport(viewport)).toBe(first);
    for (const [field, value] of Object.entries(plan.after)) {
      await page.locator("#opening-" + field).fill(String(value));
    }
    await apply.click();
    const exported = await save();
    const previousRows = rows(original), nextRows = rows(exported);
    expect([...nextRows.keys()]).toEqual([...previousRows.keys()]);
    expect([...nextRows].filter(([id, row]) => row !== previousRows.get(id)).map(([id]) => id)).toEqual(plan.changedRecords);
    expect(nextRows.get(plan.voidRelation)).toEqual(previousRows.get(plan.voidRelation));
    expect(nextRows.get(plan.opening)).toEqual(previousRows.get(plan.opening));
    expect(nextRows.get(plan.host)).toEqual(previousRows.get(plan.host));
    expect(await selection.inputValue()).toBe(plan.opening);
    await page.locator("#frame-controls").waitFor({ state: "hidden" });
    const next = await captureIfcViewport(viewport);
    expect(next).not.toBe(first);
    await page.locator("#undo").click();
    expect(await save()).toEqual(original);
    await page.locator("#frame-controls").waitFor({ state: "hidden" });
    expect(await captureIfcViewport(viewport)).toBe(first);
    await page.locator("#redo").click();
    expect(await save()).toEqual(exported);
    await page.locator("#frame-controls").waitFor({ state: "hidden" });
    expect(await captureIfcViewport(viewport)).toBe(next);
    const filledIn = original.toString().replace("ENDSEC;\nEND-ISO", "#35=IFCRELFILLSELEMENT('0MMMMMMMMMMMMMMMMMMMMM',$,$,$,#33,#21);\nENDSEC;\nEND-ISO");
    await page.locator("#file").setInputFiles({ name: "filled-opening.ifc", mimeType: "application/x-ifc", buffer: Buffer.from(filledIn) });
    await page.locator("#replace-model-confirm").click();
    await page.locator("#replace-model").waitFor({state:"hidden"});
    await page.waitForFunction(()=>!(document.querySelector("#file") as HTMLInputElement).disabled);
    await selection.selectOption(plan.opening);
    await summary.getByText("Edit opening", { exact: true }).click();
    await page.locator("#opening-note").getByText("This opening cannot be resized or moved safely.", { exact: true }).waitFor();
    expect(await apply.isVisible()).toBe(false);
    expect((await save()).toString()).toBe(filledIn);
    if (process.env.IFC_CAPTURE_OPENING_EDIT === "1") {
      await writeFile(join(import.meta.dirname, "🗑️generated/ifc-wall-opening-edit-browser.ifc"), exported);
    }
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 30_000);
