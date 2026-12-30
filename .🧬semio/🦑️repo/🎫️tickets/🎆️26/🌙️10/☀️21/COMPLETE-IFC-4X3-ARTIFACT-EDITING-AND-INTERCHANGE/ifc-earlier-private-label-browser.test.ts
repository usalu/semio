import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium, type Page } from "playwright";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname,"🗑️generated/ifc-r159-ordinary"));
const capture = resolve(process.env.IFC_PRIVATE_LABEL_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated/private-label-regression"));
const inventoryPin = process.env.IFC_POC_TEST_MANIFEST;
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

const cases = [
 { edition:"IFC4", locale:"en", entity:"30", inspect:"Inspect properties", check:"Check editing", refused:"This property cannot be edited." },
 { edition:"IFC2X3", locale:"de", entity:"17", inspect:"Eigenschaften untersuchen", check:"Bearbeitung prüfen", refused:"Diese Eigenschaft kann nicht bearbeitet werden." },
] as const;
const initial = "Reference A";
const updated = "Täg 42";
const originalLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);";
const updatedLine = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('T\\X2\\00E4\\X0\\g 42'),$);";

async function open(page: Page, row: typeof cases[number], variant?: "private" | "property-shared" | "type-owned") {
 await page.locator("#language").selectOption(row.locale);
 await page.locator("#editor").waitFor({ state:"visible" });
 if (!variant) return "";
 const source = await makeFixture(row.edition, variant);
 await page.locator("#file").setInputFiles({ name: row.edition + "-" + variant + ".ifc", mimeType:"application/octet-stream", buffer:Buffer.from(source) });
 await expect(page.locator("#edition-title")).toHaveText(row.edition);
 await page.locator("#entity").selectOption(row.entity);
 return source;
}

async function inspect(page: Page, row: typeof cases[number], value: string) {
 await page.getByRole("button",{name:row.inspect,exact:true}).click();
 await expect(page.locator("#property-value")).toBeVisible();
 await expect(page.locator("#property-type")).toHaveText("IfcLabel");
 await expect(page.locator("#property-value")).toHaveValue(value);
}
async function download(page: Page) {
 const command = page.locator("#export");
 await expect(command).toBeEnabled();
 const [saved] = await Promise.all([page.waitForEvent("download"), command.click()]);
 const path = await saved.path();
 if (!path) throw Error("Native IFC download did not produce a file");
 return readFile(path);
}

test("Earlier IFC property eligibility and native history survive packaged Worker and draft restoration", async () => {
 if (!inventoryPin || !/^[a-f0-9]{64}$/u.test(inventoryPin)) throw Error("Provide the authenticated release manifest");
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(inventoryPin);
 const {server,origin} = await serveStaticSite(directory);
 try {
  await mkdir(capture,{recursive:true});
  const browser = await chromium.launch();
  try {
   const context = await browser.newContext({acceptDownloads:true});
   const errors: string[] = [];
   async function pageAtOrigin() {
    const page = await context.newPage();
    page.on("pageerror",error => errors.push(error.message));
    await page.goto(origin);
    return page;
   }
   for (const row of cases) {
    const page = await pageAtOrigin();
    try {
     const source = await open(page,row,"private");
     expect(source.split(originalLine)).toHaveLength(2);
     const expected = Buffer.from(source.replace(originalLine,()=>updatedLine));
     await inspect(page,row,initial);
     const apply = page.locator("#property-apply"), value = page.locator("#property-value");
     const undo = page.locator("#undo"), redo = page.locator("#redo");
     await expect(apply).toBeDisabled();
     await page.getByRole("button",{name:row.check,exact:true}).click();
     await expect(apply).toBeEnabled();
     if (row.edition === "IFC4") {
      await value.fill("x".repeat(511));
      await apply.click();
      await expect(page.locator("#property-status")).toHaveText("The value is invalid or too long.");
      await expect(undo).toBeDisabled();
      expect(await download(page)).toEqual(Buffer.from(source));
     }
     await value.fill(updated);
     await apply.click();
     await expect(undo).toBeEnabled();
     await inspect(page,row,updated);
     await undo.click();
     await expect(redo).toBeEnabled();
     await expect(value).toBeHidden();
     await inspect(page,row,initial);
     expect(await download(page)).toEqual(Buffer.from(source));
     await redo.click();
     await expect(redo).toBeDisabled();
     await expect(value).toBeHidden();
     await inspect(page,row,updated);
     if (row.edition === "IFC4") {
      const field = page.locator("#name");
      await page.locator("#field").selectOption("name");
      const originalName = await field.inputValue();
      expect(originalName).toBe("NOTDEFINED");
      const changedName = "Paired draft Name";
      await field.fill(changedName);
      await page.locator("#apply").click();
      await page.locator("#draft-save").click();
      await expect(page.locator("#draft-status")).toHaveText("Local draft saved");
      const restored = await pageAtOrigin();
      try {
       await open(restored,row);
       await restored.locator("#draft-resume").click();
       await restored.locator("#draft-documents").selectOption({index:0});
       await restored.locator("#draft-revisions").selectOption({index:0});
       await restored.locator("#draft-open").click();
       await expect(restored.locator("#draft-status")).toContainText("Restored revision 1");
       await restored.locator("#entity").selectOption(row.entity);
       await restored.locator("#field").selectOption("name");
       await expect(restored.locator("#name")).toHaveValue(changedName);
       await restored.locator("#undo").click();
       await expect(restored.locator("#name")).toHaveValue(originalName);
       await inspect(restored,row,updated);
       const bytes = await download(restored);
       expect(bytes).toEqual(expected);
       await writeFile(join(capture,"ifc4-private.ifc"),bytes);
      } finally { await restored.close(); }
     } else {
      const bytes = await download(page);
      expect(bytes).toEqual(expected);
      await writeFile(join(capture,"ifc2x3-private.ifc"),bytes);
     }
    } finally { await page.close(); }
    const shared = await pageAtOrigin();
    try {
     const source = await open(shared,row,"property-shared");
     await inspect(shared,row,initial);
     await shared.getByRole("button",{name:row.check,exact:true}).click();
     await expect(shared.locator("#property-status")).toHaveText(row.refused);
     await expect(shared.locator("#property-apply")).toBeDisabled();
     await expect(shared.locator("#undo")).toBeDisabled();
     expect(await download(shared)).toEqual(Buffer.from(source));
    } finally { await shared.close(); }
   }
   expect(errors).toEqual([]);
  } finally { await browser.close(); }
 } finally { await closeStaticSite(server); }
 expect((await inspectStandaloneIfcPages(directory)).sha256).toBe(inventoryPin);
}, 120000);
