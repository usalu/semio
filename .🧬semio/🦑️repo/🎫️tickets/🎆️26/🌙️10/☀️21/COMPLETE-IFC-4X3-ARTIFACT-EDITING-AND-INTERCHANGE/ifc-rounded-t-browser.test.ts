/** 🏗️ Verifies all nine rounded T beams in the unchanged official IFC fixture. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const source="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-parametric-cross-section.ifc";

test("official rounded T sections are available to focus and export exactly",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(7500);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const input=await readFile(source);
    expect(createHash("sha256").update(input).digest("hex")).toBe("94ca2a46961854a97905af421b1a5432c2c9d58229dadb07add1e4f354145046");
    await page.locator("#file").setInputFiles({name:"beam-parametric-cross-section.ifc",mimeType:"application/x-ifc",buffer:input});
    await page.waitForFunction(()=>!document.querySelector<HTMLSelectElement>("#entity")?.disabled);
    const focus=page.locator("#focus-selection");
    const search=page.locator("#entity-search"),entity=page.locator("#entity");
    for(let id=2000;id<=2800;id+=100){
      await search.fill("#"+id);
      await entity.selectOption(String(id));
      expect(await focus.isEnabled()).toBe(true);
    }
    await focus.click();
    expect(await page.locator("#view").isVisible()).toBe(true);
    const download=page.waitForEvent("download");
    await page.locator("#export").click();
    expect(await readFile(await (await download).path())).toEqual(input);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
