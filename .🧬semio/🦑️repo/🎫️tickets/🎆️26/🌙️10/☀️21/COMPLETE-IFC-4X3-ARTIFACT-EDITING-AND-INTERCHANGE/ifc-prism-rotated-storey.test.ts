import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { expect, test } from "bun:test";
import { chromium } from "playwright";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vector from "./ifc-prism-rotated-storey.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);

test("prism authoring respects an elevated rotated storey and refuses an ambiguous model", async () => {
  const fixture = await readFile(join(import.meta.dirname, "ifc-prism-rotated-storey.ifc"));
  const { server, origin } = await serveStaticSite(directory);
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ acceptDownloads: true });
    const save = async () => {
      const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
      return readFile((await download.path())!);
    };
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#new-edition").selectOption(vector.schema);
    await page.locator("#new-document").click();
    await page.locator("#wall-authoring summary").waitFor({ state: "visible" });
    await page.locator("#file").setInputFiles({ name: "rotated.ifc", mimeType: "application/x-ifc", buffer: fixture });
    const entity = page.locator("#entity"), author = page.locator("#wall-authoring");
    await entity.locator('option').filter({ hasText: "IFCBUILDINGSTOREY" }).waitFor({ state: "attached", timeout: 10000 }).catch(async error => { throw new Error(String(error) + " status=" + await page.locator("#status").textContent() + " options=" + await entity.innerText()); });
    await author.locator("summary").click();
    await page.locator("#prism-kind").selectOption("column");
    for (const [field, value] of Object.entries(vector.fields)) await page.locator("#wall-" + field).fill(String(value));
    await page.locator("#wall-create").click();
    const result = await save();
    expect(await entity.inputValue()).toBe(String(vector.authored));
    expect(await page.locator("#name").inputValue()).toBe(vector.fields.name);
    await writeFile(join(process.env.IFC_CAPTURE_DIR ?? join(import.meta.dirname, "🗑️generated"), "ifc-prism-rotated-authored.ifc"), result);
    await page.locator("#undo").click();
    expect(await save()).toEqual(fixture);
    await page.locator("#redo").click();
    expect(await save()).toEqual(result);
    await page.locator("#file").setInputFiles({ name: "reopen.ifc", mimeType: "application/x-ifc", buffer: result });
    await awaitIfcBrowserOpen(page,"reopen.ifc",true);
    await entity.locator('option[value="39"]').waitFor({ state: "attached" });
    await entity.selectOption(String(vector.existing));
    expect(await page.locator("#name").inputValue()).toBe("Level slab");
    await entity.selectOption(String(vector.authored));
    expect(await page.locator("#name").inputValue()).toBe(vector.fields.name);
    const invalid = Buffer.from(fixture.toString().replace("#28=IFCAXIS2PLACEMENT3D(#26,#3,#27);", "#28=IFCAXIS2PLACEMENT3D(#26,$,#27);"));
    await page.locator("#file").setInputFiles({ name: "invalid-axis.ifc", mimeType: "application/x-ifc", buffer: invalid });
    await awaitIfcBrowserOpen(page,"invalid-axis.ifc");
    expect(await author.isHidden()).toBe(true);
    expect(await page.locator("#wall-create").isDisabled()).toBe(true);
    expect(await save()).toEqual(invalid);
    const ambiguous = Buffer.from(fixture.toString().replace("(#14));", "(#14,#30));").replace("ENDSEC;\nEND-ISO", "#29=IFCLOCALPLACEMENT(#9,#2);\n#30=IFCBUILDINGSTOREY('0AAAAAAAAAAAAAAAAAAAAA',$,'Second',$,$,#29,$,$,.ELEMENT.,$);\nENDSEC;\nEND-ISO"));
    await page.locator("#file").setInputFiles({ name: "two-storeys.ifc", mimeType: "application/x-ifc", buffer: ambiguous });
    await awaitIfcBrowserOpen(page,"two-storeys.ifc");
    await entity.locator('option[value="30"]').waitFor({ state: "attached" });
    await author.locator("summary").waitFor({ state: "visible", timeout: 5000 });
    await author.locator("summary").click();
    expect(await page.getByLabel("Destination storey", { exact: true }).inputValue()).toBe("");
    expect(await page.getByRole("button", { name: "Create wall", exact: true }).isDisabled()).toBe(true);
    expect(await save()).toEqual(ambiguous);
  } finally {
    await browser.close();
    await closeStaticSite(server);
  }
}, 45000);
